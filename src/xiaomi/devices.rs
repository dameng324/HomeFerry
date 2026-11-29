use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    sync::Arc,
    time::Duration,
};

use axum::{
    Json, Router,
    extract::{Form, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::time::{Instant, sleep_until, timeout_at};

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

pub(crate) enum PollError {
    Offline,
    RateLimited(Option<Duration>),
}

#[cfg(not(test))]
const POLL_SPACING: Duration = Duration::from_millis(1100);
#[cfg(test)]
const POLL_SPACING: Duration = Duration::from_millis(50);

pub(super) const SELECT: &str = "/api/miot/inventory/select";

pub(super) fn router() -> Router<Arc<Inner>> {
    Router::new()
        .route(SELECT, post(select))
        .route(
            "/api/miot/inventory/selection",
            get(read_selection).post(update_selection),
        )
        .route("/api/miot/inventory/mapping", post(update_mapping))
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
        accessories: usize,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        channels: Vec<ChannelView>,
    },
    Unverified,
    SpecificationUnavailable,
    Unsupported,
    MissingRelayParent,
    ProfileMismatch,
}

#[derive(Serialize)]
struct ChannelView {
    siid: u16,
    kind: miot::RelayType,
    hidden: bool,
}

async fn bridge_previews(
    inner: &Inner,
    snapshot: &inventory::Snapshot,
    settings: &BridgeSettings,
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
                        Some(profile) => verified_preview(device, urn, profile, settings),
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

fn verified_preview(
    device: &inventory::Device,
    urn: &str,
    profile: miot::Profile,
    settings: &BridgeSettings,
) -> BridgePreview {
    let model = projected_device("", device, urn, None, settings);
    let channels = relay_channels(&profile)
        .map(|siid| {
            let mapping = model
                .mapping
                .channels
                .get(&siid)
                .copied()
                .unwrap_or_default();
            ChannelView {
                siid,
                kind: mapping.kind,
                hidden: mapping.hidden,
            }
        })
        .collect();
    let projected = hap::project(&model, &device.id, profile);
    BridgePreview::Verified {
        capabilities: hap::describe_mapping(&projected),
        accessories: projected.len(),
        channels,
    }
}

fn relay_channels(profile: &miot::Profile) -> impl Iterator<Item = u16> + '_ {
    profile
        .capabilities
        .iter()
        .filter(|cap| {
            cap.kind == miot::Kind::Switch && cap.role == miot::Role::Power && cap.writable
        })
        .map(|cap| cap.property.siid)
}

fn projected_device(
    scope: &str,
    device: &inventory::Device,
    urn: &str,
    switch_channel: Option<u16>,
    settings: &BridgeSettings,
) -> miot::Device {
    miot::Device {
        key: format!("{scope}/{}", device.id),
        name: device.name.clone(),
        urn: urn.to_owned(),
        switch_channel,
        mapping: settings
            .mappings
            .get(&device.id)
            .cloned()
            .unwrap_or_default(),
    }
}

async fn bridge_capabilities(
    inner: &Inner,
    snapshot: &inventory::Snapshot,
) -> BTreeMap<String, BTreeSet<&'static str>> {
    let settings = scope(snapshot)
        .and_then(|scope| choices(inner, &scope).ok())
        .map(|(_, settings)| settings)
        .unwrap_or_default();
    bridge_previews(inner, snapshot, &settings)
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
    choices(inner, scope).map(|(selected, _)| selected)
}

#[derive(Default, Deserialize, Serialize)]
struct BridgeSettings {
    mappings: BTreeMap<String, miot::BridgeMapping>,
    reservations: BTreeMap<String, usize>,
}

fn choices(inner: &Inner, scope: &str) -> Result<(BTreeSet<String>, BridgeSettings), StatusCode> {
    let database_error = |_| StatusCode::INTERNAL_SERVER_ERROR;
    let read = inner.store.begin_read().map_err(database_error)?;
    let table = read
        .open_table(TABLE)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let selected = table
        .get(format!("selected/{scope}").as_str())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(|row| serde_json::from_slice(row.value()))
        .transpose()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .unwrap_or_default();
    let settings = table
        .get(format!("bridge-settings/{scope}").as_str())
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(|row| serde_json::from_slice(row.value()))
        .transpose()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .unwrap_or_default();
    Ok((selected, settings))
}

#[derive(Deserialize)]
struct Selection {
    id: String,
    selected: bool,
}

#[derive(Deserialize)]
struct MappingChange {
    id: String,
    siid: u16,
    kind: miot::RelayType,
    hidden: bool,
}

enum Edit {
    Select(bool),
    Mapping {
        siid: u16,
        kind: miot::RelayType,
        hidden: bool,
    },
}

