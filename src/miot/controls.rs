use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Capability, M2, P8, Property, Role, Service, Spec, SpecProperty, name};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) enum ControlGroup {
    Curtain {
        position: Property,
        target: Property,
        movement: Property,
        movement_codes: [u8; 3],
    },
    Airer {
        motor: Property,
        commands: [u8; 3],
    },
    AirConditioner {
        power: Property,
        mode: Property,
        temperature: Property,
        setpoint: Property,
        modes: Mode,
        limits: Setpoint,
    },
    Heater {
        power: Property,
        temperature: Property,
        setpoint: Property,
        limits: Setpoint,
    },
    Humidifier {
        power: Property,
        humidity: Property,
        setpoint: Property,
        limits: Setpoint,
    },
    Fan {
        power: Property,
        speed: Property,
        swing: Property,
        levels: [u8; 3],
    },
    Purifier {
        power: Property,
        mode: Property,
        modes: [u8; 3],
    },
}

impl ControlGroup {
    pub(crate) fn thermostat(&self) -> Option<Thermostat<'_>> {
        match self {
            Self::AirConditioner {
                power,
                mode,
                temperature,
                setpoint,
                modes,
                limits,
            } => Some(Thermostat {
                power,
                mode: Some((mode, *modes)),
                temperature,
                setpoint,
                limits: *limits,
            }),
            Self::Heater {
                power,
                temperature,
                setpoint,
                limits,
            } => Some(Thermostat {
                power,
                mode: None,
                temperature,
                setpoint,
                limits: *limits,
            }),
            _ => None,
        }
    }

    pub(crate) fn properties(&self) -> Vec<&Property> {
        match self {
            Self::Curtain {
                position,
                target,
                movement,
                ..
            } => vec![position, target, movement],
            Self::AirConditioner {
                power,
                mode,
                temperature,
                setpoint,
                ..
            } => vec![power, mode, temperature, setpoint],
            Self::Heater {
                power,
                temperature,
                setpoint,
                ..
            } => vec![power, temperature, setpoint],
            Self::Humidifier {
                power,
                humidity,
                setpoint,
                ..
            } => vec![power, humidity, setpoint],
            Self::Fan {
                power,
                speed,
                swing,
                ..
            } => vec![power, speed, swing],
            Self::Purifier { power, mode, .. } => vec![power, mode],
            Self::Airer { .. } => Vec::new(),
        }
    }

    pub(crate) fn tracks(&self, property: &Property) -> bool {
        match self {
            Self::Airer { motor, .. } => motor == property,
            _ => self.properties().contains(&property),
        }
    }

    pub(super) fn attach(&mut self, did: &str) {
        let properties = match self {
            Self::Curtain {
                position,
                target,
                movement,
                ..
            } => vec![position, target, movement],
            Self::AirConditioner {
                power,
                mode,
                temperature,
                setpoint,
                ..
            } => vec![power, mode, temperature, setpoint],
            Self::Heater {
                power,
                temperature,
                setpoint,
                ..
            } => vec![power, temperature, setpoint],
            Self::Humidifier {
                power,
                humidity,
                setpoint,
                ..
            } => vec![power, humidity, setpoint],
            Self::Fan {
                power,
                speed,
                swing,
                ..
            } => vec![power, speed, swing],
            Self::Purifier { power, mode, .. } => vec![power, mode],
            Self::Airer { motor, .. } => vec![motor],
        };
        for property in properties {
            property.did = did.into();
        }
    }
}

pub(crate) struct Thermostat<'a> {
    pub(crate) power: &'a Property,
    pub(crate) mode: Option<(&'a Property, Mode)>,
    pub(crate) temperature: &'a Property,
    pub(crate) setpoint: &'a Property,
    pub(crate) limits: Setpoint,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) struct Mode {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auto: Option<u8>,
    heat: Option<u8>,
    cool: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dry: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fan: Option<u8>,
}

impl Mode {
    pub(crate) fn display(self, value: &Value) -> Option<u8> {
        let code = u8::try_from(value.as_u64()?).ok()?;
        if self.heat == Some(code) {
            Some(1)
        } else if [self.cool, self.dry, self.fan].contains(&Some(code)) {
            Some(2)
        } else if self.auto == Some(code) {
            Some(3)
        } else {
            None
        }
    }

    pub(crate) fn to_miot(self, mode: u8) -> Option<Value> {
        match mode {
            1 => self.heat,
            2 => self.cool.or(self.fan).or(self.dry),
            3 => self.auto,
            _ => None,
        }
        .map(|code| json!(code))
    }

    pub(crate) fn valid_values(self) -> Vec<u8> {
        (0..=3)
            .filter(|&mode| mode == 0 || self.to_miot(mode).is_some())
            .collect()
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) struct Setpoint {
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) step: f64,
    integer: bool,
}

impl Setpoint {
    pub(super) fn from_property(property: &SpecProperty) -> Option<Self> {
        Self::from_unit(property, "celsius")
    }

