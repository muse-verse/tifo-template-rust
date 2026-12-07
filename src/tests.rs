// SPDX-FileCopyrightText: 2026 Kaio Cunha
// SPDX-License-Identifier: MIT-0

use std::ffi::OsStr;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use tower::ServiceExt;

use super::{app, parse_port};

#[test]
fn port_defaults_and_boundaries() {
    assert_eq!(parse_port(None), Ok(8080));
    for (value, port) in [
        ("", 8080),
        ("1", 1),
        ("65535", 65535),
        ("00000008080", 8080),
    ] {
        assert_eq!(parse_port(Some(OsStr::new(value))), Ok(port));
    }
}

#[test]
fn invalid_ports_are_rejected() {
    for value in [
        "0", "000", "65536", "+80", "-80", " 80", "80 ", "٨٠", "invalid",
    ] {
        assert!(
            parse_port(Some(OsStr::new(value))).is_err(),
            "accepted {value:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn non_utf8_port_is_rejected() {
    use std::os::unix::ffi::OsStrExt;

    assert!(parse_port(Some(OsStr::from_bytes(&[0xff]))).is_err());
}

#[tokio::test]
async fn get_health_returns_plain_text() {
    let response = app()
        .oneshot(request(Method::GET, "/healthz"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/plain; charset=utf-8"
    );
    assert_eq!(to_bytes(response.into_body(), 16).await.unwrap(), "ok\n");
}

#[tokio::test]
async fn head_health_has_an_empty_body() {
    let response = app()
        .oneshot(request(Method::HEAD, "/healthz"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert!(to_bytes(response.into_body(), 16).await.unwrap().is_empty());
}

#[tokio::test]
async fn post_health_is_rejected() {
    let response = app()
        .oneshot(request(Method::POST, "/healthz"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn unknown_route_returns_not_found() {
    let response = app()
        .oneshot(request(Method::GET, "/missing"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

fn request(method: Method, uri: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}
