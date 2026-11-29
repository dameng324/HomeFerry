use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, RwLock},
    time::Duration,
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::time::{Instant, MissedTickBehavior};

use super::{
    model::{Change, Graph, information},
    store::{Store, allocation_key},
};
use crate::{
    miot::{self, Capability, Kind, Mapped, Profile, Role},
    xiaomi::{Devices, PollError, ReadError},
};

mod color;
mod controls;

use controls::{
    CURRENT_TEMPERATURE_MAX, CURRENT_TEMPERATURE_MIN, Encoding, HapLightLevel, SERVICE_IID,
};
pub(super) use controls::{HVAC_MODE_IID, HVAC_TEMP_IID, HVAC_UNITS_IID};

const STALE: Duration = Duration::from_secs(30);
const INVENTORY_PERIOD: Duration = Duration::from_secs(180);
#[cfg(not(test))]
const POLL: Duration = Duration::from_secs(5);
#[cfg(test)]
const POLL: Duration = Duration::from_millis(250);

pub(super) struct Live {
    state: RwLock<State>,
    devices: Devices,
    restored_fingerprint: Option<[u8; 32]>,
    color_commands: tokio::sync::Mutex<()>,
}

#[derive(Default)]
struct State {
    layout: BTreeMap<u64, Mapped>,
    observations: BTreeMap<miot::Property, Observation>,
    display_units: BTreeMap<u64, u8>,
    color_hues: BTreeMap<miot::Property, f64>,
}

struct Observation {
    value: Value,
    updated: Instant,
}

pub(super) struct WriteTarget {
    key: String,
    urn: String,
    property: miot::Property,
    encoding: Encoding,
    light: bool,
    fan_power: Option<miot::Property>,
    grouped: bool,
    relay_generation: u64,
}

pub(super) struct CommandResponse {
    pub(super) iid: u64,
    pub(super) value: Option<Value>,
}

impl WriteTarget {
    pub(super) fn same_service(&self, other: &Self) -> bool {
        self.grouped
            && other.grouped
            && self.key == other.key
            && self.urn == other.urn
            && self.property.siid == other.property.siid
            && self.light == other.light
    }

    pub(super) fn hold_position(&self) -> bool {
        matches!(self.encoding, Encoding::AirerHold(_))
    }

    pub(super) fn is_grouped(&self) -> bool {
        self.grouped
    }
    pub(super) fn is_fixed(&self) -> bool {
        matches!(self.encoding, Encoding::Fixed(_))
    }
    pub(super) fn encode(&self, value: &Value) -> Option<(Value, Value)> {
        let payload = self.encoding.encode(value)?;
        let response = self
            .encoding
            .observed(&payload)
            .unwrap_or_else(|| value.clone());
        Some((payload, response))
    }
}

impl Live {
    pub(super) async fn new(devices: Devices, store: &Store) -> Self {
        let (mut layout, restored_fingerprint) = store.saved_catalog(devices.link().await);
        layout.retain(|_, device| {
            limit_capabilities(&mut device.capabilities, &mut device.controls);
            bridge_candidate(&device.urn)
                && (supports_primary(&device.urn, &device.capabilities, device.controls.as_ref())
                    || device.relay_identity.is_some_and(|(channel, generation)| {
                        channel != 0
                            && generation != 0
                            && device.capabilities.len() == 1
                            && device.capabilities[0].role == Role::Power
                            && matches!(
                                device.capabilities[0].kind,
                                Kind::Switch | Kind::Light | Kind::Outlet | Kind::RelayFan
                            )
                    })
                    || (miot::device_type(&device.urn) == Some("switch")
                        && !device.capabilities.is_empty()
                        && device
                            .capabilities
                            .iter()
                            .all(|cap| matches!(cap.kind, Kind::Temperature | Kind::Humidity))))
        });
        Self {
            devices,
            restored_fingerprint,
            color_commands: tokio::sync::Mutex::new(()),
            state: RwLock::new(State {
                layout,
                ..State::default()
            }),
        }
    }

    pub(super) fn count(&self) -> usize {
        self.state.read().expect("HAP graph lock").layout.len()
    }

    pub(super) fn published_devices(&self) -> Vec<String> {
        let mut published = BTreeSet::new();
        self.state
            .read()
            .expect("HAP graph lock")
            .layout
            .values()
            .filter_map(|device| {
                let (_, id) = device.key.split_once('/')?;
                published.insert(id.to_owned()).then(|| id.to_owned())
            })
            .collect()
    }

