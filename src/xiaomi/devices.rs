use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    sync::Arc,
};

use axum::{
    Json, Router,
    extract::{Form, State},
    http::StatusCode,
    response::Redirect,
    routing::{get, post},
};
use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{Inner, TABLE, access, complete, inventory_routes, permit, rotate};
use crate::{hap, inventory, miot};

mod bridge_specs;
pub(super) use bridge_specs::BridgeSpecs;

#[derive(Clone)]
pub(crate) struct Devices(pub(super) Arc<Inner>);

#[derive(Clone)]
pub(crate) struct LiftAcknowledgement {
    pub(crate) link: [u8; 16],
    pub(crate) property: miot::Property,
    pub(crate) value: Value,
}

pub(super) async fn record_lift(inner: &Inner, property: miot::Property, value: Value) {
    if let Some(credentials) = inner.account.lock().await.credentials.as_ref() {
        let _ = inner.lift_commands.send(LiftAcknowledgement {
            link: credentials.link,
            property,
            value,
        });
    }
}

#[derive(Debug)]
pub(crate) enum ReadError {
    Busy,
    Offline,
}

pub(super) const SELECT: &str = "/api/miot/inventory/select";

pub(super) fn router() -> Router<Arc<Inner>> {
    Router::new().route(SELECT, post(select)).route(
        "/api/miot/inventory/selection",
        get(read_selection).post(update_selection),
    )
}

fn scope(snapshot: &inventory::Snapshot) -> Option<String> {
    let account = snapshot.account_id.as_deref()?;
    let data = format!("xiaomi\0{}\0{account}", snapshot.region);
    Some(format!("{:x}", Sha256::digest(data.as_bytes())))
}

fn split_channel<'a>(id: &'a str, model: Option<&str>) -> Option<(&'a str, u16)> {
    if model != Some("lumi.ctrl_neutral2.v1") {
        return None;
    }
    let (parent, suffix) = id.rsplit_once('.')?;
    match suffix {
        "s2" => Some((parent, 2)),
        "s3" => Some((parent, 3)),
        _ => None,
    }
}

fn provider_property(
    snapshot: &inventory::Snapshot,
    property: &miot::Property,
) -> Option<miot::Property> {
    let device = snapshot
        .devices
        .iter()
        .find(|device| device.id == property.did)?;
    let (did, channel) = relay_route(snapshot, device)?;
    if channel.is_some_and(|channel| property.siid != channel || property.piid != 1) {
        return None;
    }
    Some(miot::Property {
        did: did.into(),
        ..property.clone()
    })
}

fn bridge_candidate<'a>(
    snapshot: &inventory::Snapshot,
    device: &'a inventory::Device,
) -> Option<(&'a str, Option<u16>)> {
    let urn = device
        .spec_type
        .as_deref()
        .filter(|urn| hap::bridge_candidate(urn))?;
    let (_, channel) = relay_route(snapshot, device)?;
    Some((urn, channel))
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum BridgePreview {
    Verified {
        capabilities: BTreeSet<&'static str>,
        accessories: u8,
    },
    Unverified,
    SpecificationUnavailable,
    Unsupported,
    MissingRelayParent,
    ProfileMismatch,
}

async fn bridge_previews(
    inner: &Inner,
    snapshot: &inventory::Snapshot,
) -> BTreeMap<String, BridgePreview> {
    let urns = snapshot
        .devices
        .iter()
        .filter_map(|device| bridge_candidate(snapshot, device).map(|(urn, _)| urn))
        .collect();
    let profiles = inner.bridge_specs.resolve_many(&inner.client, urns).await;
    snapshot
        .devices
        .iter()
        .map(|device| {
            let preview = match (
                device.spec_type.as_deref(),
                bridge_candidate(snapshot, device),
            ) {
                (_, Some((urn, channel))) => match profiles.get(urn) {
                    Some(spec) => match hap::bridge_profile(urn, spec, channel) {
                        Some(profile) => BridgePreview::Verified {
                            capabilities: hap::describe_profile(&profile),
                            accessories: hap::profile_accessory_count(&profile),
                        },
                        None => BridgePreview::ProfileMismatch,
                    },
                    None => BridgePreview::SpecificationUnavailable,
                },
                _ if miot::protected_outlet(
                    device.model.as_deref(),
                    device.spec_type.as_deref(),
                ) =>
                {
                    BridgePreview::Unsupported
                }
                (None, _) => BridgePreview::Unverified,
                (Some(urn), _) if hap::bridge_candidate(urn) => BridgePreview::MissingRelayParent,
                _ => BridgePreview::Unsupported,
            };
            (device.id.clone(), preview)
        })
        .collect()
}

async fn bridge_capabilities(
    inner: &Inner,
    snapshot: &inventory::Snapshot,
) -> BTreeMap<String, BTreeSet<&'static str>> {
    bridge_previews(inner, snapshot)
        .await
        .into_iter()
        .filter_map(|(id, preview)| match preview {
            BridgePreview::Verified { capabilities, .. } => Some((id, capabilities)),
            _ => None,
        })
        .collect()
}

