mod live;
pub(crate) use live::{bridge_candidate, bridge_profile, describe_mapping, project};

pub(crate) const MAX_ACCESSORIES: usize = 150;
mod model;
mod pairing;
mod setup_qr;
mod store;
mod wire;

use std::{
    io,
    net::{Ipv4Addr, SocketAddrV4},
    path::Path,
    sync::{
        Arc, Weak,
        atomic::{AtomicU16, Ordering},
    },
};

use crate::xiaomi::Devices;
use base64::{Engine, engine::general_purpose::STANDARD};
use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};
use model::{Graph, Subscriptions, TimedWrite};
use pairing::{Handshake, Pairing, Secure};
use serde::Deserialize;
use store::{Store, Topology};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::oneshot,
    task::{JoinHandle, JoinSet},
    time::{Duration, Instant, sleep_until},
};
use wire::{Response, Wire};
use zeroize::Zeroizing;

const SERVICE: &str = "_hap._tcp.local.";
const MAX_CONNECTIONS: usize = 16;
const CLEAR_IDLE: Duration = Duration::from_secs(15);
const VERIFIED_IDLE: Duration = Duration::from_secs(90 * 60 * 60);
const TOPOLOGY_GRACE: Duration = Duration::from_millis(500);

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Settings {
    pub(crate) address: Ipv4Addr,
    pub(crate) port: u16,
    pub(crate) advertise: bool,
    pub(crate) switch_name: String,
    pub(crate) second_switch: bool,
    pub(crate) live: bool,
    pub(crate) spec_url: Option<url::Url>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            address: Ipv4Addr::LOCALHOST,
            port: 51826,
            advertise: false,
            switch_name: "HomeFerry switch".into(),
            second_switch: false,
            live: false,
            spec_url: None,
        }
    }
}

struct Bridge {
    graph: Graph,
    store: Arc<Store>,
    pairing: Pairing,
    last_read_revision: AtomicU16,
}
pub(crate) struct Handle {
    stop: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<io::Result<()>>>,
    status: StatusReader,
}

#[derive(Clone)]
pub(crate) struct StatusReader {
    bridge: Weak<Bridge>,
    address: SocketAddrV4,
    advertise: bool,
}

#[derive(serde::Serialize)]
pub(crate) struct Status {
    mode: &'static str,
    address: SocketAddrV4,
    advertise: bool,
    paired: bool,
    accessories: usize,
    published_devices: Vec<String>,
    revision: u16,
    last_read_revision: Option<u16>,
}

impl StatusReader {
    pub(crate) fn setup_qr(&self) -> io::Result<Option<Vec<u8>>> {
        let Some(bridge) = self
            .bridge
            .upgrade()
            .filter(|bridge| self.advertise && !bridge.store.paired())
        else {
            return Ok(None);
        };
        bridge.pairing.setup_qr().map(Some)
    }

    pub(crate) async fn refresh(&self) -> io::Result<Option<u16>> {
        let Some(bridge) = self.bridge.upgrade().filter(|_| self.advertise) else {
            return Ok(None);
        };
        let revision = bridge
            .store
            .refresh_configuration()
            .await
            .map_err(|_| io::Error::other("could not persist HAP configuration revision"))?;
        bridge.graph.topology_changed.send_replace(revision);
        tracing::info!(revision, "HomeKit configuration refresh requested");
        Ok(Some(revision))
    }

    pub(crate) async fn reset_pairings(&self) -> io::Result<Option<()>> {
        let Some(bridge) = self.bridge.upgrade() else {
            return Ok(None);
        };
        let revision = bridge
            .store
            .reset_pairings()
            .await
            .map_err(|_| io::Error::other("could not reset HAP pairings"))?;
        bridge.last_read_revision.store(0, Ordering::Relaxed);
        tracing::info!(revision, "HomeKit pairings reset from dashboard");
        Ok(Some(()))
    }

