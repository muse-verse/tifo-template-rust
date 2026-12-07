// SPDX-FileCopyrightText: 2026 Kaio Cunha
// SPDX-License-Identifier: MIT-0

use std::net::{Ipv4Addr, TcpListener};
use std::process::Command;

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