    pub(super) fn catalog(&self, bridge_id: &str) -> Vec<Value> {
        let state = self.state.read().expect("HAP graph lock");
        state.layout.iter().map(|(&aid, mapped)| {
            let mut services = vec![information(&mapped.name, &format!("{bridge_id}-{aid}"))];
            if let Some(group) = &mapped.controls {
                let chars: Vec<_> = controls::characteristics(group, state.units(aid), |key| state.group_value(group, key)).iter().map(|c| c.json()).collect();
                services.push(json!({"iid":SERVICE_IID,"type":controls::service_type(group),"primary":true,"characteristics":chars}));
            }
            for (index, cap) in mapped.capabilities.iter().filter(|cap| cap.level.is_none() && cap.role != Role::Rgb).enumerate() {
                let base = iid(cap);
                let (service, ty, format, meta) = match cap.kind {
                    Kind::Switch => ("49", "25", "bool", json!({})),
                    Kind::Outlet => ("47", "25", "bool", json!({})),
                    Kind::Light => ("43", "25", "bool", json!({})),
                    Kind::Temperature => ("8A", "11", "float", json!({"unit":"celsius","minValue":CURRENT_TEMPERATURE_MIN,"maxValue":CURRENT_TEMPERATURE_MAX,"minStep":0.1})),
                    Kind::Humidity => ("82", "10", "float", json!({"unit":"percentage","minValue":0,"maxValue":100,"minStep":0.1})),
                    Kind::Contact => ("80", "6A", "uint8", json!({"minValue":0,"maxValue":1,"minStep":1})),
                    Kind::Occupancy => ("86", "71", "uint8", json!({"minValue":0,"maxValue":1,"minStep":1})),
                    Kind::Illuminance => ("84", "6B", "float", json!({"unit":"lux","minValue":0.0001,"maxValue":100000,"minStep":0.0001})),
                    Kind::AirQuality => ("8D", "C6", "float", json!({"minValue":0,"maxValue":1000,"minStep":1})),
                    Kind::Filter => ("BA", "AB", "float", json!({"minValue":0,"maxValue":100,"minStep":1})),
                    Kind::RelayFan => ("B7", "B0", "uint8", json!({"minValue":0,"maxValue":1,"minStep":1,"valid-values":[0,1]})),
                };
                let value = state.value(&cap.property).and_then(|value| exposed_value(cap, value));
                let mut characteristic = json!({"iid":base+1,"type":ty,"format":format,"perms":if cap.writable { vec!["pr","pw","ev"] } else { vec!["pr","ev"] }});
                if let (Some(fields), Some(meta)) = (characteristic.as_object_mut(), meta.as_object()) { fields.extend(meta.clone()); }
                if let Some(value) = &value { characteristic["value"] = value.clone(); }
                let mut chars = vec![characteristic];
                if let Some((ty, format, metadata)) = secondary_characteristic(cap.kind) {
                    let mut item = json!({"iid":base+2,"type":ty,"format":format,"perms":["pr","ev"]});
                    item.as_object_mut().expect("characteristic object").extend(metadata);
                    if let Some(value) = value.as_ref().and_then(|value| secondary_value(cap.kind, value)) {
                        item["value"] = value;
                    }
                    chars.push(item);
                }
                if cap.kind == Kind::Light {
                    for adjustment in mapped.capabilities.iter().filter(|candidate| candidate.property.siid == cap.property.siid) {
                        if adjustment.role == Role::Rgb {
                            let hs = state.color(&adjustment.property);
                            for (index, (ty, max, unit)) in [("13", 360, "arcdegrees"), ("2F", 100, "percentage")].into_iter().enumerate() {
                                let mut item = json!({"iid":iid(adjustment) + 1 + index as u64,"type":ty,"format":"float","perms":["pr","pw","ev"],
                                    "minValue":0,"maxValue":max,"minStep":1,"unit":unit});
                                if let Some(hs) = hs { item["value"] = json!(hs[index]); }
                                chars.push(item);
                            }
                            continue;
                        }
                        let Some(level) = adjustment.level.and_then(HapLightLevel::new) else { continue; };
                        let (min, max) = level.range();
                        let (ty, format, unit) = match adjustment.role {
                            Role::Brightness => ("8", "int", Some("percentage")),
                            Role::ColorTemperature => ("CE", "uint32", None),
                            _ => continue,
                        };
                        let mut item = json!({"iid":iid(adjustment)+1,"type":ty,"format":format,"perms":["pr","pw","ev"],"minValue":min,"maxValue":max,"minStep":1});
                        if let Some(unit) = unit { item["unit"] = json!(unit); }
                        if let Some(value) = state.value(&adjustment.property) { item["value"] = value.clone(); }
                        chars.push(item);
                    }
                }
                services.push(json!({"iid":base,"type":service,"primary":index == 0 && mapped.controls.is_none(),"characteristics":chars}));
            }
            json!({"aid":aid,"services":services})
        }).collect()
    }

    pub(super) fn capability(&self, aid: u64, id: u64) -> Option<Option<WriteTarget>> {
        let state = self.state.read().ok()?;
        let device = state.layout.get(&aid)?;
        let bind = |property: &miot::Property, encoding, light| WriteTarget {
            key: device.key.clone(),
            urn: device.urn.clone(),
            property: property.clone(),
            encoding,
            light,
            fan_power: None,
            grouped: light,
            relay_generation: device
                .relay_identity
                .filter(|(channel, _)| *channel != 0)
                .map_or(0, |(_, generation)| generation),
        };
        if id > SERVICE_IID {
            let group = device.controls.as_ref()?;
            return controls::characteristics(group, state.units(aid), |_| None)
                .into_iter()
                .find(|item| item.iid == id)
                .map(|item| {
                    item.control.map(|(property, encoding)| {
                        let mut target = bind(property, encoding, false);
                        target.grouped = matches!(
                            group,
                            miot::ControlGroup::Fan { .. }
                                | miot::ControlGroup::Purifier { .. }
                                | miot::ControlGroup::Humidifier { .. }
                        ) && !target.is_fixed();
                        if let miot::ControlGroup::Fan { power, .. } = group
                            && matches!(target.encoding, Encoding::FanSpeed(_))
                        {
                            target.fan_power = Some(power.clone());
                        }
                        target
                    })
                });
        }
        device.capabilities.iter().find_map(|cap| {
            let base = iid(cap);
            if cap.role == Role::Rgb {
                let axis = match id.checked_sub(base) {
                    Some(1) => color::Component::Hue,
                    Some(2) => color::Component::Saturation,
                    _ => return None,
                };
                return Some(Some(bind(&cap.property, Encoding::Color(axis), true)));
            }
            if id == base + 1 || (id == base + 2 && secondary_characteristic(cap.kind).is_some()) {
                Some((cap.writable && id == base + 1).then(|| {
                    bind(
                        &cap.property,
                        if cap.kind == Kind::RelayFan {
                            Encoding::Binary
                        } else {
                            cap.level
                                .and_then(HapLightLevel::new)
                                .map_or(Encoding::Scalar(cap.role), Encoding::LightLevel)
                        },
                        cap.kind == Kind::Light,
                    )
                }))
            } else {
                None
            }
        })
    }

