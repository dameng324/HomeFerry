#[cfg(test)]
mod tests;

use serde_json::{Value, json};

use crate::miot::{self, ControlGroup, Property, Role, Setpoint};

pub(super) const CURRENT_TEMPERATURE_MIN: f64 = 0.0;
pub(super) const CURRENT_TEMPERATURE_MAX: f64 = 100.0;

pub(super) fn current_temperature(value: &Value) -> Option<Value> {
    let value = value
        .as_f64()?
        .clamp(CURRENT_TEMPERATURE_MIN, CURRENT_TEMPERATURE_MAX);
    Some(json!((value * 10.0).round() / 10.0))
}

pub(super) fn target_range(limits: Setpoint) -> Option<Setpoint> {
    limits.clipped(10.0, 38.0)
}

#[derive(Clone)]
pub(super) struct HapLightLevel {
    native: miot::LightLevel,
    min: u32,
    max: u32,
}

impl HapLightLevel {
    pub(super) fn is_temperature(&self) -> bool {
        self.native.role == Role::ColorTemperature
    }

    pub(super) fn new(native: miot::LightLevel) -> Option<Self> {
        let (min, max, step) = native.native_range();
        let (min, max) = match native.role {
            Role::Brightness => (min, max),
            Role::ColorTemperature => {
                let low = min.max(2500);
                let high = max.min(20000);
                if low > high {
                    return None;
                }
                let first = (low - min).div_ceil(step);
                let last = (high - min) / step;
                if first > last {
                    return None;
                }
                let bounds = (min + first * step, min + last * step);
                if mirek(bounds.0) == mirek(bounds.1) {
                    return None;
                }
                bounds
            }
            _ => return None,
        };
        Some(Self { native, min, max })
    }

    pub(super) fn range(&self) -> (u32, u32) {
        match self.native.role {
            Role::Brightness => (0, self.max),
            _ => (mirek(self.max), mirek(self.min)),
        }
    }

    fn observe(&self, value: &Value) -> Option<Value> {
        match self.native.role {
            Role::Brightness => value
                .as_u64()
                .filter(|&value| value <= u64::from(self.max))
                .map(|value| json!(value)),
            _ => Some(json!(mirek(
                self.native.observe_native(value)?.clamp(self.min, self.max)
            ))),
        }
    }

    fn encode(&self, value: &Value) -> Option<Value> {
        let value = u32::try_from(value.as_u64()?).ok()?;
        let (min, max) = self.range();
        if !(min..=max).contains(&value) {
            return None;
        }
        let value = match self.native.role {
            Role::Brightness => value,
            _ => mirek(value),
        }
        .clamp(self.min, self.max);
        let (_, _, step) = self.native.native_range();
        let offset = u64::from(value - self.min);
        let step = u64::from(step);
        Some(json!(
            u64::from(self.min) + (offset + step / 2) / step * step
        ))
    }
}

fn mirek(value: u32) -> u32 {
    (1_000_000 + value / 2) / value
}

pub(super) const SERVICE_IID: u64 = 2_000_000;
pub(in crate::hap) const HVAC_MODE_IID: u64 = SERVICE_IID + 9;
pub(in crate::hap) const HVAC_TEMP_IID: u64 = SERVICE_IID + 10;
pub(in crate::hap) const HVAC_UNITS_IID: u64 = SERVICE_IID + 11;
pub(super) const ACTIVE_IID: u64 = SERVICE_IID + 12;

#[derive(Clone)]
pub(in crate::hap) enum Encoding {
    Scalar(Role),
    LightLevel(HapLightLevel),
    Position,
    AirerTarget { up: u8, down: u8 },
    AirerHold(u8),
    Binary,
    Fixed(u8),
    Setpoint(Setpoint),
    Color(super::color::Component),
    FanSpeed([u8; 3]),
    PurifierMode([u8; 3]),
}