    pub(crate) fn status(&self) -> Option<Status> {
        let bridge = self.bridge.upgrade()?;
        Some(Status {
            mode: if bridge.graph.live.is_some() {
                "live"
            } else {
                "synthetic"
            },
            address: self.address,
            advertise: self.advertise,
            paired: bridge.store.paired(),
            accessories: bridge.graph.count(),
            published_devices: bridge
                .graph
                .live
                .as_ref()
                .map_or_else(Vec::new, live::Live::published_devices),
            revision: bridge.store.revision(),
            last_read_revision: std::num::NonZeroU16::new(
                bridge.last_read_revision.load(Ordering::Relaxed),
            )
            .map(std::num::NonZeroU16::get),
        })
    }
}
impl Handle {
    pub(crate) fn status_reader(&self) -> StatusReader {
        self.status.clone()
    }

    pub(crate) async fn shutdown(mut self) -> io::Result<()> {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(task) = self.task.take() {
            return task.await.map_err(io::Error::other)?;
        }
        Ok(())
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

pub(crate) async fn start(
    settings: Settings,
    setup_code: Option<Zeroizing<String>>,
    directory: &Path,
    devices: Option<Devices>,
) -> io::Result<(Handle, SocketAddrV4)> {
    if settings.address.is_unspecified()
        || settings.address.is_multicast()
        || settings.address.is_broadcast()
        || (settings.advertise && settings.address.is_loopback())
        || (!settings.address.is_loopback()
            && !settings.address.is_private()
            && !settings.address.is_link_local())
    {
        return Err(io::Error::other(
            "Invalid HomeKit HAP address. Use a private or link-local IPv4 address, or disable advertisement for a loopback address.",
        ));
    }
    if settings.switch_name.trim().is_empty()
        || settings.switch_name.len() > 64
        || settings.switch_name.chars().any(char::is_control)
    {
        return Err(io::Error::other(
            "HOMEFERRY_HAP_SWITCH_NAME (switch_name in JSON) must contain 1 to 64 bytes of text without control characters.",
        ));
    }
    let code = setup_code
        .map(|code| {
            canonical_code(code).ok_or_else(|| io::Error::other("Invalid HomeKit setup code. Set HOMEFERRY_HAP_SETUP_CODE or HOMEFERRY_HAP_SETUP_CODE_FILE to eight digits (optionally formatted XXX-XX-XXX). Repeated or common sequential PINs are prohibited."))
        })
        .transpose()?;
    let listener = crate::Listener::HomeKit
        .bind(SocketAddrV4::new(settings.address, settings.port))
        .await?;
    let std::net::SocketAddr::V4(address) = listener.local_addr()? else {
        return Err(io::Error::other("expected IPv4 HAP address"));
    };
    let remote = if settings.live {
        let devices = devices
            .ok_or_else(|| io::Error::other("live HAP requires Xiaomi inventory settings"))?;
        let spec_url = settings
            .spec_url
            .unwrap_or_else(|| url::Url::parse(crate::miot::SPEC_URL).expect("constant spec URL"));
        if (spec_url.scheme() != "https"
            && !(cfg!(test)
                && spec_url.scheme() == "http"
                && spec_url.host_str() == Some("127.0.0.1")))
            || !spec_url.username().is_empty()
            || spec_url.password().is_some()
            || spec_url.query().is_some()
            || spec_url.fragment().is_some()
            || spec_url.host().is_none()
        {
            return Err(io::Error::other(
                "HOMEFERRY_HAP_SPEC_URL (spec_url in JSON) must be an absolute HTTPS URL without credentials, query parameters or a fragment.",
            ));
        }
        devices.set_bridge_spec_endpoint(spec_url);
        Some(devices)
    } else {
        None
    };
    let topology = Topology {
        switch_name: settings.switch_name,
        second_switch: settings.second_switch,
        live: settings.live,
        schema: 8,
        firmware: env!("CARGO_PKG_VERSION").into(),
    };
    let store = Arc::new(Store::open(directory, topology.clone())?);
    let code = match code {
        Some(code) => code,
        None => store.generated_setup_code()?,
    };
    let live = if let Some(devices) = remote {
        Some(live::Live::new(devices, &store).await)
    } else {
        None
    };
    let mdns = if settings.advertise {
        Some(Advertisement::new(address, &store).map_err(|error| {
            io::Error::new(error.kind(), format!("Cannot start HomeKit mDNS advertisement for {address} on UDP 5353 ({error}). Check that the selected LAN interface is up and permits multicast."))
        })?)
    } else {
        None
    };
    let bridge = Arc::new(Bridge {
        graph: Graph::new(topology, live),
        pairing: Pairing::new(Arc::clone(&store), code),
        last_read_revision: AtomicU16::new(0),
        store,
    });
    let status = StatusReader {
        bridge: Arc::downgrade(&bridge),
        address,
        advertise: settings.advertise,
    };
    let (stop, signal) = oneshot::channel();
    let task = tokio::spawn(async move {
        let worker = bridge.graph.live.is_some().then(|| {
            let bridge = bridge.clone();
            tokio::spawn(async move {
                if let Some(live) = &bridge.graph.live {
                    live.run(&bridge.graph, &bridge.store).await;
                }
            })
        });
        let result = listen(listener, bridge, mdns, signal).await;
        if let Some(worker) = worker {
            worker.abort();
            let _ = worker.await;
        }
        result
    });
    Ok((
        Handle {
            stop: Some(stop),
            task: Some(task),
            status,
        },
        address,
    ))
}

fn canonical_code(code: Zeroizing<String>) -> Option<Zeroizing<String>> {
    let digits = Zeroizing::new(
        if code.len() == 8 && code.bytes().all(|b| b.is_ascii_digit()) {
            code.to_string()
        } else if code.len() == 10
            && code.as_bytes()[3] == b'-'
            && code.as_bytes()[6] == b'-'
            && code
                .bytes()
                .enumerate()
                .all(|(i, b)| i == 3 || i == 6 || b.is_ascii_digit())
        {
            code.replace('-', "")
        } else {
            return None;
        },
    );
    if digits.bytes().all(|b| b == digits.as_bytes()[0])
        || digits.as_str() == "12345678"
        || digits.as_str() == "87654321"
    {
        return None;
    }
    Some(Zeroizing::new(format!(
        "{}-{}-{}",
        &digits[..3],
        &digits[3..5],
        &digits[5..]
    )))
}

async fn listen(
    listener: TcpListener,
    bridge: Arc<Bridge>,
    mdns: Option<Advertisement>,
    mut stop: oneshot::Receiver<()>,
) -> io::Result<()> {
    let mut connections = JoinSet::new();
    let mut seq = 0u64;
    let mut updated = bridge.store.updates.subscribe();
    let mut announced = (bridge.store.paired(), bridge.store.revision());
    let mut advertise_at = None;
    let result = loop {
        tokio::select! {
            biased;
            _ = &mut stop => break Ok(()),
            _ = connections.join_next(), if !connections.is_empty() => {},
            Ok(()) = updated.changed() => {
                let paired = *updated.borrow_and_update();
                if (paired, bridge.store.revision()) != announced && mdns.is_some() {
                    // Let the final pairing response reach the controller before changing sf.
                    advertise_at = Some(Instant::now() + Duration::from_millis(250));
                }
            }
            _ = sleep_until(advertise_at.unwrap_or_else(Instant::now)), if advertise_at.is_some() => {
                advertise_at = None;
                let paired = bridge.store.paired();
                let state = (paired, bridge.store.revision());
                if state != announced && let Some(mdns) = &mdns {
                    match mdns.publish(&bridge.store, paired) {
                        Ok(()) => announced = state,
                        Err(error) => tracing::warn!(address = %mdns.address, %error, "Could not update HomeKit mDNS advertisement"),
                    }
                }
            }
            socket = listener.accept(), if connections.len() < MAX_CONNECTIONS => {
                let (socket, _) = match socket {
                    Ok(socket) => socket,
                    Err(error) if matches!(error.kind(), io::ErrorKind::Interrupted | io::ErrorKind::ConnectionAborted | io::ErrorKind::ConnectionReset) => continue,
                    Err(error) => break Err(error),
                };
                seq = seq.wrapping_add(1);
                let bridge = Arc::clone(&bridge);
                connections.spawn(async move {
                    if let Err(error) = connection(socket, bridge, seq).await {
                        tracing::debug!(kind = ?error.kind(), "HomeKit connection ended with an error");
                    }
                });
            }
        }
    };
    connections.shutdown().await;
    if let Some(mdns) = mdns {
        mdns.shutdown().await;
    }
    result
}

async fn connection(socket: TcpStream, bridge: Arc<Bridge>, source: u64) -> io::Result<()> {
    let mut wire = Wire::new(socket);
    let mut handshake = Handshake::default();
    let mut session: Option<Secure> = None;
    let mut events = bridge.graph.changes.subscribe();
    let mut membership = bridge.store.updates.subscribe();
    let mut topology = bridge.graph.topology_changed.subscribe();
    let mut reconnect_at = None;
    let mut subscriptions = Subscriptions::new();
    let mut timed_write = TimedWrite::default();
    let mut deadline = Instant::now() + CLEAR_IDLE;
    loop {
        if session
            .as_ref()
            .is_some_and(|session| !active(&bridge.store, session))
        {
            break;
        }
        tokio::select! {
            biased;
            _ = sleep_until(deadline) => break,
            _ = sleep_until(reconnect_at.unwrap_or_else(Instant::now)), if reconnect_at.is_some() => break,
            Ok(()) = topology.changed(), if session.is_some() => {
                // Give the updated configuration number time to reach the LAN.
                reconnect_at.get_or_insert_with(|| Instant::now() + TOPOLOGY_GRACE);
            }
            _ = membership.changed(), if session.is_some() => {},
            change = events.recv(), if session.is_some() && !subscriptions.is_empty() => {
                match change {
                    Ok(change) if change.source != source && subscriptions.contains(&(change.aid, change.iid)) => {
                        if session.as_ref().is_some_and(|session| active(&bridge.store, session)) {
                            wire.write(change.response(), true, false).await?;
                            deadline = Instant::now() + VERIFIED_IDLE;
                        }
                    }
                    Ok(_) => (),
                    Err(_) => break,
                }
            }
            request = wire.read() => {
                let Some(request) = request? else { break; };
                let route = request.target.split('?').next().unwrap_or_default();
                let mut accessories_revision = None;
                let response = if route == "/identify" && bridge.store.paired() {
                    Response::json(400, serde_json::json!({"status": -70401}))
                } else if let Some(session) = &session {
                    if !active(&bridge.store, session) { break; }
                    match (request.method.as_str(), route) {
                        ("GET", "/accessories") => {
                            accessories_revision = Some(bridge.store.revision());
                            bridge.graph.accessories(&bridge.store.id)
                        },
                        ("GET", "/characteristics") => bridge.graph.get(&request.target, &subscriptions, &bridge.store.id),
                        ("PUT", "/prepare") => timed_write.prepare(&request.body, source),
                        ("PUT", "/characteristics") => {
                            if subscriptions.is_empty() { events = bridge.graph.changes.subscribe(); }
                            bridge.graph.put(&request.body, &mut subscriptions, &mut timed_write, source).await
                        }
                        ("POST", "/pair-setup" | "/pair-verify") => Response::empty(400),
                        ("POST", "/pairings") => bridge.pairing.manage(session, &request.body).await,
                        _ => {
                            let method = match request.method.as_str() {
                                "GET" => "GET",
                                "PUT" => "PUT",
                                "POST" => "POST",
                                _ => "other",
                            };
                            let route = match route {
                                "/prepare" => "prepare",
                                "/secure-message" => "secure-message",
                                "/accessories" => "accessories",
                                "/characteristics" => "characteristics",
                                "/pairings" => "pairings",
                                "/resource" => "resource",
                                _ => "other",
                            };
                            tracing::debug!(session = source, method, route, "Unsupported verified HomeKit request");
                            Response::empty(404)
                        },
                    }
                } else {
                    match (request.method.as_str(), route) {
                        ("POST", "/pair-setup") => bridge.pairing.setup(&mut handshake, &request.body).await,
                        ("POST", "/pair-verify") => {
                            let (response, verified) = bridge.pairing.verify(&mut handshake, &request.body);
                            if let Some(verified) = verified {
                                wire.write(response, false, request.close).await?;
                                if request.close { break; }
                                wire.secure(&verified.read_key, &verified.write_key)?;
                                topology.borrow_and_update();
                                session = Some(verified);
                                tracing::debug!("HomeKit controller verified");
                                deadline = Instant::now() + VERIFIED_IDLE;
                                continue;
                            }
                            response
                        }
                        ("POST", "/identify") => Response::empty(204),
                        ("GET", "/accessories") | ("GET" | "PUT", "/characteristics") | ("PUT", "/prepare") => {
                            Response::json(470, serde_json::json!({"status": -70411}))
                        }
                        (_, "/accessories" | "/characteristics" | "/pairings") => Response::empty(470),
                        _ => Response::empty(404),
                    }
                };
                if route == "/characteristics" && session.is_some() {
                    let method = match request.method.as_str() {
                        "GET" => "GET",
                        "PUT" => "PUT",
                        _ => "other",
                    };
                    tracing::debug!(session = source, method, status = response.status, "HomeKit characteristic response");
                }
                wire.write(response, false, request.close).await?;
                if let Some(revision) = accessories_revision {
                    bridge.last_read_revision.store(revision, Ordering::Relaxed);
                    tracing::info!(revision, "HomeKit controller read accessories");
                }
                if request.close { break; }
                if session.is_some() { deadline = Instant::now() + VERIFIED_IDLE; }
            }
        }
    }
    Ok(())
}

fn active(store: &Store, session: &Secure) -> bool {
    store
        .peer(&session.id)
        .is_some_and(|peer| peer.key == session.peer_key)
}

struct Advertisement {
    daemon: ServiceDaemon,
    address: SocketAddrV4,
    instance: String,
}
impl Advertisement {
    fn new(address: SocketAddrV4, store: &Store) -> io::Result<Self> {
        let daemon = ServiceDaemon::new().map_err(io::Error::other)?;
        daemon
            .disable_interface(IfKind::All)
            .map_err(io::Error::other)?;
        daemon
            .enable_interface(IfKind::Addr((*address.ip()).into()))
            .map_err(io::Error::other)?;
        let mdns = Self {
            daemon,
            address,
            instance: format!("HomeFerry {}", store.host_label),
        };
        if let Err(error) = mdns.publish(store, store.paired()) {
            let _ = mdns.daemon.shutdown();
            return Err(error);
        }
        Ok(mdns)
    }
    fn publish(&self, store: &Store, paired: bool) -> io::Result<()> {
        let record = service_record(self.address, &self.instance, store, paired)?;
        self.daemon.register(record).map_err(io::Error::other)
    }

    async fn shutdown(self) {
        if let Ok(receiver) = self
            .daemon
            .unregister(&format!("{}.{SERVICE}", self.instance))
        {
            let _ = tokio::time::timeout(Duration::from_secs(1), receiver.recv_async()).await;
        }
        let _ = self.daemon.shutdown();
    }
}

fn service_record(
    address: SocketAddrV4,
    instance: &str,
    store: &Store,
    paired: bool,
) -> io::Result<ServiceInfo> {
    let txt = [
        ("id", store.id.clone()),
        ("c#", store.revision().to_string()),
        ("s#", "1".into()),
        ("sf", if paired { "0" } else { "1" }.into()),
        ("ff", "0".into()),
        ("pv", "1.1".into()),
        ("ci", setup_qr::CATEGORY.to_string()),
        (
            "sh",
            STANDARD.encode(hap_crypto::setup_hash(&store.setup_id, &store.id)),
        ),
        ("md", "HomeFerry".into()),
    ];
    ServiceInfo::new(
        SERVICE,
        instance,
        &format!("homeferry-{}.local.", store.host_label),
        std::net::IpAddr::V4(*address.ip()),
        address.port(),
        &txt[..],
    )
    .map_err(io::Error::other)
}

#[cfg(test)]
mod tests;