    pub(super) async fn write(
        &self,
        target: WriteTarget,
        payload: Value,
        graph: &Graph,
        source: u64,
        expires: Option<Instant>,
    ) -> Result<(), ReadError> {
        if matches!(
            target.encoding,
            Encoding::AirerTarget { .. } | Encoding::AirerHold(_)
        ) {
            let count = self
                .devices
                .write_lift(target.key, target.urn, target.property, payload, expires)
                .await?;
            return if count == 1 {
                Ok(())
            } else {
                Err(ReadError::Offline)
            };
        }
        let count = self
            .devices
            .write_properties(
                target.key,
                target.urn,
                vec![(target.property.clone(), payload.clone())],
                expires,
                target.relay_generation,
            )
            .await?;
        if count == 0 {
            return Err(ReadError::Offline);
        }
        self.update(graph, [(target.property, Some(payload))], source);
        Ok(())
    }

    pub(super) async fn write_service(
        &self,
        writes: Vec<(u64, WriteTarget, &Value)>,
        graph: &Graph,
        source: u64,
        expires: Option<Instant>,
    ) -> Option<Result<Vec<CommandResponse>, ReadError>> {
        let (_, first, _) = writes.first()?;
        let (key, urn) = (first.key.clone(), first.urn.clone());
        let relay_generation = first.relay_generation;
        let contains_color = writes
            .iter()
            .any(|(_, target, _)| matches!(target.encoding, Encoding::Color(_)));
        let _color = if contains_color {
            match self.color_commands.try_lock() {
                Ok(guard) => Some(guard),
                Err(_) => return Some(Err(ReadError::Busy)),
            }
        } else {
            None
        };
        let mut seen = BTreeSet::new();
        let mut entries = Vec::new();
        let mut color_values = Vec::new();
        let mut color_temperature = false;
        for (iid, target, value) in writes {
            if !seen.insert(iid) || seen.len() > if contains_color { 4 } else { 3 } {
                return None;
            }
            if let Encoding::Color(axis) = &target.encoding {
                color_values.push((iid, *axis, target.property, axis.input(value)?));
                continue;
            }
            if matches!(&target.encoding, Encoding::LightLevel(level) if level.is_temperature()) {
                color_temperature = true;
            }
            let (payload, response) = target.encode(value)?;
            let (property, order) = match (&target.encoding, payload.as_bool()) {
                (Encoding::Scalar(Role::Power), Some(true)) => (target.property, 0),
                (Encoding::Scalar(Role::Power), Some(false)) => (target.property, 2),
                (Encoding::FanSpeed(_), Some(false)) => (target.fan_power?, 2),
                (Encoding::Binary, Some(on)) if iid == controls::ACTIVE_IID => {
                    (target.property, if on { 0 } else { 2 })
                }
                _ => (target.property, 1),
            };
            entries.push((order, iid, property, payload, response));
        }
        let mut hue_write = None;
        if let Some((_, _, property, _)) = color_values.first() {
            if color_temperature {
                return None;
            }
            let state = self.state.read().expect("HAP graph lock");
            let observed = state.color(property);
            if observed.is_none() && color_values.len() != 2 {
                return Some(Err(ReadError::Offline));
            }
            let mut hs = observed.unwrap_or_default();
            for &(_, axis, _, value) in &color_values {
                hs[axis.index()] = value;
            }
            let packed = color::pack(hs);
            let actual = color::unpack(&packed, hs[0])?;
            hue_write = Some((property.clone(), hs[0]));
            for (iid, axis, property, _) in color_values {
                entries.push((
                    1,
                    iid,
                    property,
                    packed.clone(),
                    json!(actual[axis.index()]),
                ));
            }
        }
        entries.sort_by_key(|(order, ..)| *order);
        let mut commands: Vec<(miot::Property, Value)> = Vec::new();
        let mut responses = Vec::new();
        for (_, iid, property, payload, response) in entries {
            let index = if let Some(index) = commands.iter().position(|(key, _)| *key == property) {
                if commands[index].1 != payload {
                    return None;
                }
                index
            } else {
                commands.push((property, payload));
                commands.len() - 1
            };
            responses.push((index, iid, response));
        }
        let count = match self
            .devices
            .write_properties(key, urn, commands.clone(), expires, relay_generation)
            .await
        {
            Ok(count) => count,
            Err(error) => return Some(Err(error)),
        };
        if let Some((property, hue)) = hue_write
            && let Some((_, value)) = commands
                .iter()
                .take(count)
                .find(|(key, _)| key == &property)
        {
            let mut state = self.state.write().expect("HAP graph lock");
            let previous = state.color(&property);
            state.color_hues.insert(property.clone(), hue);
            if previous.is_some_and(|[old_hue, saturation]| saturation == 0.0 && old_hue != hue)
                && color::unpack(value, hue).is_some_and(|hs| hs[1] == 0.0)
                && let Some((&aid, cap)) = state.layout.iter().find_map(|(aid, device)| {
                    device
                        .capabilities
                        .iter()
                        .find(|cap| cap.property == property)
                        .map(|cap| (aid, cap))
                })
            {
                let _ = graph.changes.send(Change {
                    aid,
                    iid: iid(cap) + 1,
                    value: json!(hue),
                    source,
                });
            }
        }
        self.update(
            graph,
            commands
                .into_iter()
                .take(count)
                .map(|(key, value)| (key, Some(value))),
            source,
        );
        Some(Ok(responses
            .into_iter()
            .map(|(index, iid, value)| CommandResponse {
                iid,
                value: (index < count).then_some(value),
            })
            .collect()))
    }

