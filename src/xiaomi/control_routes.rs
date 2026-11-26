use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::Duration,
};

use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, State},
    http::StatusCode,
    routing::post,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::{
    sync::Mutex,
    task::JoinSet,
    time::{Instant, timeout},
};
use url::Url;

use super::{Inner, access, complete, devices::relay_route, permit, rotate};
use crate::{
    inventory::{Error, Snapshot},
    miot::{self, ControlChannel, ControlKind, LevelProperty, Property, Role},
};

const MAX_CARDS: usize = 24;
const MAX_CHANNELS: usize = 24;
const MAX_CATALOG: usize = 128;
type Channels = Arc<[ControlChannel]>;
type CatalogEntry = (Instant, Result<Channels, StatusCode>);

pub(super) struct Catalog {
    endpoint: Url,
    entries: Mutex<BTreeMap<String, CatalogEntry>>,
}

impl Catalog {
    pub(super) fn new(endpoint: Url) -> Self {
        Self {
            endpoint,
            entries: Mutex::default(),
        }
    }

    async fn resolve(&self, client: &reqwest::Client, urn: &str) -> Result<Channels, StatusCode> {
        if let Some((expires, result)) = self.entries.lock().await.get(urn)
            && *expires > Instant::now()
        {
            return result.clone();
        }
        let resolved = timeout(
            Duration::from_secs(3),
            miot::control_channels(client, &self.endpoint, urn),
        )
        .await
        .map_err(|_| StatusCode::GATEWAY_TIMEOUT)
        .and_then(|result| result.map_err(|_| StatusCode::BAD_GATEWAY))
        .and_then(|channels| {
            if channels.len() > MAX_CHANNELS {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
            Ok(Channels::from(channels))
        });
        let age = if resolved.is_ok() { 86400 } else { 30 };
        let mut entries = self.entries.lock().await;
        if entries.len() >= MAX_CATALOG
            && !entries.contains_key(urn)
            && let Some(key) = entries
                .iter()
                .min_by_key(|(_, (expiry, _))| *expiry)
                .map(|(key, _)| key.clone())
        {
            entries.remove(&key);
        }
        entries.insert(
            urn.into(),
            (Instant::now() + Duration::from_secs(age), resolved.clone()),
        );
        resolved
    }
}

#[derive(Clone, Copy)]
struct Scope(Option<ControlKind>);

pub(super) fn router() -> Router<Arc<Inner>> {
    let switches = Router::new()
        .route("/api/miot/switches/power", post(power))
        .route("/api/miot/switches/state", post(state))
        .route("/api/miot/switches/write", post(write))
        .layer(Extension(Scope(Some(ControlKind::Switch))));
    let lights = Router::new()
        .route("/api/miot/lights/state", post(state))
        .route("/api/miot/lights/write", post(write))
        .layer(Extension(Scope(Some(ControlKind::Light))));
    let cards = Router::new()
        .route("/api/miot/controls/power", post(power))
        .layer(Extension(Scope(None)));
    switches
        .merge(lights)
        .merge(cards)
        .layer(DefaultBodyLimit::max(8 * 1024))
}

#[derive(Deserialize)]
struct Cards {
    ids: Vec<String>,
}

#[derive(Deserialize)]
struct DeviceRequest {
    id: String,
}

#[derive(Deserialize)]
#[serde(tag = "field", rename_all = "snake_case")]
enum ControlValue {
    Power { value: bool },
    Mode { value: u8 },
    Brightness { value: u32 },
    ColorTemperature { value: u32 },
}

#[derive(Deserialize)]
struct WriteRequest {
    id: String,
    siid: u16,
    #[serde(flatten)]
    command: ControlValue,
}

#[derive(Serialize)]
struct PowerView {
    id: String,
    primary: Option<u16>,
    channels: usize,
    on: Option<bool>,
}

#[derive(Serialize)]
struct ChannelView<'a> {
    siid: u16,
    label: Option<&'a str>,
    on: Option<bool>,
    mode: Option<ModeView<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    brightness: Option<LevelView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color_temperature: Option<LevelView>,
}

#[derive(Serialize)]
struct LevelView {
    min: u32,
    max: u32,
    step: u32,
    writable: bool,
    value: Option<u32>,
}

#[derive(Serialize)]
struct ModeView<'a> {
    #[serde(flatten)]
    spec: &'a miot::ControlMode,
    value: Option<u8>,
}

struct Target<'a> {
    id: &'a str,
    provider: &'a str,
    split: Option<u16>,
    urn: &'a str,
}