    fn from_unit(property: &SpecProperty, unit: &str) -> Option<Self> {
        if property.unit.as_deref() != Some(unit) {
            return None;
        }
        let integer = integer(property);
        if !integer && !matches!(property.format.as_str(), "float" | "double") {
            return None;
        }
        let [min, max, step] = range(property)?;
        let span = max - min;
        if min < -273.15
            || !span.is_finite()
            || step <= 0.0
            || step > span
            || min + step <= min
            || max - step >= max
            || span / step > (1_u64 << 53) as f64 - 1.0
            || (integer && [min, max, step].iter().any(|v| v.fract() != 0.0))
        {
            return None;
        }
        Some(Self {
            min,
            max,
            step,
            integer,
        })
    }

    pub(crate) fn clipped(self, min: f64, max: f64) -> Option<Self> {
        let min = self.min.max(min);
        let max = self.max.min(max);
        if min > max {
            return None;
        }
        let first = ((min - self.min) / self.step - 1e-8).ceil();
        let last = ((max - self.min) / self.step + 1e-8).floor();
        (first < last).then(|| Self {
            min: (self.min + first * self.step).clamp(min, max),
            max: (self.min + last * self.step).clamp(min, max),
            ..self
        })
    }

    pub(crate) fn observe(self, value: &Value) -> Option<Value> {
        let value = value.as_f64()?;
        (self.min..=self.max).contains(&value).then(|| json!(value))
    }

    pub(crate) fn encode(self, value: &Value) -> Option<Value> {
        let value = self.observe(value)?.as_f64()?;
        let last_step = ((self.max - self.min) / self.step + 1e-6).floor();
        let steps = ((value - self.min) / self.step).round().min(last_step);
        let value = (self.min + steps * self.step).min(self.max);
        Some(if self.integer {
            json!(value.round() as i64)
        } else {
            json!(value)
        })
    }
}

pub(super) fn compound_kind(urn: &str) -> Option<&'static str> {
    match urn {
        "urn:miot-spec-v2:device:airer:0000A00D:mrbond-m1super:1" => Some("airer"),
        "urn:miot-spec-v2:device:bath-heater:0000A028:viomi-v1:1" => Some("bath-heater"),
        _ => None,
    }
}

const AIRER_COMMANDS: [&str; 3] = ["Up", "Down", "Pause"];

pub(super) fn airer(spec: &Spec) -> Option<ControlGroup> {
    if compound_kind(&spec.urn) != Some("airer") {
        return None;
    }
    let mut services = spec
        .services
        .iter()
        .filter(|service| name(&service.urn, "service") == Some("airer"));
    let service = services.next()?;
    if services.next().is_some() {
        return None;
    }
    let mut motors = service
        .properties
        .iter()
        .filter(|property| name(&property.urn, "property") == Some("motor-control"));
    let motor = motors.next()?;
    if motors.next().is_some() || !motor.access.iter().any(|access| access == "write") {
        return None;
    }
    let [up, down, pause] = codes(motor, AIRER_COMMANDS)?;
    Some(ControlGroup::Airer {
        motor: key(service, motor),
        commands: [up?, down?, pause?],
    })
}

pub(super) fn resolve(spec: &Spec, capabilities: &[Capability]) -> Option<ControlGroup> {
    if compound_kind(&spec.urn) == Some("airer") {
        return airer(spec);
    }
    let device = name(&spec.urn, "device")?;
    let mut services = spec
        .services
        .iter()
        .filter(|service| name(&service.urn, "service") == Some(device));
    let service = services.next()?;
    if services.next().is_some() {
        return None;
    }
    match device {
        "curtain" => curtain(service),
        "air-conditioner" => air_conditioner(service, capabilities),
        "heater" => {
            let target = field(service, "target-temperature", true)?;
            Some(ControlGroup::Heater {
                power: boolean_field(service, "on")?,
                temperature: unique_reading(capabilities, Role::Temperature)?,
                setpoint: key(service, target),
                limits: Setpoint::from_property(target)?,
            })
        }
        "humidifier" => {
            let target = field(service, "target-humidity", true)?;
            Some(ControlGroup::Humidifier {
                power: boolean_field(service, "on")?,
                humidity: unique_reading(capabilities, Role::Humidity)?,
                setpoint: key(service, target),
                limits: Setpoint::from_unit(target, "percentage")?.clipped(0.0, 100.0)?,
            })
        }
        "fan" if spec.urn == P8 => {
            let speed = field(service, "fan-level", true)?;
            let [low, medium, high] = codes(speed, ["Level1", "Level2", "Level3"])?;
            Some(ControlGroup::Fan {
                power: boolean_field(service, "on")?,
                speed: key(service, speed),
                swing: boolean_field(service, "horizontal-swing")?,
                levels: [low?, medium?, high?],
            })
        }
        "air-purifier" if spec.urn == M2 => {
            let mode = field(service, "mode", true)?;
            let [favorite, auto, sleep] = codes(mode, ["Favorite", "Auto", "Sleep"])?;
            Some(ControlGroup::Purifier {
                power: boolean_field(service, "on")?,
                mode: key(service, mode),
                modes: [favorite?, auto?, sleep?],
            })
        }
        _ => None,
    }
}