    pub(super) fn is_thermostat(&self, aid: u64) -> bool {
        self.state
            .read()
            .expect("HAP graph lock")
            .thermostat(aid)
            .is_some()
    }

    pub(super) fn set_display_units(
        &self,
        aid: u64,
        value: &Value,
        graph: &Graph,
        source: u64,
    ) -> bool {
        let Some(units) = value.as_u64().filter(|&units| units <= 1) else {
            return false;
        };
        let mut state = self.state.write().expect("HAP graph lock");
        if state.thermostat(aid).is_none() {
            return false;
        }
        if state.units(aid) != units as u8 {
            state.display_units.insert(aid, units as u8);
            let _ = graph.changes.send(Change {
                aid,
                iid: HVAC_UNITS_IID,
                value: value.clone(),
                source,
            });
        }
        true
    }

    pub(super) async fn write_thermostat(
        &self,
        aid: u64,
        writes: &[(u64, &Value)],
        graph: &Graph,
        source: u64,
        expires: Option<Instant>,
    ) -> Option<Result<Vec<CommandResponse>, ReadError>> {
        let (key, urn, plan) = {
            let state = self.state.read().expect("HAP graph lock");
            let device = state.thermostat(aid)?;
            let group = device.controls.as_ref()?;
            let Some(plan) = controls::climate_plan(group, writes, |key| state.value(key)) else {
                tracing::warn!(
                    fields = writes.len(),
                    "HomeKit thermostat command could not be planned"
                );
                return None;
            };
            (device.key.clone(), device.urn.clone(), plan)
        };
        let planned = plan.commands.len();
        tracing::debug!(planned, "HomeKit thermostat provider writes planned");
        let count = match self
            .devices
            .write_properties(key, urn, plan.commands.clone(), expires, 0)
            .await
        {
            Ok(count) => count,
            Err(error) => {
                tracing::warn!(planned, reason = ?error, "HomeKit thermostat provider transaction failed");
                return Some(Err(error));
            }
        };
        tracing::info!(
            planned,
            acknowledged = count,
            "HomeKit thermostat provider writes completed"
        );
        self.update(
            graph,
            plan.commands
                .into_iter()
                .take(count)
                .map(|(key, value)| (key, Some(value))),
            source,
        );
        Some(Ok(plan
            .responses
            .into_iter()
            .map(|(iid, needed, value)| CommandResponse {
                iid,
                value: (count >= needed).then_some(value),
            })
            .collect()))
    }

