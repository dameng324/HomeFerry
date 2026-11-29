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
    miot::{
        self, ControlChannel, ControlKind, ControlMode, LevelProperty, Profile, Property, Role,
        RoomKind, SwingProperty,
    },
};

mod appliances;
mod room_state;

use appliances::ApplianceView;

use room_state::RoomState;

const MAX_CARDS: usize = 24;
const MAX_CHANNELS: usize = 24;
const MAX_CATALOG: usize = 128;
type Channels = Arc<[ControlChannel]>;

#[derive(Clone)]
enum DashboardProfile {
    Channels(Channels),
    Room(Arc<Profile>),
    Appliance(Arc<miot::appliance::Appliance>, Option<Arc<Profile>>),
}

type CatalogEntry = (Instant, Result<DashboardProfile, StatusCode>);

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

    async fn channels(&self, client: &reqwest::Client, urn: &str) -> Result<Channels, StatusCode> {
        match self.resolve(client, urn).await? {
            DashboardProfile::Channels(channels) => Ok(channels),
            DashboardProfile::Room(_) | DashboardProfile::Appliance(..) => {
                Err(StatusCode::UNPROCESSABLE_ENTITY)
            }
        }
    }

    async fn resolve(
        &self,
        client: &reqwest::Client,
        urn: &str,
    ) -> Result<DashboardProfile, StatusCode> {
        if let Some((expires, result)) = self.entries.lock().await.get(urn)
            && *expires > Instant::now()
        {
            return result.clone();
        }
        let resolved = timeout(Duration::from_secs(3), async {
            if miot::appliance::supports(urn) {
                let (appliance, room) = miot::appliance_spec(client, &self.endpoint, urn)
                    .await
                    .map_err(|_| StatusCode::BAD_GATEWAY)?;
                return Ok(DashboardProfile::Appliance(
                    Arc::new(appliance),
                    room.map(Arc::new),
                ));
            }
            if RoomKind::from_urn(urn).is_some() {
                let profile = miot::spec(client, &self.endpoint, urn)
                    .await
                    .map_err(|_| StatusCode::BAD_GATEWAY)?;
                return Ok(DashboardProfile::Room(Arc::new(profile)));
            }
            let channels = miot::control_channels(client, &self.endpoint, urn)
                .await
                .map_err(|_| StatusCode::BAD_GATEWAY)?;
            if channels.len() > MAX_CHANNELS {
                return Err(StatusCode::UNPROCESSABLE_ENTITY);
            }
            Ok(DashboardProfile::Channels(Channels::from(channels)))
        })
        .await
        .map_err(|_| StatusCode::GATEWAY_TIMEOUT)
        .flatten();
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
    let climate = Router::new()
        .route("/api/miot/air-conditioners/state", post(state))
        .route("/api/miot/air-conditioners/write", post(write))
        .layer(Extension(Scope(Some(ControlKind::AirConditioner))));
    let airers = Router::new()
        .route("/api/miot/airers/state", post(state))
        .route("/api/miot/airers/write", post(write))
        .layer(Extension(Scope(Some(ControlKind::Airer))));
    let bath_heaters = Router::new()
        .route("/api/miot/bath-heaters/state", post(state))
        .route("/api/miot/bath-heaters/write", post(write))
        .layer(Extension(Scope(Some(ControlKind::BathHeater))));
    let cards = Router::new()
        .route("/api/miot/controls/power", post(power))
        .layer(Extension(Scope(None)));
    switches
        .merge(lights)
        .merge(climate)
        .merge(airers)
        .merge(bath_heaters)
        .merge(cards)
        .route("/api/miot/appliances/write", post(appliances::write))
        .layer(DefaultBodyLimit::max(8 * 1024))
}

#[derive(Deserialize)]
struct Cards {
    ids: Vec<String>,
    #[serde(default)]
    include_room_state: bool,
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
    TargetTemperature { value: f64 },
    Fan { value: u8 },
    VerticalSwing { value: bool },
    HorizontalSwing { value: bool },
    Lift { value: LiftCommand },
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum LiftCommand {
    Up,
    Down,
    Pause,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    brightness: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color_temperature: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    room_state: Option<RoomState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    appliance: Option<ApplianceView>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    climate: Option<ClimateView<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lift: Option<bool>,
}

#[derive(Serialize)]
struct ClimateView<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    humidity: Option<Option<f64>>,
    target: Option<TemperatureView>,
    fan: Option<ModeView<'a>>,
    vertical_swing: Option<SwingView>,
    horizontal_swing: Option<SwingView>,
}