fn unique_reading(capabilities: &[Capability], role: Role) -> Option<Property> {
    let mut readings = capabilities.iter().filter(|cap| cap.role == role);
    let property = readings.next()?.property.clone();
    readings.next().is_none().then_some(property)
}

fn curtain(service: &Service) -> Option<ControlGroup> {
    let position = field(service, "current-position", false)?;
    let target = field(service, "target-position", true)?;
    for property in [position, target] {
        if property.unit.as_deref() != Some("percentage")
            || !integer(property)
            || range(property) != Some([0.0, 100.0, 1.0])
        {
            return None;
        }
    }
    let movement = field(service, "status", false)?;
    let [closing, opening, stopped] = codes(movement, ["Closing", "Opening", "Stopped"])?;
    Some(ControlGroup::Curtain {
        position: key(service, position),
        target: key(service, target),
        movement: key(service, movement),
        movement_codes: [closing?, opening?, stopped?],
    })
}

fn air_conditioner(service: &Service, capabilities: &[Capability]) -> Option<ControlGroup> {
    let power = field(service, "on", true)?;
    if power.format != "bool" {
        return None;
    }
    let mode = field(service, "mode", true)?;
    let entries = enum_entries(mode)?;
    let mut modes = Mode {
        auto: None,
        heat: None,
        cool: None,
        dry: None,
        fan: None,
    };
    for (code, label) in entries {
        let slot = match label.to_ascii_lowercase().as_str() {
            "auto" | "automatic" => &mut modes.auto,
            "heat" | "heating" => &mut modes.heat,
            "cool" | "cooling" => &mut modes.cool,
            "dry" | "dehumidify" => &mut modes.dry,
            "fan" | "fan only" => &mut modes.fan,
            _ => continue,
        };
        if slot.replace(code).is_some() {
            return None;
        }
    }
    if modes.valid_values().len() == 1 {
        return None;
    }
    let setpoint = field(service, "target-temperature", true)?;
    let limits = Setpoint::from_property(setpoint)?;
    let temperature = capabilities
        .iter()
        .find(|cap| cap.role == Role::Temperature)?;
    Some(ControlGroup::AirConditioner {
        power: key(service, power),
        mode: key(service, mode),
        temperature: temperature.property.clone(),
        setpoint: key(service, setpoint),
        modes,
        limits,
    })
}

fn boolean_field(service: &Service, label: &str) -> Option<Property> {
    let property = field(service, label, true)?;
    (property.format == "bool").then(|| key(service, property))
}

pub(super) fn field<'a>(
    service: &'a Service,
    label: &str,
    writable: bool,
) -> Option<&'a SpecProperty> {
    let mut matches = service
        .properties
        .iter()
        .filter(|property| name(&property.urn, "property") == Some(label));
    let property = matches.next()?;
    if matches.next().is_some()
        || !property.access.iter().any(|access| access == "read")
        || (writable && !property.access.iter().any(|access| access == "write"))
    {
        return None;
    }
    Some(property)
}

fn key(service: &Service, property: &SpecProperty) -> Property {
    Property {
        did: String::new(),
        siid: service.iid,
        piid: property.iid,
    }
}

fn integer(property: &SpecProperty) -> bool {
    matches!(
        property.format.as_str(),
        "uint8" | "uint16" | "uint32" | "int8" | "int16" | "int32"
    )
}

fn range(property: &SpecProperty) -> Option<[f64; 3]> {
    let values = property.range.as_ref()?.as_array()?;
    let [min, max, step] = values.as_slice() else {
        return None;
    };
    Some([min.as_f64()?, max.as_f64()?, step.as_f64()?])
}

fn enum_entries(property: &SpecProperty) -> Option<Vec<(u8, &str)>> {
    if !integer(property) {
        return None;
    }
    let mut seen = std::collections::BTreeSet::new();
    property
        .values
        .as_ref()?
        .as_array()?
        .iter()
        .map(|entry| {
            let label = entry["description"].as_str()?.trim();
            let code = u8::try_from(entry["value"].as_u64()?).ok()?;
            (seen.insert(code) && !label.is_empty() && !label.chars().any(char::is_control))
                .then_some((code, label))
        })
        .collect()
}

pub(super) fn codes<const N: usize>(
    property: &SpecProperty,
    names: [&str; N],
) -> Option<[Option<u8>; N]> {
    let mut found = [None; N];
    for (code, label) in enum_entries(property)? {
        if let Some(index) = names
            .iter()
            .position(|name| name.eq_ignore_ascii_case(label))
            && found[index].replace(code).is_some()
        {
            return None;
        }
    }
    Some(found)
}