impl<'a> Target<'a> {
    fn find(snapshot: &'a Snapshot, id: &str, scope: Scope) -> Result<Self, StatusCode> {
        let device = snapshot
            .devices
            .iter()
            .find(|device| device.id == id)
            .ok_or(StatusCode::NOT_FOUND)?;
        let urn = device
            .spec_type
            .as_deref()
            .filter(|urn| {
                ControlKind::from_urn(urn)
                    .is_some_and(|kind| scope.0.is_none_or(|allowed| kind == allowed))
            })
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        let (provider, split) =
            relay_route(snapshot, device).ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
        Ok(Self {
            id: &device.id,
            provider,
            split,
            urn,
        })
    }

    fn channels<'b>(
        &self,
        profile: &'b [ControlChannel],
    ) -> impl Iterator<Item = &'b ControlChannel> {
        let split = self.split;
        profile.iter().filter(move |channel| {
            split.is_none_or(|siid| siid == channel.siid && channel.power == 1)
        })
    }

    fn property(&self, siid: u16, piid: u16) -> Property {
        Property {
            did: self.provider.into(),
            siid,
            piid,
        }
    }
}

async fn snapshot(inner: &Inner) -> Result<Arc<Snapshot>, StatusCode> {
    let account = inner.account.lock().await;
    if account.credentials.is_none() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    account.inventory.snapshot().ok_or(StatusCode::NOT_FOUND)
}

async fn check_snapshot(inner: &Inner, expected: &Arc<Snapshot>) -> Result<(), StatusCode> {
    if !Arc::ptr_eq(expected, &snapshot(inner).await?) {
        return Err(StatusCode::CONFLICT);
    }
    Ok(())
}

async fn power(
    State(inner): State<Arc<Inner>>,
    Extension(scope): Extension<Scope>,
    Json(request): Json<Cards>,
) -> Result<Json<Vec<PowerView>>, StatusCode> {
    if request.ids.len() > MAX_CARDS {
        return Err(StatusCode::BAD_REQUEST);
    }
    let snapshot = snapshot(&inner).await?;
    let mut targets = Vec::new();
    let mut seen = BTreeSet::new();
    for id in &request.ids {
        if seen.insert(id)
            && let Ok(target) = Target::find(&snapshot, id, scope)
        {
            targets.push(target);
        }
    }
    let mut tasks = JoinSet::new();
    for urn in targets.iter().map(|t| t.urn).collect::<BTreeSet<_>>() {
        let inner = inner.clone();
        let urn = urn.to_owned();
        tasks.spawn(async move {
            let result = inner.controls.resolve(&inner.client, &urn).await;
            (urn, result)
        });
    }
    let mut profiles = BTreeMap::new();
    while let Some(result) = tasks.join_next().await {
        let (urn, profile) = result.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        profiles.insert(urn, profile);
    }
    let mut keys = BTreeSet::new();
    let cards = targets
        .iter()
        .filter_map(|target| {
            let profile = profiles.get(target.urn)?.as_ref().ok()?;
            let mut channels = target.channels(profile);
            let first = channels.next();
            let count = first.map_or(0, |_| channels.count() + 1);
            let key = first.map(|channel| target.property(channel.siid, channel.power));
            keys.extend(key.iter().cloned());
            Some((target.id, count, key))
        })
        .collect::<Vec<_>>();
    let values = read(inner, snapshot.clone(), keys).await?;
    Ok(Json(
        cards
            .into_iter()
            .map(|(id, channels, key)| PowerView {
                id: id.into(),
                channels,
                primary: key.as_ref().map(|key| key.siid),
                on: key.as_ref().and_then(|key| power_value(values.get(key))),
            })
            .collect(),
    ))
}