#[derive(Serialize)]
struct TemperatureView {
    min: f64,
    max: f64,
    step: f64,
    writable: bool,
    value: Option<Value>,
}

#[derive(Serialize)]
struct SwingView {
    writable: bool,
    value: Option<bool>,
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
    fn find(
        snapshot: &'a Snapshot,
        id: &str,
        scope: Scope,
        include_room: bool,
    ) -> Result<Self, StatusCode> {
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
                    || (include_room
                        && scope.0.is_none()
                        && (RoomKind::from_urn(urn).is_some() || miot::appliance::supports(urn)))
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
            && let Ok(target) = Target::find(&snapshot, id, scope, request.include_room_state)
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
    let mut rooms = Vec::new();
    let cards = targets
        .iter()
        .filter_map(|target| {
            let profile = profiles.get(target.urn)?.as_ref().ok()?;
            let profile = match profile {
                DashboardProfile::Channels(channels) => channels,
                DashboardProfile::Room(profile) => {
                    let room = room_profile(target, profile, &mut keys);
                    rooms.push((target, room, None));
                    return None;
                }
                DashboardProfile::Appliance(appliance, profile) => {
                    let room = profile
                        .as_ref()
                        .and_then(|profile| room_profile(target, profile, &mut keys));
                    keys.extend(
                        appliance
                            .fields
                            .values()
                            .map(|field| target.property(field.key.siid, field.key.piid)),
                    );
                    rooms.push((target, room, Some(appliance)));
                    return None;
                }
            };
            let mut channels = target.channels(profile);
            let first = channels.next();
            let count = first.map_or(0, |_| channels.count() + 1);
            if let Some(channel) = first {
                keys.insert(target.property(channel.siid, channel.power));
                for property in [channel.brightness, channel.color_temperature]
                    .into_iter()
                    .flatten()
                {
                    keys.insert(target.property(channel.siid, property.piid));
                }
            }
            Some((target, count, first))
        })
        .collect::<Vec<_>>();
    let values = read(inner, snapshot.clone(), keys).await?;
    Ok(Json(
        cards
            .into_iter()
            .map(|(target, channels, first)| {
                let level = |property: LevelProperty| {
                    let channel = first?;
                    level_value(
                        property,
                        values.get(&target.property(channel.siid, property.piid)),
                    )
                };
                PowerView {
                    id: target.id.into(),
                    channels,
                    primary: first.map(|channel| channel.siid),
                    on: first.and_then(|channel| {
                        power_value(values.get(&target.property(channel.siid, channel.power)))
                    }),
                    brightness: first.and_then(|channel| channel.brightness).and_then(level),
                    color_temperature: first
                        .and_then(|channel| channel.color_temperature)
                        .and_then(level),
                    room_state: None,
                    appliance: None,
                }
            })
            .chain(
                rooms
                    .into_iter()
                    .map(|(target, room, appliance)| PowerView {
                        id: target.id.into(),
                        channels: 0,
                        primary: None,
                        on: None,
                        brightness: None,
                        color_temperature: None,
                        room_state: room.map(|(kind, profile)| {
                            RoomState::read(kind, &profile, |key| values.get(key))
                        }),
                        appliance: appliance.map(|profile| {
                            ApplianceView::read(profile, |key| {
                                values.get(&target.property(key.siid, key.piid))
                            })
                        }),
                    }),
            )
            .collect(),
    ))
}

fn room_profile(
    target: &Target<'_>,
    profile: &Profile,
    keys: &mut BTreeSet<Property>,
) -> Option<(RoomKind, Profile)> {
    let kind = RoomKind::from_urn(target.urn)?;
    let mut profile = profile.clone();
    profile.attach(target.provider);
    keys.extend(room_state::keys(&profile).cloned());
    Some((kind, profile))
}

async fn state(
    State(inner): State<Arc<Inner>>,
    Extension(scope): Extension<Scope>,
    Json(request): Json<DeviceRequest>,
) -> Result<Json<Value>, StatusCode> {
    let snapshot = snapshot(&inner).await?;
    let target = Target::find(&snapshot, &request.id, scope, false)?;
    let profile = inner.controls.channels(&inner.client, target.urn).await?;
    let channels = target.channels(&profile).collect::<Vec<_>>();
    let fields = channels
        .iter()
        .flat_map(|channel| {
            let basic = [
                Some(channel.power),
                channel.label,
                channel.mode.as_ref().map(|mode| mode.piid),
                channel.brightness.map(|property| property.piid),
                channel.color_temperature.map(|property| property.piid),
            ]
            .into_iter()
            .flatten()
            .map(|piid| (channel.siid, piid));
            let climate = channel.climate.iter().flat_map(|climate| {
                [
                    climate.target.map(|(piid, _, _)| (channel.siid, piid)),
                    climate.temperature,
                    climate.humidity,
                    climate.fan.as_ref().map(|(siid, spec)| (*siid, spec.piid)),
                    climate.vertical_swing.map(|property| property.address),
                    climate.horizontal_swing.map(|property| property.address),
                ]
                .into_iter()
                .flatten()
            });
            basic
                .chain(climate)
                .map(|(siid, piid)| target.property(siid, piid))
        })
        .collect();
    let values = read(inner, snapshot.clone(), fields).await?;
    let response = channels
        .into_iter()
        .map(|channel| {
            let at = |(siid, piid)| values.get(&target.property(siid, piid));
            let value = |piid| at((channel.siid, piid));
            let level = |property: LevelProperty| {
                let (min, max, step) = property.level.native_range();
                LevelView {
                    min,
                    max,
                    step,
                    writable: property.writable,
                    value: level_value(property, value(property.piid)),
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
                mode: channel
                    .mode
                    .as_ref()
                    .map(|spec| mode_view(spec, value(spec.piid))),
                lift: channel.lift.as_ref().map(|_| true),
                climate: channel.climate.as_ref().map(|climate| {
                    let number = |address, min, max| {
                        at(address)
                            .and_then(Value::as_f64)
                            .filter(|value| (min..=max).contains(value))
                    };
                    let swing = |property: SwingProperty| SwingView {
                        writable: property.writable,
                        value: power_value(at(property.address)),
                    };
                    ClimateView {
                        temperature: climate.temperature.map(|address| {
                            at(address)
                                .and_then(Value::as_f64)
                                .filter(|value| *value >= -273.15 && value.is_finite())
                        }),
                        humidity: climate.humidity.map(|address| number(address, 0.0, 100.0)),
                        target: climate
                            .target
                            .map(|(piid, range, writable)| TemperatureView {
                                min: range.min,
                                max: range.max,
                                step: range.step,
                                writable,
                                value: value(piid).and_then(|value| range.observe(value)),
                            }),
                        fan: climate
                            .fan
                            .as_ref()
                            .map(|(siid, spec)| mode_view(spec, at((*siid, spec.piid)))),
                        vertical_swing: climate.vertical_swing.map(swing),
                        horizontal_swing: climate.horizontal_swing.map(swing),
                    }
                }),
            }
        })
        .collect::<Vec<_>>();
    Ok(Json(json!({"channels": response})))
}

fn mode_view<'a>(spec: &'a ControlMode, value: Option<&Value>) -> ModeView<'a> {
    ModeView {
        spec,
        value: value
            .and_then(Value::as_u64)
            .and_then(|value| u8::try_from(value).ok())
            .filter(|value| spec.choices.iter().any(|choice| choice.value == *value)),
    }
}