    pub(super) async fn run(&self, graph: &Graph, store: &Arc<Store>) {
        let mut layout_hash = self.restored_fingerprint;
        let mut next_inventory = Instant::now();
        let mut next_read = Some(Instant::now());
        let mut rate_backoff = Duration::ZERO;
        let mut last_link = None;
        let mut poll = tokio::time::interval(POLL);
        poll.set_missed_tick_behavior(MissedTickBehavior::Skip);
        let mut acknowledgements = self.devices.lift_acknowledgements();
        loop {
            tokio::select! {
                acknowledgement = acknowledgements.recv() => {
                    if let Ok(acknowledgement) = acknowledgement
                        && self.devices.link().await == Some(acknowledgement.link)
                    {
                        self.update(graph, [(acknowledgement.property, Some(acknowledgement.value))], 0);
                    }
                    continue;
                }
                _ = poll.tick() => (),
            }
            if Instant::now() >= next_inventory {
                next_inventory = Instant::now() + INVENTORY_PERIOD;
                self.devices.inventory().await;
            }
            let link = self.devices.link().await;
            if link != last_link {
                last_link = link;
                next_read = Some(Instant::now());
                rate_backoff = Duration::ZERO;
            }
            let Some(chosen) = self.devices.chosen().await else {
                continue;
            };
            let urns = chosen
                .iter()
                .map(|(_, device)| device.urn.as_str())
                .collect();
            let specs = self.devices.bridge_specs(urns).await;
            let mut mapped = Vec::new();
            for (did, device) in chosen {
                let Some(spec) = specs.get(&device.urn) else {
                    let state = self.state.read().expect("HAP graph lock");
                    mapped.extend(
                        state
                            .layout
                            .values()
                            .filter(|old| old.key == device.key && old.urn == device.urn)
                            .cloned(),
                    );
                    continue;
                };
                if let Some(profile) = bridge_profile(&device.urn, spec, device.switch_channel) {
                    mapped.extend(project(&device, &did, profile));
                }
            }
            if self.devices.link().await == link {
                self.publish(graph, store, mapped, link, &mut layout_hash)
                    .await;
            }
            if next_read.is_none_or(|next| Instant::now() < next) {
                continue;
            }
            let Some((scope, keys)) = self.poll_keys() else {
                continue;
            };
            if keys.is_empty() {
                continue;
            }
            let poll_started = Instant::now();
            let observations = self.devices.read(scope, keys.clone()).await;
            if self.devices.link().await != link {
                continue;
            }
            match observations {
                Err(PollError::RateLimited(retry_after)) => {
                    rate_backoff =
                        (rate_backoff * 2).clamp(Duration::from_secs(30), Duration::from_secs(120));
                    next_read = Instant::now()
                        .checked_add(rate_backoff.max(retry_after.unwrap_or_default()));
                    tracing::warn!("HAP 属性轮询受米家限流");
                }
                Err(PollError::Offline) => {
                    tracing::warn!(
                        properties = keys.len(),
                        "HAP cloud property poll failed; backing off"
                    );
                    next_read = Some(Instant::now() + Duration::from_secs(30));
                    self.update_observations(
                        graph,
                        keys.into_iter().map(|key| (key, None, poll_started)),
                        0,
                        true,
                    )
                }
                Ok(rows) => {
                    rate_backoff = Duration::ZERO;
                    let mut values = BTreeMap::new();
                    for (row, observed_at) in rows {
                        let value = if row.code == 0 { row.value } else { None };
                        match values.entry(row.key) {
                            std::collections::btree_map::Entry::Vacant(v) => {
                                v.insert((value, observed_at));
                            }
                            std::collections::btree_map::Entry::Occupied(mut v) => {
                                v.insert((None, observed_at));
                            }
                        }
                    }
                    self.update_observations(
                        graph,
                        keys.into_iter().map(|key| {
                            let (value, observed_at) =
                                values.remove(&key).unwrap_or((None, poll_started));
                            (key, value, observed_at)
                        }),
                        0,
                        true,
                    );
                }
            }
        }
    }

    fn poll_keys(&self) -> Option<(String, Vec<miot::Property>)> {
        let state = self.state.read().ok()?;
        let scope = state
            .layout
            .values()
            .next()?
            .key
            .split_once('/')?
            .0
            .to_owned();
        let keys: BTreeSet<_> = state
            .layout
            .values()
            .flat_map(properties)
            .cloned()
            .collect();
        Some((scope, keys.into_iter().collect()))
    }

    async fn publish(
        &self,
        graph: &Graph,
        store: &Arc<Store>,
        mut devices: Vec<Mapped>,
        link: Option<[u8; 16]>,
        previous: &mut Option<[u8; 32]>,
    ) {
        devices.sort_by(|a, b| {
            (&a.key, a.airer_light, a.relay_identity).cmp(&(
                &b.key,
                b.airer_light,
                b.relay_identity,
            ))
        });
        let shape: Vec<_> = devices
            .iter()
            .map(|d| {
                (
                    allocation_key(d),
                    &d.name,
                    &d.urn,
                    &d.capabilities,
                    &d.controls,
                )
            })
            .collect();
        let Ok(bytes) = serde_json::to_vec(&(link, shape)) else {
            return;
        };
        let fingerprint: [u8; 32] = Sha256::digest(bytes).into();
        if *previous == Some(fingerprint) {
            return;
        }
        let Ok(layout) = store.catalog(devices, link, fingerprint).await else {
            tracing::warn!("cannot publish HAP topology");
            return;
        };
        let mut state = self.state.write().expect("HAP graph lock");
        let previous_keys: BTreeSet<_> = state
            .layout
            .values()
            .map(|device| device.key.as_str())
            .collect();
        let keys: BTreeSet<_> = layout
            .values()
            .filter(|device| {
                previous_keys.contains(device.key.as_str())
                    && state
                        .layout
                        .values()
                        .any(|previous| previous.key == device.key && previous.urn == device.urn)
            })
            .flat_map(|device| properties(device).chain(airer_motor(device)))
            .cloned()
            .collect();
        tracing::info!(
            accessories = layout.len(),
            curtains = layout
                .values()
                .filter(|device| matches!(
                    device.controls,
                    Some(miot::ControlGroup::Curtain { .. })
                ))
                .count(),
            air_conditioners = layout
                .values()
                .filter(|device| matches!(
                    device.controls,
                    Some(miot::ControlGroup::AirConditioner { .. })
                ))
                .count(),
            revision = store.revision(),
            "HAP topology published"
        );
        state.layout = layout;
        state.observations.retain(|key, _| keys.contains(key));
        state.color_hues.retain(|key, _| keys.contains(key));
        drop(state);
        *previous = Some(fingerprint);
        graph.topology_changed.send_replace(store.revision());
    }