pub(super) fn relay_route<'a>(
    snapshot: &inventory::Snapshot,
    device: &'a inventory::Device,
) -> Option<(&'a str, Option<u16>)> {
    if miot::protected_outlet(device.model.as_deref(), device.spec_type.as_deref()) {
        return None;
    }
    let Some((parent, channel)) = split_channel(&device.id, device.model.as_deref()) else {
        return Some((&device.id, None));
    };
    snapshot
        .devices
        .iter()
        .any(|physical| {
            physical.id == parent
                && physical.model == device.model
                && physical.spec_type == device.spec_type
        })
        .then_some((parent, Some(channel)))
}

fn selection(inner: &Inner, scope: &str) -> Result<BTreeSet<String>, StatusCode> {
    let database_error = |_| StatusCode::INTERNAL_SERVER_ERROR;
    let read = inner.store.begin_read().map_err(database_error)?;
    let table = read
        .open_table(TABLE)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let key = format!("selected/{scope}");
    let Some(row) = table
        .get(key.as_str())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    else {
        return Ok(BTreeSet::new());
    };
    serde_json::from_slice(row.value()).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[derive(Deserialize)]
struct Selection {
    id: String,
    selected: bool,
}

#[derive(Serialize)]
struct SelectionView {
    enabled: bool,
    selected: BTreeSet<String>,
    selectable: Vec<String>,
    capabilities: BTreeMap<String, BTreeSet<&'static str>>,
    previews: BTreeMap<String, BridgePreview>,
    limit: usize,
}

async fn read_selection(
    State(inner): State<Arc<Inner>>,
) -> Result<Json<SelectionView>, StatusCode> {
    let mut result = SelectionView {
        enabled: false,
        selected: BTreeSet::new(),
        selectable: Vec::new(),
        capabilities: BTreeMap::new(),
        previews: BTreeMap::new(),
        limit: miot::MAX_SELECTION,
    };
    if let Some(snapshot) = inventory_routes::snapshot(&inner).await
        && let Some(scope) = scope(&snapshot)
    {
        result.enabled = true;
        result.selected = selection(&inner, &scope)?;
        result.previews = bridge_previews(&inner, &snapshot).await;
        result.capabilities = result
            .previews
            .iter()
            .filter_map(|(id, preview)| match preview {
                BridgePreview::Verified { capabilities, .. } => {
                    Some((id.clone(), capabilities.clone()))
                }
                _ => None,
            })
            .collect();
        result.selectable = result.capabilities.keys().cloned().collect();
    }
    Ok(Json(result))
}

async fn update_selection(
    State(inner): State<Arc<Inner>>,
    Json(change): Json<Selection>,
) -> Result<StatusCode, StatusCode> {
    change_selection(inner, change).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn select(
    State(inner): State<Arc<Inner>>,
    Form(change): Form<Selection>,
) -> Result<Redirect, StatusCode> {
    change_selection(inner, change).await?;
    Ok(Redirect::to(inventory_routes::VIEW))
}

async fn change_selection(inner: Arc<Inner>, change: Selection) -> Result<(), StatusCode> {
    if change.id.is_empty() || change.id.len() > 128 {
        return Err(StatusCode::BAD_REQUEST);
    }
    let snapshot = inventory_routes::snapshot(&inner)
        .await
        .ok_or(StatusCode::CONFLICT)?;
    let scope = scope(&snapshot).ok_or(StatusCode::CONFLICT)?;
    let id = change.id;
    if change.selected {
        let device = snapshot
            .devices
            .iter()
            .find(|device| device.id == id)
            .ok_or(StatusCode::BAD_REQUEST)?;
        let (urn, channel) = bridge_candidate(&snapshot, device).ok_or(StatusCode::BAD_REQUEST)?;
        let spec = inner
            .bridge_specs
            .resolve(&inner.client, urn)
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        if hap::bridge_profile(urn, &spec, channel).is_none() {
            return Err(StatusCode::BAD_REQUEST);
        }
    }
    let operation = permit(&inner)?;
    complete(operation, async move {
        let current = inventory_routes::snapshot(&inner)
            .await
            .ok_or(StatusCode::CONFLICT)?;
        if !Arc::ptr_eq(&current, &snapshot) {
            return Err(StatusCode::CONFLICT);
        }
        let mut selected = selection(&inner, &scope)?;
        if change.selected {
            selected.insert(id);
            if selected.len() > miot::MAX_SELECTION {
                return Err(StatusCode::CONFLICT);
            }
        } else {
            selected.remove(&id);
        }
        let database = inner.store.clone();
        tokio::task::spawn_blocking(move || {
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                let bytes = serde_json::to_vec(&selected)?;
                let tx = database.begin_write()?;
                {
                    tx.open_table(TABLE)?
                        .insert(format!("selected/{scope}").as_str(), bytes.as_slice())?;
                }
                tx.commit()?;
                Ok(())
            })();
            result.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
        })
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)??;
        Ok(())
    })
    .await
}