async fn write(
    State(inner): State<Arc<Inner>>,
    Extension(scope): Extension<Scope>,
    Json(request): Json<WriteRequest>,
) -> Result<StatusCode, StatusCode> {
    let snapshot = snapshot(&inner).await?;
    let target = Target::find(&snapshot, &request.id, scope, false)?;
    let profile = inner.controls.channels(&inner.client, target.urn).await?;
    let channel = target
        .channels(&profile)
        .find(|channel| channel.siid == request.siid)
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;
    let unsupported = StatusCode::UNPROCESSABLE_ENTITY;
    let basic = |piid, value| ((channel.siid, piid), value);
    let level_write = |property: Option<LevelProperty>, value| {
        property
            .filter(|property| property.writable && property.level.accepts_native(value))
            .map(|property| basic(property.piid, json!(value)))
            .ok_or(unsupported)
    };
    let mode_write = |siid, spec: &ControlMode, value| {
        (spec.writable && spec.choices.iter().any(|choice| choice.value == value))
            .then(|| ((siid, spec.piid), json!(value)))
            .ok_or(unsupported)
    };
    let climate = channel.climate.as_ref();
    let swing_write = |property: Option<SwingProperty>, value| {
        property
            .filter(|property| property.writable)
            .map(|property| (property.address, json!(value)))
            .ok_or(unsupported)
    };
    let enable = climate.is_some() && matches!(request.command, ControlValue::Mode { .. });
    let lift = matches!(request.command, ControlValue::Lift { .. });
    let ((siid, piid), value) = match request.command {
        ControlValue::Power { value } => basic(channel.power, json!(value)),
        ControlValue::Brightness { value } => level_write(channel.brightness, value)?,
        ControlValue::ColorTemperature { value } => level_write(channel.color_temperature, value)?,
        ControlValue::Mode { value } => mode_write(
            channel.siid,
            channel.mode.as_ref().ok_or(unsupported)?,
            value,
        )?,
        ControlValue::TargetTemperature { value } => {
            let (piid, range, _) = climate
                .and_then(|climate| climate.target)
                .filter(|(_, _, writable)| *writable)
                .ok_or(unsupported)?;
            let encoded = range
                .encode(&json!(value))
                .filter(|encoded| {
                    encoded
                        .as_f64()
                        .is_some_and(|encoded| (encoded - value).abs() < 1e-6)
                })
                .ok_or(unsupported)?;
            basic(piid, encoded)
        }
        ControlValue::Fan { value } => {
            let (siid, spec) = climate
                .and_then(|climate| climate.fan.as_ref())
                .ok_or(unsupported)?;
            mode_write(*siid, spec, value)?
        }
        ControlValue::VerticalSwing { value } => {
            swing_write(climate.and_then(|climate| climate.vertical_swing), value)?
        }
        ControlValue::HorizontalSwing { value } => {
            swing_write(climate.and_then(|climate| climate.horizontal_swing), value)?
        }
        ControlValue::Lift { value } => {
            let (motor, [up, down, pause]) = channel.lift.as_ref().ok_or(unsupported)?;
            let code = match value {
                LiftCommand::Up => up,
                LiftCommand::Down => down,
                LiftCommand::Pause => pause,
            };
            ((motor.siid, motor.piid), json!(code))
        }
    };
    let key = target.property(siid, piid);
    let power = enable.then(|| target.property(channel.siid, channel.power));
    let operation = permit(&inner)?;
    complete(operation, async move {
        check_snapshot(&inner, &snapshot).await?;
        let session = access(&inner).await?;
        if let Some(power) = power {
            let rows = inner
                .cloud
                .read(&inner.client, &session, std::slice::from_ref(&power))
                .await
                .map_err(cloud_status)?;
            let mut rows = rows.iter().filter(|row| row.key == power);
            let on = rows
                .next()
                .filter(|row| row.code == 0 && rows.next().is_none())
                .and_then(|row| power_value(row.value.as_ref()));
            if on != Some(true) {
                inner
                    .cloud
                    .write(&inner.client, &session, &power, &json!(true))
                    .await
                    .map_err(cloud_status)?;
            }
        }
        inner
            .cloud
            .write(&inner.client, &session, &key, &value)
            .await
            .map_err(cloud_status)?;
        if lift {
            super::devices::record_lift(&inner, key, value).await;
        }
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
        let properties = keys.into_iter().collect::<Vec<_>>();
        let mut session = access(&inner).await?;
        let mut renewed = false;
        let mut values = BTreeMap::new();
        for batch in properties.chunks(100) {
            let mut rows = inner.cloud.read(&inner.client, &session, batch).await;
            if !renewed && rows.as_ref().err() == Some(&Error::Unauthorized) {
                rotate(&inner).await?;
                check_snapshot(&inner, &snapshot).await?;
                session = access(&inner).await?;
                renewed = true;
                rows = inner.cloud.read(&inner.client, &session, batch).await;
            }
            let mut seen = BTreeSet::new();
            for row in rows.map_err(cloud_status)? {
                if batch.binary_search(&row.key).is_err() {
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
        }
        Ok(values)
    })
    .await
}

fn cloud_status(error: Error) -> StatusCode {
    match error {
        Error::Unauthorized => StatusCode::UNAUTHORIZED,
        Error::Forbidden => StatusCode::FORBIDDEN,
        Error::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
        _ => StatusCode::BAD_GATEWAY,
    }
}

fn level_value(property: LevelProperty, value: Option<&Value>) -> Option<u32> {
    property.level.observe_native(value?)
}

fn power_value(value: Option<&Value>) -> Option<bool> {
    miot::normalize(Role::Power, value?.clone())?.as_bool()
}
