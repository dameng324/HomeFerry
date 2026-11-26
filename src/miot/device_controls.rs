use serde::Serialize;
use serde_json::Value;
use url::Url;

use super::{
    LightLevel, Role, Service, Spec, SpecProperty,
    controls::{Setpoint, field},
    name, spec_body, valid_urn,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ControlKind {
    Switch,
    Light,
    AirConditioner,
    Airer,
    BathHeater,
}

impl ControlKind {
    pub(crate) fn from_urn(urn: &str) -> Option<Self> {
        if !valid_urn(urn) {
            return None;
        }
        match super::controls::compound_kind(urn) {
            Some("airer") => return Some(Self::Airer),
            Some("bath-heater") => return Some(Self::BathHeater),
            _ => (),
        }
        match name(urn, "device")? {
            "switch" => Some(Self::Switch),
            "light" => Some(Self::Light),
            "air-conditioner" => Some(Self::AirConditioner),
            _ => None,
        }
    }

    fn service(self) -> &'static str {
        match self {
            Self::Switch => "switch",
            Self::Light | Self::Airer | Self::BathHeater => "light",
            Self::AirConditioner => "air-conditioner",
        }
    }
}

#[derive(Clone)]
pub(crate) struct ControlChannel {
    pub(crate) siid: u16,
    pub(crate) power: u16,
    pub(crate) label: Option<u16>,
    pub(crate) mode: Option<ControlMode>,
    pub(crate) brightness: Option<LevelProperty>,
    pub(crate) color_temperature: Option<LevelProperty>,
    pub(crate) climate: Option<ClimateControls>,
    pub(crate) lift: Option<(super::Property, [u8; 3])>,
}

#[derive(Clone)]
pub(crate) struct ClimateControls {
    pub(crate) target: Option<(u16, Setpoint, bool)>,
    pub(crate) temperature: Option<(u16, u16)>,
    pub(crate) humidity: Option<(u16, u16)>,
    pub(crate) fan: Option<(u16, ControlMode)>,
    pub(crate) vertical_swing: Option<SwingProperty>,
    pub(crate) horizontal_swing: Option<SwingProperty>,
}

