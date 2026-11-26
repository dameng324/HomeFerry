#![forbid(unsafe_code)]

mod dashboard;
mod diagnostics;
mod hap;
mod http;
mod inventory;
mod mi_account;
mod miot;
mod private;
mod xiaomi;

use std::{env, error::Error, future::Future, io, net::Ipv4Addr, path::PathBuf};

use tokio::{net::TcpListener, signal};

const DEFAULT_PORT: u16 = 8080;
const PORT_VAR: &str = "HOMEFERRY_PORT";

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let directory =
        env::var_os("HOMEFERRY_STATE_DIR").map_or_else(|| PathBuf::from("data"), PathBuf::from);
    let _logging = diagnostics::init(&directory)?;
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "HomeFerry starting");
    let result = run(&directory).await;
    if result.is_err() {
        tracing::error!("service stopped with an error; see the console for details");
    }
    result
}

async fn run(directory: &std::path::Path) -> Result<(), Box<dyn Error + Send + Sync>> {
    let configured_port = match env::var(PORT_VAR) {
        Ok(value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        Err(env::VarError::NotUnicode(_)) => return Err(invalid_port().into()),
    };
    let port = parse_port(configured_port.as_deref())?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cannot bind 127.0.0.1:{port}: {error}"),
            )
        })?;
    let shutdown = shutdown_signal()?;
    let mut router = http::router();
    let xiaomi = xiaomi::management(port, directory)?;
    router = router.merge(xiaomi.router.clone());
    let hap = if let Some(settings) = read_settings("HOMEFERRY_HAP_CONFIG")? {
        let code = setup_code()?;
        let (handle, address) =
            hap::start(settings, code, directory, Some(xiaomi.devices.clone())).await?;
        tracing::info!(port = address.port(), "HAP listener started");
        Some(handle)
    } else {
        None
    };
    router = router
        .merge(dashboard::router(dashboard::Settings {
            port,
            hap: hap.as_ref().map(hap::Handle::status_reader),
        }))
        .layer(axum::middleware::from_fn(diagnostics::management));
    tracing::info!(
        port,
        hap_enabled = hap.is_some(),
        "management listener started"
    );
    let result = axum::serve(listener, router)
        .with_graceful_shutdown(shutdown)
        .await;
    if let Some(hap) = hap {
        hap.shutdown().await?;
    }
    xiaomi.drain().await?;
    result?;
    tracing::info!("management listener stopped");
    Ok(())
}

fn setup_code() -> io::Result<zeroize::Zeroizing<String>> {
    use std::io::Read;
    let message = "set exactly one of HOMEFERRY_HAP_SETUP_CODE or HOMEFERRY_HAP_SETUP_CODE_FILE when enabling HAP";
    match (
        env::var_os("HOMEFERRY_HAP_SETUP_CODE_FILE"),
        env::var("HOMEFERRY_HAP_SETUP_CODE"),
    ) {
        (Some(path), Err(env::VarError::NotPresent)) => {
            let mut code = zeroize::Zeroizing::new(String::new());
            std::fs::File::open(path)
                .and_then(|file| file.take(33).read_to_string(&mut code))
                .map_err(|_| io::Error::other("cannot read HomeKit setup code file"))?;
            if code.len() > 32 {
                return Err(io::Error::other("invalid HomeKit setup code file"));
            }
            let end = code.trim_end_matches(['\r', '\n']).len();
            code.truncate(end);
            Ok(code)
        }
        (None, Ok(code)) => Ok(zeroize::Zeroizing::new(code)),
        _ => Err(io::Error::other(message)),
    }
}

fn read_settings<T: serde::de::DeserializeOwned>(variable: &str) -> io::Result<Option<T>> {
    use std::io::Read;
    let Some(path) = env::var_os(variable) else {
        return Ok(None);
    };
    let invalid = || io::Error::other(format!("cannot read valid JSON settings from {variable}"));
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|_| invalid())?
        .take(16 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| invalid())?;
    if bytes.len() > 16 * 1024 {
        return Err(invalid());
    }
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| invalid())
}

fn parse_port(value: Option<&str>) -> io::Result<u16> {
    match value {
        None => Ok(DEFAULT_PORT),
        Some(value) if value.bytes().all(|byte| byte.is_ascii_digit()) => match value.parse() {
            Ok(port @ 1..=u16::MAX) => Ok(port),
            _ => Err(invalid_port()),
        },
        Some(_) => Err(invalid_port()),
    }
}

fn invalid_port() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "HOMEFERRY_PORT must be a decimal port from 1 to 65535",
    )
}

fn shutdown_signal() -> io::Result<impl Future<Output = ()>> {
    #[cfg(unix)]
    let mut terminate = signal::unix::signal(signal::unix::SignalKind::terminate())?;
    #[cfg(windows)]
    let mut interrupt = signal::windows::ctrl_c()?;
    #[cfg(unix)]
    let mut interrupt = signal::unix::signal(signal::unix::SignalKind::interrupt())?;

    Ok(async move {
        #[cfg(unix)]
        tokio::select! {
            _ = interrupt.recv() => {},
            _ = terminate.recv() => {},
        };
        #[cfg(windows)]
        interrupt.recv().await;
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_default_and_valid_management_ports() {
        assert_eq!(parse_port(None).unwrap(), 8080);
        assert_eq!(parse_port(Some("1")).unwrap(), 1);
        assert_eq!(parse_port(Some("65535")).unwrap(), 65535);
    }

    #[test]
    fn rejects_invalid_management_ports() {
        for bad_value in ["", "0", "65536", "-1", "+42", " 8080", "not-a-port"] {
            let error = parse_port(Some(bad_value)).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            assert!(!error.to_string().contains("not-a-port"));
        }
    }
}
