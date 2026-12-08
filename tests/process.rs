// SPDX-FileCopyrightText: 2026 Kaio Cunha
// SPDX-License-Identifier: MIT-0

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[test]
fn invalid_port_exits_with_usage_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_tifo-service"))
        .env("PORT", "65536")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "PORT must contain only decimal digits and be between 1 and 65535\n"
    );
}

#[test]
fn occupied_port_exits_with_failure() {
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();

    let output = Command::new(env!("CARGO_BIN_EXE_tifo-service"))
        .env("PORT", port.to_string())
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    let logs = String::from_utf8(output.stdout).unwrap();
    assert!(logs.contains("\"level\":\"ERROR\""), "{logs}");
    assert!(logs.contains("\"message\":\"server failed\""), "{logs}");
    assert!(!logs.contains("server started"), "{logs}");
}

#[test]
fn running_service_is_ready() {
    let port = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut child = Command::new(env!("CARGO_BIN_EXE_tifo-service"))
        .env("PORT", port.to_string())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    let response = loop {
        if let Ok(mut stream) = TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
            stream
                .write_all(b"GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            break response;
        }
        assert!(Instant::now() < deadline, "the service did not start");
        sleep(Duration::from_millis(50));
    };
    child.kill().unwrap();
    child.wait().unwrap();

    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    assert!(
        response.contains("cache-control: no-store\r\n"),
        "{response}"
    );
    assert!(response.ends_with("\r\n\r\nok\n"), "{response}");
}
