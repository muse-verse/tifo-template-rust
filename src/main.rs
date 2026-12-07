// SPDX-FileCopyrightText: 2026 Kaio Cunha
// SPDX-License-Identifier: MIT-0

use std::env;
use std::ffi::OsStr;
use std::future::Future;
use std::io;
use std::net::Ipv4Addr;
use std::num::NonZeroU16;
use std::process::ExitCode;

use axum::{Router, routing::get};
use tokio::net::TcpListener;
use tracing::{error, info};

#[cfg(test)]
mod tests;

const PORT_ERROR: &str = "PORT must contain only decimal digits and be between 1 and 65535";

fn parse_port(value: Option<&OsStr>) -> Result<u16, &'static str> {
    let Some(value) = value.filter(|value| !value.is_empty()) else {
        return Ok(8080);
    };
    let value = value.to_str().ok_or(PORT_ERROR)?;
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(PORT_ERROR);
    }
    value
        .trim_start_matches('0')
        .parse::<NonZeroU16>()
        .map(NonZeroU16::get)
        .map_err(|_| PORT_ERROR)
}

fn app() -> Router {
    Router::new().route("/healthz", get(|| async { "ok\n" }))
}

#[tokio::main]
async fn main() -> ExitCode {
    let port = match parse_port(env::var_os("PORT").as_deref()) {
        Ok(port) => port,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    tracing_subscriber::fmt().json().init();
    match serve(port).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            error!(%error, port, "server failed");
            ExitCode::FAILURE
        }
    }
}

async fn serve(port: u16) -> io::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).await?;
    let shutdown = shutdown_signal()?;
    info!(address = %listener.local_addr()?, "server started");
    axum::serve(listener, app())
        .with_graceful_shutdown(async move {
            let signal = shutdown.await;
            info!(signal, "shutdown requested");
        })
        .await?;
    info!("server stopped");
    Ok(())
}

#[cfg(unix)]
fn shutdown_signal() -> io::Result<impl Future<Output = &'static str>> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => "SIGINT",
            _ = terminate.recv() => "SIGTERM",
        }
    })
}

#[cfg(windows)]
fn shutdown_signal() -> io::Result<impl Future<Output = &'static str>> {
    let mut interrupt = tokio::signal::windows::ctrl_c()?;
    Ok(async move {
        interrupt.recv().await;
        "CTRL_C"
    })
}
