#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Kaio Cunha
# SPDX-License-Identifier: MIT-0

set -euo pipefail

image=${1:-tifo-template-rust}
container=
cleanup() {
    local result=$?
    if [[ -n "$container" ]]; then
        if (( result != 0 )); then
            docker logs "$container" >&2 || true
        fi
        docker rm -f "$container" >/dev/null || true
    fi
}
trap cleanup EXIT

for signal in SIGTERM SIGINT; do
    container=$(docker run -d -e PORT=18080 -p 127.0.0.1::18080 "$image")
    endpoint=$(docker port "$container" 18080/tcp)
    deadline=$((SECONDS + 15))
    until curl --fail --silent --noproxy '*' --max-time 1 --write-out '%{http_code}' \
        "http://$endpoint/healthz" | cmp -s - <(printf 'ok\n200'); do
        if (( SECONDS >= deadline )); then
            printf 'The container did not return a healthy response.\n' >&2
            exit 1
        fi
        sleep 0.25
    done
    printf 'Health endpoint on the configured port returned HTTP 200 and the expected body.\n'
    curl --fail --silent --noproxy '*' --max-time 1 --write-out '%{http_code}' \
        "http://$endpoint/readyz" | cmp -s - <(printf 'ok\n200')
    printf 'Readiness endpoint returned HTTP 200 and the expected body.\n'

    # Distroless has no shell or id command, so check the configured user.
    test "$(docker inspect --format '{{.Config.User}}' "$container")" = 10001:10001
    printf 'Container runs as UID 10001.\n'

    docker stop --signal "$signal" --time 15 "$container" >/dev/null
    test "$(docker inspect --format '{{.State.ExitCode}}' "$container")" = 0
    docker logs "$container" | jq -es --arg controller "$signal" '
      any(.[]; .level == "INFO" and .fields.message == "server started")
      and any(.[]; .level == "INFO" and .fields.message == "shutdown requested" and .fields.signal == $controller)
      and any(.[]; .level == "INFO" and .fields.message == "server stopped")' >/dev/null
    printf 'Container completed graceful shutdown after %s.\n' "$signal"

    docker rm "$container" >/dev/null
    container=
done
