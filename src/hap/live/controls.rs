#[cfg(test)]
mod tests;

use serde_json::{Value, json};

use crate::miot::{self, ControlGroup, Property, Role};

pub(super) const SERVICE_IID: u64 = 2_000_000;
pub(in crate::hap) const HVAC_MODE_IID: u64 = SERVICE_IID + 9;
pub(in crate::hap) const HVAC_TEMP_IID: u64 = SERVICE_IID + 10;
pub(in crate::hap) const HVAC_UNITS_IID: u64 = SERVICE_IID + 11;

#[derive(Clone)]
pub(in crate::hap) enum Encoding {
    Scalar(Role),
    LightLevel(miot::LightLevel),
    Position,
}

impl Encoding {
    pub(in crate::hap) fn observed(&self, value: &Value) -> Option<Value> {
        match self {
            Self::Scalar(role) => miot::normalize(*role, value.clone()),
            Self::LightLevel(level) => level.observe(value),
            _ => None,
        }
    }

    pub(in crate::hap) fn encode(&self, value: &Value) -> Option<Value> {
        match self {
            Self::Scalar(role) => miot::normalize(*role, value.clone()),
            Self::LightLevel(level) => level.encode(value),
            Self::Position => position(value),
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
        let mut data = json!({"iid":self.iid,"type":self.ty,"format":self.format,"perms":if writable { vec!["pr","pw","ev"] } else { vec!["pr","ev"] }});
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
        ControlGroup::Curtain { .. } => "8C",
        ControlGroup::AirConditioner { .. } => "4A",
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
        ControlGroup::AirConditioner {
            power,
            mode,
            temperature,
            setpoint,
            modes,
            limits,
            ..
        } => {
            let selected = match lookup(power).and_then(power_state) {
                Some(false) => Some(0),
                Some(true) => lookup(mode).and_then(|value| modes.display(value)),
                None => None,
            };
            vec![
                new(
                    8,
                    "F",
                    "uint8",
                    json!({"valid-values":[0,1,2]}),
                    selected.map(|mode| json!(if mode == 3 { 0 } else { mode })),
                    None,
                ),
                new(
                    9,
                    "33",
                    "uint8",
                    json!({"valid-values":modes.valid_values()}),
                    selected.map(|mode| json!(mode)),
                    None,
                ),
                new(
                    4,
                    "11",
                    "float",
                    json!({"unit":"celsius","minValue":-100,"maxValue":100,"minStep":0.1}),
                    lookup(temperature)
                        .and_then(|value| miot::normalize(Role::Temperature, value.clone())),
                    None,
                ),
                new(
                    10,
                    "35",
                    "float",
                    json!({"unit":"celsius","minValue":limits.min,"maxValue":limits.max,"minStep":0.1}),
                    lookup(setpoint).and_then(|value| limits.observe(value)),
                    None,
                ),
                new(
                    11,
                    "36",
                    "uint8",
                    json!({"valid-values":[0,1]}),
                    Some(json!(units)),
                    None,
                ),
            ]
        }
    }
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
    let ControlGroup::AirConditioner {
        power,
        mode,
        temperature,
        setpoint,
        modes,
        limits,
    } = group
    else {
        return None;
    };
    let (mut requested_mode, mut requested_temp) = (None, None);
    for &(iid, value) in writes {
        match iid {
            HVAC_MODE_IID if requested_mode.is_none() => {
                requested_mode = Some(value.as_u64().filter(|&mode| mode <= 3)? as u8);
            }
            HVAC_TEMP_IID if requested_temp.is_none() => {
                requested_temp = Some(limits.encode(value)?)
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
        } else {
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