enum EditError {
    Status(StatusCode),
    Capacity { current: usize, projected: usize },
}

impl From<StatusCode> for EditError {
    fn from(status: StatusCode) -> Self {
        Self::Status(status)
    }
}

impl IntoResponse for EditError {
    fn into_response(self) -> Response {
        match self {
            Self::Status(status) => status.into_response(),
            Self::Capacity { current, projected } => (
                StatusCode::CONFLICT,
                Json(json!({
                    "error": "bridge_accessory_limit_exceeded",
                    "current": current,
                    "projected": projected,
                    "maximum": hap::MAX_ACCESSORIES
                })),
            )
                .into_response(),
        }
    }
}

#[derive(Serialize)]
struct SelectionView {
    enabled: bool,
    selected: BTreeSet<String>,
    selectable: Vec<String>,
    capabilities: BTreeMap<String, BTreeSet<&'static str>>,
    previews: BTreeMap<String, BridgePreview>,
    limit: usize,
    accessory_count: usize,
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
        limit: hap::MAX_ACCESSORIES,
        accessory_count: 1,
    };
    if let Some(snapshot) = inventory_routes::snapshot(&inner).await
        && let Some(scope) = scope(&snapshot)
    {
        result.enabled = true;
        let (selected, settings) = choices(&inner, &scope)?;
        result.selected = selected;
        result.previews = bridge_previews(&inner, &snapshot, &settings).await;
        result.accessory_count += result
            .selected
            .iter()
            .map(|id| match result.previews.get(id) {
                Some(BridgePreview::Verified { accessories, .. }) => *accessories,
                _ => reserved(&settings, id),
            })
            .sum::<usize>();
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
) -> Result<StatusCode, EditError> {
    edit_choices(inner, change.id, Edit::Select(change.selected)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn update_mapping(
    State(inner): State<Arc<Inner>>,
    Json(change): Json<MappingChange>,
) -> Result<StatusCode, EditError> {
    edit_choices(
        inner,
        change.id,
        Edit::Mapping {
            siid: change.siid,
            kind: change.kind,
            hidden: change.hidden,
        },
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn select(
    State(inner): State<Arc<Inner>>,
    Form(change): Form<Selection>,
) -> Result<Redirect, EditError> {
    edit_choices(inner, change.id, Edit::Select(change.selected)).await?;
    Ok(Redirect::to(inventory_routes::VIEW))
}

async fn edit_choices(inner: Arc<Inner>, id: String, edit: Edit) -> Result<(), EditError> {
    if id.is_empty() || id.len() > 128 {
        return Err(StatusCode::BAD_REQUEST.into());
    }
    let snapshot = inventory_routes::snapshot(&inner)
        .await
        .ok_or(StatusCode::CONFLICT)?;
    let scope = scope(&snapshot).ok_or(StatusCode::CONFLICT)?;
    let (before, _) = choices(&inner, &scope)?;
    let uris = snapshot
        .devices
        .iter()
        .filter(|device| before.contains(&device.id))
        .filter_map(|device| bridge_candidate(&snapshot, device).map(|(urn, _)| urn))
        .collect();
    let mut profiles = if matches!(edit, Edit::Select(false)) {
        BTreeMap::new()
    } else {
        inner.bridge_specs.resolve_many(&inner.client, uris).await
    };
    let target = if !matches!(edit, Edit::Select(false)) {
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
        let profile = hap::bridge_profile(urn, &spec, channel).ok_or(StatusCode::BAD_REQUEST)?;
        profiles.insert(urn.to_owned(), spec);
        Some(profile)
    } else {
        None
    };
    let operation = permit(&inner)?;
    complete(operation, async move {
        Ok(apply_edit(&inner, snapshot, scope, id, edit, target, profiles).await)
    })
    .await?
}

fn reserved(settings: &BridgeSettings, id: &str) -> usize {
    settings.reservations.get(id).copied().unwrap_or(2)
}

fn reservation_counts(
    selected: &BTreeSet<String>,
    snapshot: &inventory::Snapshot,
    settings: &BridgeSettings,
    profiles: &BTreeMap<String, Arc<miot::Profile>>,
) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for device in snapshot
        .devices
        .iter()
        .filter(|device| selected.contains(&device.id))
    {
        if let Some((urn, channel)) = bridge_candidate(snapshot, device)
            && let Some(spec) = profiles.get(urn)
            && let Some(profile) = hap::bridge_profile(urn, spec, channel)
        {
            let model = projected_device("", device, urn, channel, settings);
            counts.insert(
                device.id.clone(),
                hap::project(&model, &device.id, profile).len(),
            );
        }
    }
    for id in selected {
        counts
            .entry(id.clone())
            .or_insert_with(|| reserved(settings, id));
    }
    counts
}

async fn apply_edit(
    inner: &Inner,
    snapshot: Arc<inventory::Snapshot>,
    scope: String,
    id: String,
    edit: Edit,
    target: Option<miot::Profile>,
    profiles: BTreeMap<String, Arc<miot::Profile>>,
) -> Result<(), EditError> {
    let current = inventory_routes::snapshot(inner)
        .await
        .ok_or(StatusCode::CONFLICT)?;
    if !Arc::ptr_eq(&current, &snapshot) {
        return Err(StatusCode::CONFLICT.into());
    }
    let (mut selected, mut settings) = choices(inner, &scope)?;
    let current = 1 + reservation_counts(&selected, &snapshot, &settings, &profiles)
        .values()
        .sum::<usize>();
    match edit {
        Edit::Select(true) => {
            selected.insert(id);
        }
        Edit::Select(false) => {
            selected.remove(&id);
        }
        Edit::Mapping { siid, kind, hidden } => {
            let profile = target.as_ref().ok_or(StatusCode::BAD_REQUEST)?;
            if !relay_channels(profile).any(|channel| channel == siid) {
                return Err(StatusCode::BAD_REQUEST.into());
            }
            let mapping = settings.mappings.entry(id).or_default();
            let has_base = |mapping: &miot::BridgeMapping| {
                profile.controls.is_some()
                    || profile.capabilities.iter().any(|cap| {
                        cap.kind != miot::Kind::Switch
                            || mapping
                                .channels
                                .get(&cap.property.siid)
                                .is_none_or(|setting| setting.generation == 0)
                    })
            };
            let had_base = has_base(mapping);
            let previous = mapping.channels.entry(siid).or_default();
            if previous.kind == kind && previous.hidden == hidden {
                return Ok(());
            }
            if previous.kind != kind {
                previous.generation = previous
                    .generation
                    .checked_add(1)
                    .ok_or(StatusCode::INSUFFICIENT_STORAGE)?;
            }
            previous.kind = kind;
            previous.hidden = hidden;
            if had_base && !has_base(mapping) {
                mapping.base_generation = mapping
                    .base_generation
                    .checked_add(1)
                    .ok_or(StatusCode::INSUFFICIENT_STORAGE)?;
            }
        }
    }
    let counts = reservation_counts(&selected, &snapshot, &settings, &profiles);
    let projected = 1 + counts.values().sum::<usize>();
    if !matches!(edit, Edit::Select(false))
        && projected > hap::MAX_ACCESSORIES
        && projected >= current
    {
        return Err(EditError::Capacity { current, projected });
    }
    settings.reservations = counts;
    let database = inner.store.clone();
    tokio::task::spawn_blocking(move || {
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            let bytes = serde_json::to_vec(&selected)?;
            let settings = serde_json::to_vec(&settings)?;
            let tx = database.begin_write()?;
            {
                let mut table = tx.open_table(TABLE)?;
                table.insert(format!("selected/{scope}").as_str(), bytes.as_slice())?;
                table.insert(
                    format!("bridge-settings/{scope}").as_str(),
                    settings.as_slice(),
                )?;
            }
            tx.commit()?;
            Ok(())
        })();
        result.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)??;
    Ok(())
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
        let (selected, settings) = choices(&self.0, &scope).ok()?;
        let devices = snapshot
            .devices
            .iter()
            .filter(|device| selected.contains(&device.id))
            .filter_map(|d| {
                let (urn, switch_channel) = bridge_candidate(&snapshot, d)?;
                Some((
                    d.id.clone(),
                    projected_device(&scope, d, urn, switch_channel, &settings),
                ))
            })
            .collect();
        Some(devices)
    }

    pub(crate) async fn read(
        &self,
        scope_key: String,
        keys: Vec<miot::Property>,
    ) -> Result<Vec<(miot::ResultRow, Instant)>, PollError> {
        let deadline = Instant::now() + Duration::from_secs(25);
        let snapshot = inventory_routes::snapshot(&self.0)
            .await
            .filter(|snapshot| scope(snapshot).as_deref() == Some(scope_key.as_str()))
            .ok_or(PollError::Offline)?;
        let mut routes = BTreeMap::<miot::Property, Vec<miot::Property>>::new();
        for key in keys {
            if let Some(provider) = provider_property(&snapshot, &key) {
                routes.entry(provider).or_default().push(key);
            }
        }
        let provider_keys: Vec<_> = routes.keys().cloned().collect();
        let mut rows = Vec::new();
        let mut renewed = false;
        for batch in provider_keys.chunks(100) {
            let mut result = self.poll_batch(&scope_key, batch, deadline, false).await;
            if result.as_ref().err() == Some(&inventory::Error::Unauthorized) && !renewed {
                renewed = true;
                result = self.poll_batch(&scope_key, batch, deadline, true).await;
            }
            let (batch_rows, observed_at) = result.map_err(|error| match error {
                inventory::Error::RateLimited(delay) => PollError::RateLimited(delay),
                _ => PollError::Offline,
            })?;
            for row in batch_rows {
                if let Some(logical) = routes.get(&row.key) {
                    rows.extend(logical.iter().map(|key| {
                        (
                            miot::ResultRow {
                                key: key.clone(),
                                code: row.code,
                                value: row.value.clone(),
                            },
                            observed_at,
                        )
                    }));
                }
            }
        }
        Ok(rows)
    }

    async fn poll_batch(
        &self,
        scope_key: &str,
        batch: &[miot::Property],
        deadline: Instant,
        renew: bool,
    ) -> Result<(Vec<miot::ResultRow>, Instant), inventory::Error> {
        let inner = &self.0;
        timeout_at(deadline, async {
            let mut next = inner.next_bridge_poll.lock().await;
            if let Some(at) = *next {
                sleep_until(at).await;
            }
            let _operation = inner.operation.lock().await;
            let snapshot = inventory_routes::snapshot(inner)
                .await
                .ok_or(inventory::Error::Unauthorized)?;
            if scope(&snapshot).as_deref() != Some(scope_key) {
                return Err(inventory::Error::Unauthorized);
            }
            if renew {
                rotate(inner)
                    .await
                    .map_err(|_| inventory::Error::Unauthorized)?;
            }
            let token = access(inner)
                .await
                .map_err(|_| inventory::Error::Unauthorized)?;
            let start = Instant::now();
            *next = Some(start + POLL_SPACING);
            drop(next);
            let rows = timeout_at(
                start + Duration::from_secs(3),
                inner.cloud.read(&inner.client, &token, batch),
            )
            .await
            .map_err(|_| inventory::Error::Unavailable)??;
            Ok((rows, Instant::now()))
        })
        .await
        .map_err(|_| inventory::Error::Unavailable)?
    }

    pub(crate) async fn write_properties(
        &self,
        device_key: String,
        urn: String,
        commands: Vec<(miot::Property, Value)>,
        expires: Option<Instant>,
        relay_generation: u64,
    ) -> Result<usize, ReadError> {
        self.write_commands(device_key, urn, commands, false, expires, relay_generation)
            .await
    }

    pub(crate) async fn write_lift(
        &self,
        device_key: String,
        urn: String,
        property: miot::Property,
        value: Value,
        expires: Option<Instant>,
    ) -> Result<usize, ReadError> {
        self.write_commands(device_key, urn, vec![(property, value)], true, expires, 0)
            .await
    }

    async fn write_commands(
        &self,
        device_key: String,
        urn: String,
        commands: Vec<(miot::Property, Value)>,
        lift: bool,
        expires: Option<Instant>,
        relay_generation: u64,
    ) -> Result<usize, ReadError> {
        let Some((property, _)) = commands.first() else {
            return Ok(0);
        };
        let did = property.did.clone();
        if commands.len() > 3 || commands.iter().any(|(property, _)| property.did != did) {
            return Err(ReadError::Offline);
        }
        let wait = Instant::now() + Duration::from_millis(1500);
        let operation = timeout_at(
            expires.map_or(wait, |expires| wait.min(expires)),
            self.0.operation.clone().lock_owned(),
        )
        .await
        .map_err(|_| ReadError::Busy)?;
        if expires.is_some_and(|expires| Instant::now() >= expires) {
            return Err(ReadError::Busy);
        }
        let inner = self.0.clone();
        complete(operation, async move {
            let snapshot = inventory_routes::snapshot(&inner)
                .await
                .ok_or(StatusCode::CONFLICT)?;
            let scope = scope(&snapshot).ok_or(StatusCode::CONFLICT)?;
            let (selected, settings) = choices(&inner, &scope)?;
            if device_key != format!("{scope}/{did}")
                || !selected.contains(&did)
                || !snapshot.devices.iter().any(|d| {
                    d.id == did
                        && bridge_candidate(&snapshot, d).is_some()
                        && d.spec_type.as_deref() == Some(urn.as_str())
                })
            {
                return Err(StatusCode::CONFLICT);
            }
            if miot::device_type(&urn) == Some("switch") {
                for (command, _) in &commands {
                    let mapping = settings
                        .mappings
                        .get(&did)
                        .and_then(|device| device.channels.get(&command.siid))
                        .copied()
                        .unwrap_or_default();
                    if mapping.hidden || mapping.generation != relay_generation {
                        return Err(StatusCode::CONFLICT);
                    }
                }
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
                if expires.is_some_and(|expires| Instant::now() >= expires) {
                    return Ok(index);
                }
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