pub(super) async fn selection_buttons(
    output: &mut String,
    inner: &Inner,
    snapshot: &inventory::Snapshot,
) {
    let Some(scope) = scope(snapshot) else {
        output.push_str(
            "<p>Bridge selection requires an owned home with a provider account identifier.</p>",
        );
        return;
    };
    let Ok(selected) = selection(inner, &scope) else {
        output.push_str("<p>Unable to load bridge selection.</p>");
        return;
    };
    output.push_str("<h2>HomeKit selection</h2><p>Only supported capabilities are exposed. Use the HAP listener's live mode to enable the bridge.</p><ul>");
    let supported = bridge_capabilities(inner, snapshot).await;
    for device in &snapshot.devices {
        if !selected.contains(&device.id) && !supported.contains_key(&device.id) {
            continue;
        }
        selection_button(
            output,
            &device.id,
            &device.name,
            selected.contains(&device.id),
        );
    }
    for id in selected
        .iter()
        .filter(|id| !snapshot.devices.iter().any(|device| &device.id == *id))
    {
        selection_button(output, id, "Missing device", true);
    }
    output.push_str("</ul>");
}

fn selection_button(output: &mut String, id: &str, name: &str, selected: bool) {
    let _ = write!(
        output,
        "<li><form method=\"post\" action=\"{SELECT}\"><input type=\"hidden\" name=\"id\" value=\"{}\"><input type=\"hidden\" name=\"selected\" value=\"{}\">{} <button>{}</button></form></li>",
        inventory_routes::escape(id),
        !selected,
        inventory_routes::escape(name),
        if selected { "Remove" } else { "Bridge" }
    );
}

impl Devices {
    pub(crate) fn set_bridge_spec_endpoint(&self, endpoint: url::Url) {
        self.0.bridge_specs.set_endpoint(endpoint);
    }

    pub(crate) async fn bridge_specs(
        &self,
        urns: BTreeSet<&str>,
    ) -> BTreeMap<String, Arc<miot::Profile>> {
        self.0.bridge_specs.resolve_many(&self.0.client, urns).await
    }

    pub(crate) fn lift_acknowledgements(
        &self,
    ) -> tokio::sync::broadcast::Receiver<LiftAcknowledgement> {
        self.0.lift_commands.subscribe()
    }

    pub(crate) async fn link(&self) -> Option<[u8; 16]> {
        let account = self.0.account.lock().await;
        account
            .credentials
            .as_ref()
            .map(|credentials| credentials.link)
            .or_else(|| {
                account
                    .reauthorization
                    .as_ref()
                    .map(|previous| previous.link)
            })
    }

    pub(crate) async fn inventory(&self) {
        let _ = inventory_routes::synchronize(self.0.clone()).await;
    }

    pub(crate) async fn chosen(&self) -> Option<Vec<(String, miot::Device)>> {
        let account = self.0.account.lock().await;
        let Some(snapshot) = account.inventory.snapshot() else {
            return if account.credentials.is_none() && account.reauthorization.is_none() {
                Some(Vec::new())
            } else {
                None
            };
        };
        drop(account);
        let Some(scope) = scope(&snapshot) else {
            return Some(Vec::new());
        };
        let selected = selection(&self.0, &scope).ok()?;
        let devices = snapshot
            .devices
            .iter()
            .filter(|device| selected.contains(&device.id))
            .filter_map(|d| {
                let (urn, switch_channel) = bridge_candidate(&snapshot, d)?;
                Some((
                    d.id.clone(),
                    miot::Device {
                        key: format!("{scope}/{}", d.id),
                        name: d.name.clone(),
                        urn: urn.to_owned(),
                        switch_channel,
                    },
                ))
            })
            .collect();
        Some(devices)
    }