impl Encoding {
    pub(in crate::hap) fn observed(&self, value: &Value) -> Option<Value> {
        match self {
            Self::Scalar(role) => miot::normalize(*role, value.clone()),
            Self::LightLevel(level) => level.observe(value),
            Self::Binary => power_state(value).map(|on| json!(u8::from(on))),
            Self::Fixed(value) => Some(json!(value)),
            Self::Setpoint(range) => range.observe(value),
            Self::FanSpeed(levels) => {
                if value.as_bool() == Some(false) {
                    Some(json!(0))
                } else {
                    let native = u8::try_from(value.as_u64()?).ok()?;
                    let level = levels.iter().position(|level| *level == native)?;
                    Some(json!([33, 67, 100][level]))
                }
            }
            Self::PurifierMode([manual, auto, sleep]) => {
                let native = u8::try_from(value.as_u64()?).ok()?;
                if native == *auto {
                    Some(json!(1))
                } else if native == *manual || native == *sleep {
                    Some(json!(0))
                } else {
                    None
                }
            }
            Self::AirerTarget { up, down } => {
                airer_position(value, *up, *down).map(|position| json!(position))
            }
            _ => None,
        }
    }

    pub(in crate::hap) fn encode(&self, value: &Value) -> Option<Value> {
        match self {
            Self::Scalar(role) => miot::normalize(*role, value.clone()),
            Self::LightLevel(level) => level.encode(value),
            Self::Binary => power_state(value).map(Value::from),
            Self::Fixed(expected) => {
                (value.as_u64()? == u64::from(*expected)).then(|| json!(expected))
            }
            Self::Setpoint(range) => range.encode(value),
            Self::Color(axis) => axis.input(value).map(|value| json!(value)),
            Self::FanSpeed(levels) => {
                let speed = value
                    .as_f64()
                    .filter(|speed| (0.0..=100.0).contains(speed))?;
                if speed == 0.0 {
                    Some(json!(false))
                } else {
                    let index = ((speed * 3.0 / 100.0).round() as usize).max(1) - 1;
                    Some(json!(levels[index]))
                }
            }
            Self::PurifierMode(modes) => {
                let mode = usize::try_from(value.as_u64()?).ok()?;
                (mode < 2).then(|| json!(modes[mode]))
            }
            Self::Position => position(value),
            Self::AirerTarget { up, down } => match value.as_u64()? {
                0 => Some(json!(down)),
                100 => Some(json!(up)),
                _ => None,
            },
            Self::AirerHold(pause) => (power_state(value)?).then(|| json!(pause)),
        }
    }
}

pub(super) struct Characteristic<'a> {
    pub(super) iid: u64,
    ty: &'static str,
    format: &'static str,
    metadata: Value,
    pub(super) value: Option<Value>,
    pub(super) control: Option<(&'a Property, Encoding)>,
}

impl Characteristic<'_> {
    pub(super) fn json(&self) -> Value {
        let writable = self.control.is_some()
            || matches!(self.iid, HVAC_MODE_IID | HVAC_TEMP_IID | HVAC_UNITS_IID);
        let perms = if self.ty == "6F" {
            vec!["pw"]
        } else if writable {
            vec!["pr", "pw", "ev"]
        } else {
            vec!["pr", "ev"]
        };
        let mut data = json!({"iid":self.iid,"type":self.ty,"format":self.format,"perms":perms});
        data.as_object_mut()
            .expect("characteristic object")
            .extend(self.metadata.as_object().expect("metadata object").clone());
        if let Some(value) = &self.value {
            data["value"] = value.clone();
        }
        data
    }
}

pub(super) fn service_type(group: &ControlGroup) -> &'static str {
    match group {
        ControlGroup::Curtain { .. } | ControlGroup::Airer { .. } => "8C",
        ControlGroup::AirConditioner { .. } | ControlGroup::Heater { .. } => "4A",
        ControlGroup::Humidifier { .. } => "BD",
        ControlGroup::Fan { .. } => "B7",
        ControlGroup::Purifier { .. } => "BB",
    }
}