    fn update(
        &self,
        graph: &Graph,
        values: impl IntoIterator<Item = (miot::Property, Option<Value>)>,
        source: u64,
    ) {
        self.update_observations(
            graph,
            values
                .into_iter()
                .map(|(key, value)| (key, value, Instant::now())),
            source,
            false,
        );
    }

    fn update_observations(
        &self,
        graph: &Graph,
        values: impl IntoIterator<Item = (miot::Property, Option<Value>, Instant)>,
        source: u64,
        from_poll: bool,
    ) {
        let mut state = self.state.write().expect("HAP graph lock");
        let before = state.group_values();
        for (property, value, observed_at) in values {
            if from_poll
                && state
                    .observations
                    .get(&property)
                    .is_some_and(|value| value.updated > observed_at)
            {
                continue;
            }
            let basic = state.layout.iter().find_map(|(&aid, d)| {
                d.capabilities
                    .iter()
                    .find(|c| c.property == property)
                    .map(|cap| (aid, cap.clone()))
            });
            let grouped = state
                .layout
                .values()
                .filter_map(|device| device.controls.as_ref())
                .any(|control| control.tracks(&property));
            if basic.is_none() && !grouped {
                continue;
            }
            let value = if let Some((_, cap)) = &basic {
                value.and_then(|value| match cap.level {
                    Some(level) => {
                        Encoding::LightLevel(HapLightLevel::new(level)?).observed(&value)
                    }
                    None => miot::normalize(cap.role, value),
                })
            } else {
                value
            };
            let Some(value) = value else {
                state.observations.remove(&property);
                continue;
            };
            let previous = state.observations.insert(
                property,
                Observation {
                    value: value.clone(),
                    updated: observed_at,
                },
            );
            let Some((aid, cap)) = basic else {
                continue;
            };
            if cap.role == Role::Rgb {
                let remembered = state.color_hues.get(&cap.property).copied().unwrap_or(0.0);
                let previous = previous
                    .as_ref()
                    .filter(|obs| obs.updated.elapsed() < STALE)
                    .and_then(|obs| color::unpack(&obs.value, remembered));
                if let Some(hs) = color::unpack(&value, remembered) {
                    for (index, value) in hs.into_iter().enumerate() {
                        if previous.is_none_or(|old| old[index] != value) {
                            let _ = graph.changes.send(Change {
                                aid,
                                iid: iid(&cap) + 1 + index as u64,
                                value: json!(value),
                                source,
                            });
                        }
                    }
                }
                continue;
            }
            let Some(value) = exposed_value(&cap, &value) else {
                continue;
            };
            let old_value = previous
                .as_ref()
                .filter(|prior| prior.updated.elapsed() < STALE)
                .and_then(|prior| exposed_value(&cap, &prior.value));
            if old_value.as_ref() == Some(&value) {
                continue;
            }
            let secondary = secondary_value(cap.kind, &value);
            let _ = graph.changes.send(Change {
                aid,
                iid: iid(&cap) + 1,
                value,
                source,
            });
            if let Some(value) = secondary
                && old_value
                    .as_ref()
                    .and_then(|prior| secondary_value(cap.kind, prior))
                    .as_ref()
                    != Some(&value)
            {
                let _ = graph.changes.send(Change {
                    aid,
                    iid: iid(&cap) + 2,
                    value,
                    source,
                });
            }
        }
        for ((aid, iid), value) in state.group_values() {
            if before.get(&(aid, iid)) != Some(&value) {
                let _ = graph.changes.send(Change {
                    aid,
                    iid,
                    value,
                    source,
                });
            }
        }
    }
}

impl State {
    fn units(&self, aid: u64) -> u8 {
        self.display_units.get(&aid).copied().unwrap_or(0)
    }

    fn thermostat(&self, aid: u64) -> Option<&Mapped> {
        self.layout.get(&aid).filter(|device| {
            device
                .controls
                .as_ref()
                .and_then(miot::ControlGroup::thermostat)
                .is_some()
        })
    }
    fn value(&self, key: &miot::Property) -> Option<&Value> {
        self.observations
            .get(key)
            .filter(|obs| obs.updated.elapsed() < STALE)
            .map(|obs| &obs.value)
    }

    fn color(&self, key: &miot::Property) -> Option<[f64; 2]> {
        color::unpack(
            self.value(key)?,
            self.color_hues.get(key).copied().unwrap_or(0.0),
        )
    }

    fn group_value(&self, group: &miot::ControlGroup, key: &miot::Property) -> Option<&Value> {
        if matches!(group, miot::ControlGroup::Airer { .. }) {
            return self
                .observations
                .get(key)
                .map(|observation| &observation.value);
        }
        self.value(key)
    }

    fn group_values(&self) -> BTreeMap<(u64, u64), Value> {
        self.layout
            .iter()
            .filter_map(|(&aid, device)| device.controls.as_ref().map(|group| (aid, group)))
            .flat_map(|(aid, group)| {
                controls::characteristics(group, self.units(aid), |key| {
                    self.group_value(group, key)
                })
                .into_iter()
                .filter_map(move |item| Some(((aid, item.iid), item.value?)))
            })
            .collect()
    }
}

