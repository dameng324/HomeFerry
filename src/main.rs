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

use std::{env, error::Error, ffi::OsStr, future::Future, io, net::Ipv4Addr, path::PathBuf};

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
    let hap_address = env::var_os("HOMEFERRY_HAP_ADDRESS");
    let hap_config = env::var_os("HOMEFERRY_HAP_CONFIG");
    let hap = if let Some(settings) = hap_settings(hap_address.as_deref(), hap_config.as_deref())? {
        let code = setup_code(
            env::var_os("HOMEFERRY_HAP_SETUP_CODE_FILE").as_deref(),
            env::var("HOMEFERRY_HAP_SETUP_CODE"),
            hap_address.is_some(),
        )?;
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

fn hap_settings(
    address: Option<&OsStr>,
    path: Option<&OsStr>,
) -> io::Result<Option<hap::Settings>> {
    match (address, path) {
        (Some(_), Some(_)) => Err(io::Error::other(
            "set only one of HOMEFERRY_HAP_ADDRESS or HOMEFERRY_HAP_CONFIG",
        )),
        (Some(address), None) => {
            let address = address
                .to_str()
                .and_then(|value| value.parse::<Ipv4Addr>().ok())
                .filter(|address| address.is_private() || address.is_link_local())
                .ok_or_else(|| {
                    io::Error::other(
                        "HOMEFERRY_HAP_ADDRESS must be a private or link-local IPv4 address",
                    )
                })?;
            Ok(Some(hap::Settings::lan(address)))
        }
        (None, Some(path)) => read_hap_settings(path).map(Some),
        (None, None) => Ok(None),
    }
}

fn setup_code(
    file: Option<&OsStr>,
    code: Result<String, env::VarError>,
    allow_generated: bool,
) -> io::Result<Option<zeroize::Zeroizing<String>>> {
    use std::io::Read;
    let message = "provide a valid code via HOMEFERRY_HAP_SETUP_CODE or HOMEFERRY_HAP_SETUP_CODE_FILE, or omit both for a generated code with HOMEFERRY_HAP_ADDRESS";
    match (file, code) {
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
            Ok(Some(code))
        }
        (None, Ok(code)) => Ok(Some(zeroize::Zeroizing::new(code))),
        (None, Err(env::VarError::NotPresent)) if allow_generated => Ok(None),
        _ => Err(io::Error::other(message)),
    }
}

fn read_hap_settings(path: &OsStr) -> io::Result<hap::Settings> {
    use std::io::Read;
    let invalid = || io::Error::other("cannot read valid JSON settings from HOMEFERRY_HAP_CONFIG");
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|_| invalid())?
        .take(16 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| invalid())?;
    if bytes.len() > 16 * 1024 {
        return Err(invalid());
    }
    serde_json::from_slice(&bytes).map_err(|_| invalid())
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
    fn hap_settings_accept_one_source_and_reject_unsafe_addresses() {
        assert!(hap_settings(None, None).unwrap().is_none());
        let address = OsStr::new("192.168.1.50");
        assert!(hap_settings(Some(address), None).unwrap().is_some());
        for invalid in ["", "127.0.0.1", "0.0.0.0", "8.8.8.8", "::1", "invalid"] {
            assert!(hap_settings(Some(OsStr::new(invalid)), None).is_err());
        }
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("hap.json");
        std::fs::write(&path, "{}").unwrap();
        assert!(
            hap_settings(None, Some(path.as_os_str()))
                .unwrap()
                .is_some()
        );
        assert!(hap_settings(Some(address), Some(path.as_os_str())).is_err());
    }

    #[test]
    fn generated_setup_code_is_opt_in_and_explicit_sources_are_exclusive() {
        assert!(
            setup_code(None, Err(env::VarError::NotPresent), true)
                .unwrap()
                .is_none()
        );
        assert!(setup_code(None, Err(env::VarError::NotPresent), false).is_err());
        assert!(setup_code(None, Err(env::VarError::NotUnicode("invalid".into())), true).is_err());
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("hap-code");
        std::fs::write(&path, "24681357\r\n").unwrap();
        let code = setup_code(
            Some(path.as_os_str()),
            Err(env::VarError::NotPresent),
            false,
        )
        .unwrap()
        .unwrap();
        assert!(code.as_str() == "24681357");
        assert!(setup_code(Some(path.as_os_str()), Ok("24681357".into()), true).is_err());
    }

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
