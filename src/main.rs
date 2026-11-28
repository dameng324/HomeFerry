#![forbid(unsafe_code)]

mod backup;
mod config;
mod dashboard;
mod diagnostics;
mod hap;
mod http;
mod inventory;
mod management;
mod mi_account;
mod miot;
mod private;
mod xiaomi;

use std::{
    env,
    future::Future,
    io,
    net::{Ipv4Addr, SocketAddrV4},
    path::{Path, PathBuf},
    process::ExitCode,
};

use tokio::{net::TcpListener, signal};

const VERSION: &str = match option_env!("HOMEFERRY_BUILD_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let directory =
        env::var_os("HOMEFERRY_STATE_DIR").map_or_else(|| PathBuf::from("data"), PathBuf::from);
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if !args.is_empty() {
        return match backup::command(&directory, &args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => report_failure(&error),
        };
    }
    let _logging = match diagnostics::init(&directory) {
        Ok(logging) => logging,
        Err(error) => return report_failure(&*error),
    };
    tracing::info!(version = VERSION, "HomeFerry starting");
    match run(&directory).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => report_failure(&error),
    }
}

fn report_failure(error: &dyn std::error::Error) -> ExitCode {
    eprintln!("HomeFerry: {error}");
    ExitCode::FAILURE
}

async fn run(directory: &Path) -> io::Result<()> {
    let config::Settings {
        management_address,
        admin,
        hap,
    } = config::Settings::from_env()?;
    let site = management::Site::new(management_address);
    let listener = Listener::Management.bind(management_address).await?;
    let shutdown = shutdown_signal().map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("Cannot register shutdown signals: {error}"),
        )
    })?;
    let mut router = http::router();
    let xiaomi = xiaomi::management(site.clone(), directory)?;
    router = router.merge(xiaomi.router.clone());
    let hap = if let Some((settings, code)) = hap {
        let (handle, address) =
            hap::start(settings, code, directory, Some(xiaomi.devices.clone())).await?;
        tracing::info!(%address, "HomeKit HAP listener started");
        Some(handle)
    } else {
        None
    };
    router = router.merge(dashboard::router(dashboard::Settings {
        site: site.clone(),
        requires_login: admin.is_some(),
        hap: hap.as_ref().map(hap::Handle::status_reader),
    }));
    if let Some(admin) = admin {
        router = management::with_login(router, site, admin);
    }
    let router = router.layer(axum::middleware::from_fn(diagnostics::management));
    if hap.is_none() {
        let candidate_hap_ip = detect_private_ipv4_hint().map(|ip| ip.to_string());
        tracing::info!(
            candidate_hap_ip = candidate_hap_ip.as_deref(),
            "HomeKit HAP listener disabled; set HOMEFERRY_HAP_ADDRESS to enable"
        );
    }
    tracing::info!(address = %management_address, hap_enabled = hap.is_some(), "management listener started");
    let result = axum::serve(listener, router)
        .with_graceful_shutdown(shutdown)
        .await;
    if let Some(hap) = hap {
        hap.shutdown().await?;
    }
    xiaomi.drain().await?;
    result.map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("Management HTTP server at {management_address} stopped: {error}"),
        )
    })?;
    tracing::info!("management listener stopped");
    Ok(())
}

#[derive(Clone, Copy)]
pub(crate) enum Listener {
    Management,
    HomeKit,
}

impl Listener {
    pub(crate) async fn bind(self, address: SocketAddrV4) -> io::Result<TcpListener> {
        TcpListener::bind(address)
            .await
            .map_err(|error| self.bind_error(address, error, detect_private_ipv4_hint()))
    }

    fn bind_error(
        self,
        address: SocketAddrV4,
        error: io::Error,
        candidate_ip: Option<Ipv4Addr>,
    ) -> io::Error {
        let (name, port_var) = match self {
            Self::Management => ("management HTTP", config::MANAGEMENT_PORT),
            Self::HomeKit => ("HomeKit HAP", config::HAP_PORT),
        };
        let candidate_hint = candidate_ip
            .filter(|ip| *ip != *address.ip())
            .map(|ip| format!(" Detected primary local IPv4: {ip}."))
            .unwrap_or_default();
        let hint = match (self, error.kind()) {
            (Self::HomeKit, io::ErrorKind::AddrNotAvailable) => format!(
                "Set {} to an IPv4 address assigned to the machine running HomeFerry. In Docker Compose, check network_mode: host and run `ip -4 addr` on the Linux host to find its LAN IPv4 address.{candidate_hint}",
                config::HAP_ADDRESS
            ),
            (Self::Management, io::ErrorKind::AddrNotAvailable) => format!(
                "Set {} to 127.0.0.1 or an IPv4 address assigned to the machine running HomeFerry.{candidate_hint}",
                config::MANAGEMENT_IP
            ),
            (_, io::ErrorKind::AddrInUse) => format!(
                "TCP port {} is already in use. Stop the conflicting service or change {port_var}.",
                address.port()
            ),
            (_, io::ErrorKind::PermissionDenied) => {
                format!("Check port permissions or set {port_var} to an available port above 1023.")
            }
            (Self::HomeKit, _) => format!("Check {} and {port_var}.", config::HAP_ADDRESS),
            (Self::Management, _) => {
                format!(
                    "Check {} and {port_var}. Use an IPv4 address assigned to the machine running HomeFerry.",
                    config::MANAGEMENT_IP
                )
            }
        };
        io::Error::new(
            error.kind(),
            format!("Cannot bind {name} listener to {address} ({error}). {hint}"),
        )
    }
}

/// 通过内核路由表探测默认出站私网或链路本地 IPv4（不发送任何网络数据包），用于启动提示。
fn detect_private_ipv4_hint() -> Option<Ipv4Addr> {
    let socket = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 80)).ok()?;
    let std::net::SocketAddr::V4(local) = socket.local_addr().ok()? else {
        return None;
    };
    let ip = *local.ip();
    (ip.is_private() || ip.is_link_local()).then_some(ip)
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
    fn bind_errors_show_the_endpoint_and_corrective_setting() {
        let endpoint = "192.168.1.50:51900".parse().unwrap();
        for (listener, kind, name, variable) in [
            (
                Listener::HomeKit,
                io::ErrorKind::AddrNotAvailable,
                "HomeKit HAP",
                config::HAP_ADDRESS,
            ),
            (
                Listener::HomeKit,
                io::ErrorKind::AddrInUse,
                "HomeKit HAP",
                config::HAP_PORT,
            ),
            (
                Listener::Management,
                io::ErrorKind::AddrInUse,
                "management HTTP",
                config::MANAGEMENT_PORT,
            ),
        ] {
            let error = listener.bind_error(endpoint, io::Error::from(kind), None);
            assert_eq!(error.kind(), kind);
            let message = error.to_string();
            assert!(
                message.contains(name)
                    && message.contains(&endpoint.to_string())
                    && message.contains(variable)
            );
        }
        let hinted = Listener::HomeKit.bind_error(
            endpoint,
            io::Error::from(io::ErrorKind::AddrNotAvailable),
            Some(Ipv4Addr::new(192, 168, 1, 88)),
        );
        assert!(hinted.to_string().contains("192.168.1.88"));
    }
}