fn secondary_characteristic(
    kind: Kind,
) -> Option<(&'static str, &'static str, serde_json::Map<String, Value>)> {
    let (ty, format, metadata) = match kind {
        Kind::Outlet => ("26", "bool", json!({})),
        Kind::AirQuality => (
            "95",
            "uint8",
            json!({"minValue":0,"maxValue":5,"minStep":1}),
        ),
        Kind::Filter => (
            "AC",
            "uint8",
            json!({"minValue":0,"maxValue":1,"minStep":1}),
        ),
        _ => return None,
    };
    Some((ty, format, metadata.as_object()?.clone()))
}

fn secondary_value(kind: Kind, value: &Value) -> Option<Value> {
    match kind {
        Kind::Outlet => Some(value.clone()),
        Kind::AirQuality => {
            let density = value.as_f64()?;
            let quality = [12.0, 35.0, 55.0, 150.0]
                .iter()
                .take_while(|limit| density > **limit)
                .count()
                + 1;
            Some(json!(quality))
        }
        Kind::Filter => Some(json!(u8::from(value.as_f64()? == 0.0))),
        _ => None,
    }
}

fn exposed_value(cap: &Capability, value: &Value) -> Option<Value> {
    match (cap.kind, cap.role) {
        (Kind::RelayFan, _) => Encoding::Binary.observed(value),
        (_, Role::Temperature) => controls::current_temperature(value),
        (_, Role::Illuminance) => value.as_f64().map(|lux| Value::from(lux.max(0.0001))),
        _ => Some(value.clone()),
    }
}

pub(crate) fn bridge_candidate(urn: &str) -> bool {
    miot::valid_urn(urn)
        && !miot::protected_outlet(None, Some(urn))
        && matches!(
            miot::device_type(urn),
            Some(
                "switch"
                    | "outlet"
                    | "power-strip"
                    | "light"
                    | "curtain"
                    | "air-conditioner"
                    | "heater"
                    | "humidifier"
                    | "airer"
                    | "bath-heater"
                    | "fan"
                    | "air-purifier"
                    | "temperature-sensor"
                    | "humidity-sensor"
                    | "temperature-humidity-sensor"
                    | "magnet-sensor"
                    | "occupancy-sensor"
            )
        )
}

fn supports_primary(
    urn: &str,
    capabilities: &[Capability],
    control: Option<&miot::ControlGroup>,
) -> bool {
    use miot::ControlGroup;
    let has = |kind| capabilities.iter().any(|cap| cap.kind == kind);
    let has_power = |kind| {
        capabilities
            .iter()
            .any(|cap| cap.kind == kind && cap.role == Role::Power)
    };
    match miot::device_type(urn) {
        Some("switch") => has_power(Kind::Switch),
        Some("outlet" | "power-strip") => has_power(Kind::Outlet),
        Some("light" | "bath-heater") => has_power(Kind::Light),
        Some("airer") => {
            matches!(control, Some(ControlGroup::Airer { .. })) || has_power(Kind::Light)
        }
        Some("curtain") => matches!(control, Some(ControlGroup::Curtain { .. })),
        Some("air-conditioner") => matches!(control, Some(ControlGroup::AirConditioner { .. })),
        Some("heater") => matches!(control, Some(ControlGroup::Heater { .. })),
        Some("humidifier") => matches!(control, Some(ControlGroup::Humidifier { .. })),
        Some("fan") => matches!(control, Some(ControlGroup::Fan { .. })),
        Some("air-purifier") => matches!(control, Some(ControlGroup::Purifier { .. })),
        Some("temperature-sensor") => has(Kind::Temperature),
        Some("humidity-sensor") => has(Kind::Humidity),
        Some("temperature-humidity-sensor") => has(Kind::Temperature) || has(Kind::Humidity),
        Some("magnet-sensor") => has(Kind::Contact),
        Some("occupancy-sensor") => has(Kind::Occupancy),
        _ => false,
    }
}

pub(crate) fn bridge_profile(urn: &str, spec: &Profile, channel: Option<u16>) -> Option<Profile> {
    if !bridge_candidate(urn) {
        return None;
    }
    let mut profile = spec.clone();
    limit_capabilities(&mut profile.capabilities, &mut profile.controls);
    if let Some(channel) = channel {
        profile
            .capabilities
            .retain(|cap| cap.property.siid == channel && cap.property.piid == 1);
    }
    supports_primary(urn, &profile.capabilities, profile.controls.as_ref()).then_some(profile)
}

pub(crate) fn describe_mapping(mapped: &[Mapped]) -> BTreeSet<&'static str> {
    use miot::ControlGroup;
    let mut names = mapped
        .iter()
        .flat_map(|device| &device.capabilities)
        .map(|cap| match cap.role {
            Role::Brightness => "brightness",
            Role::ColorTemperature => "color_temperature",
            Role::Rgb => "rgb",
            _ => match cap.kind {
                Kind::Switch => "switch",
                Kind::Outlet => "outlet",
                Kind::Light => "light",
                Kind::Temperature => "temperature",
                Kind::Humidity => "humidity",
                Kind::Contact => "contact",
                Kind::Occupancy => "occupancy",
                Kind::Illuminance => "illuminance",
                Kind::AirQuality => "air_quality",
                Kind::Filter => "filter_life",
                Kind::RelayFan => "fan",
            },
        })
        .collect::<BTreeSet<_>>();
    for control in mapped.iter().filter_map(|device| device.controls.as_ref()) {
        names.insert(match control {
            ControlGroup::Curtain { .. } => "curtain",
            ControlGroup::Airer { .. } => "airer_lift",
            ControlGroup::AirConditioner { .. } | ControlGroup::Heater { .. } => "thermostat",
            ControlGroup::Humidifier { .. } => "humidifier",
            ControlGroup::Fan { .. } => "fan",
            ControlGroup::Purifier { .. } => "air_purifier",
        });
    }
    names
}