async fn state(
    State(inner): State<Arc<Inner>>,
    Extension(scope): Extension<Scope>,
    Json(request): Json<DeviceRequest>,
) -> Result<Json<Value>, StatusCode> {
    let snapshot = snapshot(&inner).await?;
    let target = Target::find(&snapshot, &request.id, scope)?;
    let profile = inner.controls.resolve(&inner.client, target.urn).await?;
    let channels = target.channels(&profile).collect::<Vec<_>>();
    let fields = channels
        .iter()
        .flat_map(|channel| {
            [
                Some(channel.power),
                channel.label,
                channel.mode.as_ref().map(|mode| mode.piid),
                channel.brightness.map(|property| property.piid),
                channel.color_temperature.map(|property| property.piid),
            ]
            .into_iter()
            .flatten()
            .map(|piid| target.property(channel.siid, piid))
        })
        .collect();
    let values = read(inner, snapshot.clone(), fields).await?;
    let response = channels
        .into_iter()
        .map(|channel| {
            let value = |piid| values.get(&target.property(channel.siid, piid));
            let level = |property: LevelProperty| {
                let (min, max, step) = property.level.native_range();
                let current = value(property.piid)
                    .and_then(Value::as_u64)
                    .and_then(|value| u32::try_from(value).ok())
                    .filter(|value| (min..=max).contains(value));
                LevelView {
                    min,
                    max,
                    step,
                    writable: property.writable,
                    value: current,
                }
            };
            ChannelView {
                siid: channel.siid,
                brightness: channel.brightness.map(level),
                color_temperature: channel.color_temperature.map(level),
                on: power_value(value(channel.power)),
                label: channel
                    .label
                    .and_then(value)
                    .and_then(Value::as_str)
                    .filter(|name| name.len() <= 160 && !name.chars().any(char::is_control)),
                mode: channel.mode.as_ref().map(|mode| ModeView {
                    spec: mode,
                    value: value(mode.piid)
                        .and_then(Value::as_u64)
                        .and_then(|value| u8::try_from(value).ok())
                        .filter(|value| mode.choices.iter().any(|choice| choice.value == *value)),
                }),
            }
        })
        .collect::<Vec<_>>();
    Ok(Json(json!({"channels": response})))
}

async fn write(
    State(inner): State<Arc<Inner>>,
    Extension(scope): Extension<Scope>,
    Json(request): Json<WriteRequest>,
) -> Result<StatusCode, StatusCode> {
    let snapshot = snapshot(&inner).await?;
    let target = Target::find(&snapshot, &request.id, scope)?;
    let profile = inner.controls.resolve(&inner.client, target.urn).await?;
    let channel = target
        .channels(&profile)
        .find(|channel| channel.siid == request.siid)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let level_write = |property: Option<LevelProperty>, value| {
        property
            .filter(|property| property.writable && property.level.accepts_native(value))
            .map(|property| (property.piid, json!(value)))
            .ok_or(StatusCode::UNPROCESSABLE_ENTITY)
    };
    let (piid, value) = match request.command {
        ControlValue::Power { value } => (channel.power, json!(value)),
        ControlValue::Brightness { value } => level_write(channel.brightness, value)?,
        ControlValue::ColorTemperature { value } => level_write(channel.color_temperature, value)?,
        ControlValue::Mode { value } => {
            let mode = channel
                .mode
                .as_ref()
                .filter(|mode| {
                    mode.writable && mode.choices.iter().any(|choice| choice.value == value)
                })
                .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
            (mode.piid, json!(value))
        }
    };
    let key = target.property(channel.siid, piid);
    let operation = permit(&inner)?;
    complete(operation, async move {
        check_snapshot(&inner, &snapshot).await?;
        let session = access(&inner).await?;
        inner
            .cloud
            .write(&inner.client, &session, &key, &value)
            .await
            .map_err(cloud_status)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

async fn read(
    inner: Arc<Inner>,
    snapshot: Arc<Snapshot>,
    keys: BTreeSet<Property>,
) -> Result<BTreeMap<Property, Value>, StatusCode> {
    if keys.is_empty() {
        return Ok(BTreeMap::new());
    }
    let operation = permit(&inner)?;
    complete(operation, async move {
        check_snapshot(&inner, &snapshot).await?;
        let batch = keys.iter().cloned().collect::<Vec<_>>();
        let session = access(&inner).await?;
        let mut rows = inner.cloud.read(&inner.client, &session, &batch).await;
        if rows.as_ref().err() == Some(&Error::Unauthorized) {
            rotate(&inner).await?;
            check_snapshot(&inner, &snapshot).await?;
            let session = access(&inner).await?;
            rows = inner.cloud.read(&inner.client, &session, &batch).await;
        }
        let mut seen = BTreeSet::new();
        let mut values = BTreeMap::new();
        for row in rows.map_err(cloud_status)? {
            if !keys.contains(&row.key) {
                continue;
            }
            if !seen.insert(row.key.clone()) {
                values.remove(&row.key);
                continue;
            }
            if row.code == 0
                && let Some(value) = row.value
            {
                values.insert(row.key, value);
            }
        }
        Ok(values)
    })
    .await
}

fn cloud_status(error: Error) -> StatusCode {
    match error {
        Error::Unauthorized => StatusCode::UNAUTHORIZED,
        Error::Forbidden => StatusCode::FORBIDDEN,
        Error::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        _ => StatusCode::BAD_GATEWAY,
    }
}

fn power_value(value: Option<&Value>) -> Option<bool> {
    miot::normalize(Role::Power, value?.clone())?.as_bool()
}