    pub(crate) async fn read(
        &self,
        scope_key: String,
        keys: Vec<miot::Property>,
    ) -> Result<Vec<miot::ResultRow>, ReadError> {
        let operation = permit(&self.0).map_err(|_| ReadError::Busy)?;
        let inner = self.0.clone();
        complete(operation, async move {
            let snapshot = inventory_routes::snapshot(&inner)
                .await
                .ok_or(StatusCode::UNAUTHORIZED)?;
            if scope(&snapshot).as_deref() != Some(&scope_key) {
                return Err(StatusCode::UNAUTHORIZED);
            }
            let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(25);
            let mut rotated = false;
            let driver = &inner.cloud;
            let mut routes = BTreeMap::<miot::Property, Vec<miot::Property>>::new();
            for key in keys {
                if let Some(provider) = provider_property(&snapshot, &key) {
                    routes.entry(provider).or_default().push(key);
                }
            }
            let provider_keys: Vec<_> = routes.keys().cloned().collect();
            let mut results = Vec::new();
            let mut split_success = 0;
            let mut split_failure = 0;
            for batch in provider_keys.chunks(100) {
                let token = access(&inner).await?;
                let mut result =
                    tokio::time::timeout_at(deadline, driver.read(&inner.client, &token, batch))
                        .await
                        .map_err(|_| StatusCode::GATEWAY_TIMEOUT)?;
                if !rotated && result.as_ref().err() == Some(&inventory::Error::Unauthorized) {
                    rotate(&inner).await?;
                    rotated = true;
                    let token = access(&inner).await?;
                    result = tokio::time::timeout_at(
                        deadline,
                        driver.read(&inner.client, &token, batch),
                    )
                    .await
                    .map_err(|_| StatusCode::GATEWAY_TIMEOUT)?;
                }
                for row in result.map_err(|_| StatusCode::BAD_GATEWAY)? {
                    let Some(logical) = routes.get(&row.key) else {
                        continue;
                    };
                    for key in logical {
                        if key.did != row.key.did {
                            if row.code == 0 && row.value.is_some() {
                                split_success += 1;
                            } else {
                                split_failure += 1;
                                tracing::debug!(
                                    channel = key.siid,
                                    provider_code = row.code,
                                    "Xiaomi split relay read unavailable"
                                );
                            }
                        }
                        results.push(miot::ResultRow {
                            key: key.clone(),
                            code: row.code,
                            value: row.value.clone(),
                        });
                    }
                }
            }
            if split_success != 0 || split_failure != 0 {
                tracing::debug!(
                    split_success,
                    split_failure,
                    "Xiaomi split relay read completed"
                );
            }
            Ok(results)
        })
        .await
        .map_err(|_| ReadError::Offline)
    }

    pub(crate) async fn write_properties(
        &self,
        device_key: String,
        urn: String,
        commands: Vec<(miot::Property, Value)>,
    ) -> Result<usize, ReadError> {
        self.write_commands(device_key, urn, commands, false).await
    }

    pub(crate) async fn write_lift(
        &self,
        device_key: String,
        urn: String,
        property: miot::Property,
        value: Value,
    ) -> Result<usize, ReadError> {
        self.write_commands(device_key, urn, vec![(property, value)], true)
            .await
    }

    async fn write_commands(
        &self,
        device_key: String,
        urn: String,
        commands: Vec<(miot::Property, Value)>,
        lift: bool,
    ) -> Result<usize, ReadError> {
        let Some((property, _)) = commands.first() else {
            return Ok(0);
        };
        let did = property.did.clone();
        if commands.len() > 3 || commands.iter().any(|(property, _)| property.did != did) {
            return Err(ReadError::Offline);
        }
        let operation = permit(&self.0).map_err(|_| ReadError::Busy)?;
        let inner = self.0.clone();
        complete(operation, async move {
            let snapshot = inventory_routes::snapshot(&inner)
                .await
                .ok_or(StatusCode::CONFLICT)?;
            let scope = scope(&snapshot).ok_or(StatusCode::CONFLICT)?;
            if device_key != format!("{scope}/{did}")
                || !selection(&inner, &scope)?.contains(&did)
                || !snapshot.devices.iter().any(|d| {
                    d.id == did
                        && bridge_candidate(&snapshot, d).is_some()
                        && d.spec_type.as_deref() == Some(urn.as_str())
                })
            {
                return Err(StatusCode::CONFLICT);
            }
            let driver = &inner.cloud;
            let token = access(&inner).await?;
            let routed = commands
                .iter()
                .map(|(property, value)| {
                    provider_property(&snapshot, property).map(|key| (key, value))
                })
                .collect::<Option<Vec<_>>>()
                .ok_or(StatusCode::CONFLICT)?;
            for (index, (provider, value)) in routed.into_iter().enumerate() {
                // A timeout can leave the command applied. Stop at the first unacknowledged write.
                if let Err(error) = driver.write(&inner.client, &token, &provider, value).await {
                    tracing::warn!(reason = ?error, "Xiaomi property write was not acknowledged");
                    return Ok(index);
                }
                if lift {
                    record_lift(&inner, commands[index].0.clone(), value.clone()).await;
                }
                tracing::info!("Xiaomi property write acknowledged");
            }
            Ok(commands.len())
        })
        .await
        .map_err(|_| ReadError::Offline)
    }
}