pub(super) fn characteristics<'a>(
    group: &'a ControlGroup,
    units: u8,
    lookup: impl Fn(&Property) -> Option<&'a Value>,
) -> Vec<Characteristic<'a>> {
    let new = |offset, ty, format, metadata, value, control| Characteristic {
        iid: SERVICE_IID + offset,
        ty,
        format,
        metadata,
        value,
        control,
    };
    match group {
        ControlGroup::Fan {
            power,
            speed,
            swing,
            levels,
        } => {
            let encoding = Encoding::FanSpeed(*levels);
            let rotation = match lookup(power).and_then(power_state) {
                Some(false) => Some(json!(0)),
                Some(true) => lookup(speed).and_then(|value| encoding.observed(value)),
                None => None,
            };
            vec![
                new(
                    12,
                    "B0",
                    "uint8",
                    binary_metadata(),
                    lookup(power).and_then(|value| Encoding::Binary.observed(value)),
                    Some((power, Encoding::Binary)),
                ),
                new(
                    13,
                    "29",
                    "float",
                    json!({"unit":"percentage","minValue":0,"maxValue":100,"minStep":1}),
                    rotation,
                    Some((speed, encoding)),
                ),
                new(
                    14,
                    "B6",
                    "uint8",
                    binary_metadata(),
                    lookup(swing).and_then(|value| Encoding::Binary.observed(value)),
                    Some((swing, Encoding::Binary)),
                ),
            ]
        }
        ControlGroup::Purifier { power, mode, modes } => {
            let encoding = Encoding::PurifierMode(*modes);
            vec![
                new(
                    12,
                    "B0",
                    "uint8",
                    binary_metadata(),
                    lookup(power).and_then(|value| Encoding::Binary.observed(value)),
                    Some((power, Encoding::Binary)),
                ),
                new(
                    15,
                    "A9",
                    "uint8",
                    json!({"minValue":0,"maxValue":2,"minStep":1}),
                    lookup(power)
                        .and_then(power_state)
                        .map(|on| json!(if on { 2 } else { 0 })),
                    None,
                ),
                new(
                    16,
                    "A8",
                    "uint8",
                    binary_metadata(),
                    lookup(mode).and_then(|value| encoding.observed(value)),
                    Some((mode, encoding)),
                ),
            ]
        }
        ControlGroup::Curtain {
            position: current,
            target,
            movement,
            movement_codes,
        } => {
            let percent = json!({"unit":"percentage","minValue":0,"maxValue":100,"minStep":1});
            let motion = lookup(movement).and_then(Value::as_u64).and_then(|code| {
                movement_codes
                    .iter()
                    .position(|candidate| u64::from(*candidate) == code)
            });
            vec![
                new(
                    1,
                    "6D",
                    "uint8",
                    percent.clone(),
                    lookup(current).and_then(position),
                    None,
                ),
                new(
                    2,
                    "7C",
                    "uint8",
                    percent,
                    lookup(target).and_then(position),
                    Some((target, Encoding::Position)),
                ),
                new(
                    3,
                    "72",
                    "uint8",
                    json!({"minValue":0,"maxValue":2,"minStep":1}),
                    motion.map(|state| json!(state)),
                    None,
                ),
            ]
        }
        ControlGroup::Airer {
            motor,
            commands: [up, down, pause],
        } => {
            let estimate = lookup(motor)
                .and_then(|value| airer_position(value, *up, *down))
                .unwrap_or(50);
            let percent = json!({"unit":"percentage","minValue":0,"maxValue":100,"minStep":1});
            vec![
                new(
                    1,
                    "6D",
                    "uint8",
                    percent.clone(),
                    Some(json!(estimate)),
                    None,
                ),
                new(
                    2,
                    "7C",
                    "uint8",
                    percent,
                    Some(json!(estimate)),
                    Some((
                        motor,
                        Encoding::AirerTarget {
                            up: *up,
                            down: *down,
                        },
                    )),
                ),
                new(
                    3,
                    "72",
                    "uint8",
                    json!({"minValue":0,"maxValue":2,"minStep":1}),
                    Some(json!(2)),
                    None,
                ),
                new(
                    5,
                    "6F",
                    "bool",
                    json!({}),
                    None,
                    Some((motor, Encoding::AirerHold(*pause))),
                ),
            ]
        }
        ControlGroup::Humidifier {
            power,
            humidity,
            setpoint,
            limits,
        } => {
            let active = lookup(power).and_then(power_state);
            let humidity_value =
                lookup(humidity).and_then(|value| miot::normalize(Role::Humidity, value.clone()));
            let target = lookup(setpoint).and_then(|value| limits.observe(value));
            let current = match active {
                Some(false) => Some(json!(0)),
                Some(true) => humidity_value
                    .as_ref()
                    .and_then(Value::as_f64)
                    .zip(target.as_ref().and_then(Value::as_f64))
                    .map(|(observed, target)| json!(if observed >= target { 1 } else { 2 })),
                None => None,
            };
            vec![
                new(
                    12,
                    "B0",
                    "uint8",
                    binary_metadata(),
                    active.map(|on| json!(u8::from(on))),
                    Some((power, Encoding::Binary)),
                ),
                new(
                    18,
                    "B3",
                    "uint8",
                    json!({"minValue":0,"maxValue":3,"minStep":1,"valid-values":[0,1,2]}),
                    current,
                    None,
                ),
                new(
                    19,
                    "B4",
                    "uint8",
                    json!({"minValue":0,"maxValue":2,"minStep":1,"valid-values":[1]}),
                    Some(json!(1)),
                    Some((power, Encoding::Fixed(1))),
                ),
                new(
                    20,
                    "10",
                    "float",
                    json!({"minValue":0,"maxValue":100,"minStep":1,"unit":"percentage"}),
                    humidity_value,
                    None,
                ),
                new(
                    21,
                    "CA",
                    "float",
                    json!({"minValue":limits.min,"maxValue":limits.max,"minStep":limits.step,"unit":"percentage"}),
                    target,
                    Some((setpoint, Encoding::Setpoint(*limits))),
                ),
            ]
        }
        ControlGroup::AirConditioner { .. } | ControlGroup::Heater { .. } => {
            let thermostat = group.thermostat().expect("温控配件");
            let Some(target) = target_range(thermostat.limits) else {
                return Vec::new();
            };
            let selected = match lookup(thermostat.power).and_then(power_state) {
                Some(false) => Some(0),
                Some(true) => match thermostat.mode {
                    Some((mode, modes)) => lookup(mode).and_then(|value| modes.display(value)),
                    None => Some(1),
                },
                None => None,
            };
            let modes = thermostat
                .mode
                .map_or_else(|| vec![0, 1], |(_, modes)| modes.valid_values());
            vec![
                new(
                    8,
                    "F",
                    "uint8",
                    json!({"minValue":0,"maxValue":2,"minStep":1,"valid-values":[0,1,2]}),
                    selected.map(|mode| json!(if mode == 3 { 0 } else { mode })),
                    None,
                ),
                new(
                    9,
                    "33",
                    "uint8",
                    json!({"minValue":0,"maxValue":3,"minStep":1,"valid-values":modes}),
                    selected.map(|mode| json!(mode)),
                    None,
                ),
                new(
                    4,
                    "11",
                    "float",
                    json!({"unit":"celsius","minValue":CURRENT_TEMPERATURE_MIN,"maxValue":CURRENT_TEMPERATURE_MAX,"minStep":0.1}),
                    lookup(thermostat.temperature).and_then(current_temperature),
                    None,
                ),
                new(
                    10,
                    "35",
                    "float",
                    json!({"unit":"celsius","minValue":target.min,"maxValue":target.max,"minStep":0.1}),
                    lookup(thermostat.setpoint)
                        .and_then(|value| target_observation(thermostat.limits, target, value)),
                    None,
                ),
                new(
                    11,
                    "36",
                    "uint8",
                    json!({"minValue":0,"maxValue":1,"minStep":1,"valid-values":[0,1]}),
                    Some(json!(units)),
                    None,
                ),
            ]
        }
    }
}