fn limit_capabilities(capabilities: &mut Vec<Capability>, group: &mut Option<miot::ControlGroup>) {
    capabilities.retain(|cap| {
        cap.level
            .is_none_or(|level| HapLightLevel::new(level).is_some())
    });
    if group
        .as_ref()
        .and_then(miot::ControlGroup::thermostat)
        .is_some_and(|device| controls::target_range(device.limits).is_none())
    {
        *group = None;
    }
}

pub(crate) fn project(device: &miot::Device, did: &str, mut profile: Profile) -> Vec<Mapped> {
    profile.attach(did);
    let name: String = device
        .name
        .chars()
        .filter(|ch| !ch.is_control())
        .take(100)
        .collect();
    let name = if name.trim().is_empty() {
        "HomeFerry device".into()
    } else {
        name
    };
    let mut accessory = Mapped {
        key: device.key.clone(),
        urn: device.urn.clone(),
        name,
        capabilities: Vec::new(),
        controls: profile.controls,
        airer_light: false,
        relay_identity: (device.mapping.base_generation != 0)
            .then_some((0, device.mapping.base_generation)),
    };
    let mut projected = Vec::new();
    let split_labels = profile.capabilities.len() > 1;
    for mut cap in profile.capabilities {
        let channel = cap.property.siid;
        let mapping = (cap.kind == Kind::Switch && cap.role == Role::Power && cap.writable)
            .then(|| device.mapping.channels.get(&channel))
            .flatten();
        match mapping {
            Some(mapping) if mapping.hidden => (),
            Some(mapping) if mapping.generation != 0 => {
                cap.kind = match mapping.kind {
                    miot::RelayType::Switch => Kind::Switch,
                    miot::RelayType::Lightbulb => Kind::Light,
                    miot::RelayType::Outlet => Kind::Outlet,
                    miot::RelayType::Fan => Kind::RelayFan,
                };
                let name = if split_labels {
                    let suffix = format!(" · 通道 {channel}");
                    let end = accessory.name.floor_char_boundary(64 - suffix.len());
                    format!("{}{suffix}", &accessory.name[..end])
                } else {
                    accessory.name.clone()
                };
                projected.push(Mapped {
                    name,
                    key: device.key.clone(),
                    urn: device.urn.clone(),
                    capabilities: vec![cap],
                    controls: None,
                    airer_light: false,
                    relay_identity: Some((channel, mapping.generation)),
                });
            }
            _ => accessory.capabilities.push(cap),
        }
    }
    if let Some(light) = split_airer_light(&mut accessory) {
        projected.push(light);
    }
    if accessory.controls.is_some() || !accessory.capabilities.is_empty() {
        projected.push(accessory);
    }
    projected
}

fn separate_airer_light(capabilities: &[Capability], control: Option<&miot::ControlGroup>) -> bool {
    matches!(control, Some(miot::ControlGroup::Airer { .. }))
        && capabilities
            .iter()
            .any(|capability| capability.kind == Kind::Light)
}

pub(super) fn split_airer_light(device: &mut Mapped) -> Option<Mapped> {
    if !separate_airer_light(&device.capabilities, device.controls.as_ref()) {
        return None;
    }
    let (lights, other) = std::mem::take(&mut device.capabilities)
        .into_iter()
        .partition::<Vec<_>, _>(|capability| capability.kind == Kind::Light);
    device.capabilities = other;
    let suffix = " 灯";
    let end = device.name.floor_char_boundary(64 - suffix.len());
    Some(Mapped {
        name: format!("{}{suffix}", &device.name[..end]),
        key: device.key.clone(),
        urn: device.urn.clone(),
        capabilities: lights,
        controls: None,
        airer_light: true,
        relay_identity: None,
    })
}

fn airer_motor(device: &Mapped) -> Option<&miot::Property> {
    match device.controls.as_ref()? {
        miot::ControlGroup::Airer { motor, .. } => Some(motor),
        _ => None,
    }
}

fn properties(device: &Mapped) -> impl Iterator<Item = &miot::Property> {
    device.capabilities.iter().map(|cap| &cap.property).chain(
        device
            .controls
            .iter()
            .flat_map(miot::ControlGroup::properties),
    )
}

fn iid(cap: &Capability) -> u64 {
    let role = match cap.role {
        Role::Power => 0,
        Role::Temperature => 4,
        Role::Humidity => 8,
        Role::Brightness => 12,
        Role::ColorTemperature => 14,
        Role::Rgb => return 1_500_000 + u64::from(cap.property.siid) * 3,
        role => {
            let offset = match role {
                Role::Contact => 0,
                Role::Occupancy => 2,
                Role::Illuminance => 4,
                Role::Particulates => 6,
                Role::FilterLife => 9,
                _ => unreachable!("existing roles use the original namespace"),
            };
            return 1_100_000 + u64::from(cap.property.siid) * 12 + offset;
        }
    };
    100 + u64::from(cap.property.siid) * 16 + role
}