#[derive(Clone, Copy)]
pub(crate) struct SwingProperty {
    pub(crate) address: (u16, u16),
    pub(crate) writable: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct LevelProperty {
    pub(crate) piid: u16,
    pub(crate) level: LightLevel,
    pub(crate) writable: bool,
}

#[derive(Clone, Serialize)]
pub(crate) struct ControlMode {
    #[serde(skip)]
    pub(crate) piid: u16,
    pub(crate) writable: bool,
    pub(crate) choices: Vec<ModeChoice>,
}

#[derive(Clone, Serialize)]
pub(crate) struct ModeChoice {
    pub(crate) value: u8,
    name: String,
}

pub(crate) async fn control_channels(
    client: &reqwest::Client,
    endpoint: &Url,
    urn: &str,
) -> Result<Vec<ControlChannel>, ()> {
    let Some(kind) = ControlKind::from_urn(urn) else {
        return Ok(Vec::new());
    };
    let body = spec_body(client, endpoint, urn).await?;
    let spec: Spec = serde_json::from_slice(&body).map_err(|_| ())?;
    if spec.urn != urn {
        return Err(());
    }
    let mut channels = Vec::new();
    let mut service_ids = std::collections::BTreeSet::new();
    for service in &spec.services {
        if service.iid == 0 || !service_ids.insert(service.iid) {
            return Err(());
        }
        let service_name = name(&service.urn, "service");
        if service_name != Some(kind.service())
            && !(kind == ControlKind::Airer && service_name == Some("airer"))
            && !(kind == ControlKind::AirConditioner
                && matches!(
                    service_name,
                    Some("fan-control" | "environment" | "temperature-sensor" | "humidity-sensor")
                ))
        {
            continue;
        }
        let mut property_ids = std::collections::BTreeSet::new();
        if service
            .properties
            .iter()
            .any(|p| p.iid == 0 || !property_ids.insert(p.iid))
        {
            return Err(());
        }
    }
    for service in &spec.services {
        if name(&service.urn, "service") != Some(kind.service()) {
            continue;
        }
        let find = |property| field(service, property, false);
        let Some(on) = find("on").filter(|prop| prop.format == "bool" && has_access(prop, "write"))
        else {
            continue;
        };
        let light_level = |property, role| {
            if kind.service() != "light" {
                return None;
            }
            let property = find(property)?;
            Some(LevelProperty {
                piid: property.iid,
                level: LightLevel::parse(property, role)?,
                writable: has_access(property, "write"),
            })
        };
        let control_mode = find("mode").and_then(mode).and_then(|mut mode| {
            if kind == ControlKind::AirConditioner {
                mode.choices
                    .retain(|choice| !choice.name.eq_ignore_ascii_case("off"));
            }
            (!mode.choices.is_empty()).then_some(mode)
        });
        channels.push(ControlChannel {
            siid: service.iid,
            power: on.iid,
            label: find("name")
                .filter(|prop| prop.format == "string")
                .map(|prop| prop.iid),
            mode: control_mode,
            brightness: light_level("brightness", Role::Brightness),
            color_temperature: light_level("color-temperature", Role::ColorTemperature),
            climate: (kind == ControlKind::AirConditioner)
                .then(|| climate_controls(service, &spec)),
            lift: None,
        });
    }
    channels.sort_by_key(|channel| channel.siid);
    if let Some(channel) = channels.first_mut()
        && let Some(super::ControlGroup::Airer { motor, commands }) = super::controls::airer(&spec)
    {
        channel.lift = Some((motor, commands));
    }
    Ok(channels)
}

fn climate_controls(service: &Service, spec: &Spec) -> ClimateControls {
    let mut fans = spec
        .services
        .iter()
        .filter(|service| name(&service.urn, "service") == Some("fan-control"));
    let fan_service = fans.next().filter(|_| fans.next().is_none());
    let on_main_or_fan = |label| {
        field(service, label, false)
            .map(|property| (service.iid, property))
            .or_else(|| {
                let fan = fan_service?;
                Some((fan.iid, field(fan, label, false)?))
            })
    };
    let swing = |label| {
        let (siid, property) = on_main_or_fan(label)?;
        (property.format == "bool").then(|| SwingProperty {
            address: (siid, property.iid),
            writable: has_access(property, "write"),
        })
    };
    let ambient = |label, unit, sensor| {
        spec.services
            .iter()
            .filter(|service| {
                name(&service.urn, "service")
                    .is_some_and(|name| name == "environment" || name == sensor)
            })
            .filter_map(|service| {
                let property = field(service, label, false)?;
                let numeric = matches!(
                    property.format.as_str(),
                    "float"
                        | "double"
                        | "uint8"
                        | "uint16"
                        | "uint32"
                        | "uint64"
                        | "int8"
                        | "int16"
                        | "int32"
                        | "int64"
                );
                (numeric && property.unit.as_deref() == Some(unit))
                    .then_some((service.iid, property.iid))
            })
            .min()
    };
    ClimateControls {
        target: field(service, "target-temperature", false).and_then(|property| {
            Some((
                property.iid,
                Setpoint::from_property(property)?,
                has_access(property, "write"),
            ))
        }),
        temperature: ambient("temperature", "celsius", "temperature-sensor"),
        humidity: ambient("relative-humidity", "percentage", "humidity-sensor"),
        fan: on_main_or_fan("fan-level").and_then(|(siid, property)| Some((siid, mode(property)?))),
        vertical_swing: swing("vertical-swing"),
        horizontal_swing: swing("horizontal-swing"),
    }
}

fn has_access(property: &SpecProperty, access: &str) -> bool {
    property.access.iter().any(|value| value == access)
}

fn mode(property: &SpecProperty) -> Option<ControlMode> {
    if !matches!(
        property.format.as_str(),
        "uint8" | "uint16" | "uint32" | "int8" | "int16" | "int32"
    ) {
        return None;
    }
    let values = property.values.as_ref()?.as_array()?;
    if values.is_empty() || values.len() > 32 {
        return None;
    }
    let mut seen = std::collections::BTreeSet::new();
    let choices = values
        .iter()
        .map(|entry| {
            let value = u8::try_from(entry.get("value")?.as_u64()?).ok()?;
            let name = entry.get("description").and_then(Value::as_str)?.trim();
            if !seen.insert(value)
                || name.is_empty()
                || name.len() > 120
                || name.chars().any(char::is_control)
            {
                return None;
            }
            Some(ModeChoice {
                value,
                name: name.into(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(ControlMode {
        piid: property.iid,
        writable: has_access(property, "write"),
        choices,
    })
}