fn binary_metadata() -> Value {
    json!({"minValue":0,"maxValue":1,"minStep":1})
}

fn airer_position(value: &Value, up: u8, down: u8) -> Option<u8> {
    match u8::try_from(value.as_u64()?).ok()? {
        command if command == up => Some(100),
        command if command == down => Some(0),
        _ => None,
    }
}

fn target_observation(native: Setpoint, target: Setpoint, value: &Value) -> Option<Value> {
    let value = native.observe(value)?.as_f64()?;
    Some(json!(value.clamp(target.min, target.max)))
}

pub(super) struct ClimatePlan {
    pub(super) commands: Vec<(Property, Value)>,
    // Each response records how many provider acknowledgements it depends on.
    pub(super) responses: Vec<(u64, usize, Value)>,
}

pub(super) fn climate_plan<'a>(
    group: &ControlGroup,
    writes: &[(u64, &Value)],
    lookup: impl Fn(&Property) -> Option<&'a Value>,
) -> Option<ClimatePlan> {
    let thermostat = group.thermostat()?;
    let (power, temperature, setpoint, limits) = (
        thermostat.power,
        thermostat.temperature,
        thermostat.setpoint,
        thermostat.limits,
    );
    let target_range = target_range(limits)?;
    let (mut requested_mode, mut requested_temp) = (None, None);
    for &(iid, value) in writes {
        match iid {
            HVAC_MODE_IID if requested_mode.is_none() => {
                requested_mode = Some(value.as_u64().filter(|&mode| mode <= 3)? as u8);
            }
            HVAC_TEMP_IID if requested_temp.is_none() => {
                requested_temp = Some(target_range.encode(value)?)
            }
            _ => return None,
        }
    }
    let (mut commands, mut responses) = (Vec::new(), Vec::new());
    if let Some(mut requested) = requested_mode {
        let powered = lookup(power).and_then(power_state);
        if requested == 0 {
            if powered != Some(false) {
                commands.push((power.clone(), json!(false)));
            }
        } else if let Some((mode, modes)) = thermostat.mode {
            if requested == 3 && modes.to_miot(requested).is_none() {
                // Siri can request Auto on a device whose mode picker omits it.
                let prefer_cooling = requested_temp
                    .as_ref()
                    .and_then(Value::as_f64)
                    .zip(lookup(temperature).and_then(Value::as_f64))
                    .is_some_and(|(target, current)| target < current);
                let order = if prefer_cooling { [2, 1] } else { [1, 2] };
                requested = order
                    .into_iter()
                    .find(|&mode| modes.to_miot(mode).is_some())?;
            }
            let provider_mode = modes.to_miot(requested)?;
            let observed = lookup(mode).and_then(|value| modes.display(value));
            // Home can echo the mode while viewing or adjusting the temperature.
            if powered != Some(true) || observed != Some(requested) {
                if powered != Some(true) {
                    commands.push((power.clone(), json!(true)));
                }
                commands.push((mode.clone(), provider_mode));
                if requested_temp.is_none()
                    && matches!(requested, 1 | 2)
                    && let Some(value) = lookup(setpoint).and_then(|value| limits.encode(value))
                {
                    commands.push((setpoint.clone(), value));
                }
            }
        } else if matches!(requested, 1 | 3) {
            requested = 1;
            if powered != Some(true) {
                commands.push((power.clone(), json!(true)));
            }
        } else {
            return None;
        }
        responses.push((HVAC_MODE_IID, commands.len(), json!(requested)));
    }
    if let Some(target) = requested_temp {
        commands.push((setpoint.clone(), target.clone()));
        responses.push((HVAC_TEMP_IID, commands.len(), target));
    }
    Some(ClimatePlan {
        commands,
        responses,
    })
}

fn power_state(value: &Value) -> Option<bool> {
    miot::normalize(Role::Power, value.clone()).and_then(|value| value.as_bool())
}

fn position(value: &Value) -> Option<Value> {
    value
        .as_u64()
        .filter(|&value| value <= 100)
        .map(|value| json!(value))
}
