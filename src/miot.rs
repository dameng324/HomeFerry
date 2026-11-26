use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

mod controls;
mod device_controls;
mod light;
pub(crate) use controls::ControlGroup;
pub(crate) use device_controls::{
    ControlChannel, ControlKind, ControlMode, LevelProperty, SwingProperty, control_channels,
};
pub(crate) use light::LightLevel;

pub(crate) const MAX_SELECTION: usize = 24;
pub(crate) const SPEC_URL: &str = "https://miot-spec.org/miot-spec-v2/instance";

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
pub(crate) struct Property {
    pub(crate) did: String,
    pub(crate) siid: u16,
    pub(crate) piid: u16,
}

#[derive(Deserialize)]
pub(crate) struct ResultRow {
    #[serde(flatten)]
    pub(crate) key: Property,
    pub(crate) code: i32,
    pub(crate) value: Option<Value>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub(crate) enum Kind {
    Switch,
    Outlet,
    Light,
    Temperature,
    Humidity,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub(crate) enum Role {
    Power,
    Temperature,
    Humidity,
    Brightness,
    ColorTemperature,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct Capability {
    pub(crate) kind: Kind,
    pub(crate) role: Role,
    pub(crate) property: Property,
    pub(crate) writable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) level: Option<LightLevel>,
}

impl Capability {
    pub(crate) fn observe(&self, value: Value) -> Option<Value> {
        match self.level {
            Some(level) => level.observe(&value),
            None => normalize(self.role, value),
        }
    }
}

#[derive(Clone)]
pub(crate) struct Device {
    pub(crate) key: String,
    pub(crate) name: String,
    pub(crate) urn: String,
    pub(crate) switch_channel: Option<u16>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Mapped {
    pub(crate) name: String,
    pub(crate) key: String,
    pub(crate) urn: String,
    pub(crate) capabilities: Vec<Capability>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) controls: Option<ControlGroup>,
}

#[derive(Clone, Default)]
pub(crate) struct Profile {
    pub(crate) capabilities: Vec<Capability>,
    pub(crate) controls: Option<ControlGroup>,
}

impl Profile {
    pub(crate) fn attach(&mut self, did: &str) {
        for cap in &mut self.capabilities {
            cap.property.did = did.into();
        }
        if let Some(controls) = &mut self.controls {
            controls.attach(did);
        }
    }
}

#[derive(Deserialize)]
struct Spec {
    #[serde(rename = "type")]
    urn: String,
    services: Vec<Service>,
}
#[derive(Deserialize)]
struct Service {
    iid: u16,
    #[serde(rename = "type")]
    urn: String,
    #[serde(default)]
    properties: Vec<SpecProperty>,
}
#[derive(Deserialize)]
struct SpecProperty {
    iid: u16,
    #[serde(rename = "type")]
    urn: String,
    format: String,
    access: Vec<String>,
    unit: Option<String>,
    #[serde(rename = "value-range")]
    range: Option<Value>,
    #[serde(rename = "value-list")]
    values: Option<Value>,
}

pub(crate) fn valid_urn(urn: &str) -> bool {
    urn.len() <= 256
        && urn.starts_with("urn:miot-spec-v2:device:")
        && urn
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".:-_".contains(&b))
}

pub(crate) async fn spec(
    client: &reqwest::Client,
    endpoint: &Url,
    urn: &str,
) -> Result<Profile, ()> {
    parse(&spec_body(client, endpoint, urn).await?, urn)
}

async fn spec_body(client: &reqwest::Client, endpoint: &Url, urn: &str) -> Result<Vec<u8>, ()> {
    if !valid_urn(urn) {
        return Err(());
    }
    let mut response = client
        .get(endpoint.clone())
        .query(&[("type", urn)])
        .send()
        .await
        .map_err(|_| ())?
        .error_for_status()
        .map_err(|_| ())?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| ())? {
        if body.len() + chunk.len() > 256 * 1024 {
            return Err(());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

fn parse(body: &[u8], urn: &str) -> Result<Profile, ()> {
    let spec: Spec = serde_json::from_slice(body).map_err(|_| ())?;
    if spec.urn != urn || !valid_urn(urn) {
        return Err(());
    }
    let power = match name(urn, "device") {
        Some("light") => Some(Kind::Light),
        Some("outlet" | "power-strip") => Some(Kind::Outlet),
        Some("switch") => Some(Kind::Switch),
        _ => None,
    };
    let mut mapped = Vec::new();
    let mut services = std::collections::BTreeSet::new();
    for service in &spec.services {
        if service.iid == 0 || !services.insert(service.iid) {
            return Err(());
        }
        let svc = name(&service.urn, "service");
        let mut props = std::collections::BTreeSet::new();
        let mut roles = std::collections::BTreeSet::new();
        let has_light_power = power == Some(Kind::Light)
            && svc == Some("light")
            && service.properties.iter().any(|property| {
                name(&property.urn, "property") == Some("on")
                    && property.format == "bool"
                    && property.access.iter().any(|access| access == "read")
                    && property.access.iter().any(|access| access == "write")
            });
        for prop in &service.properties {
            if prop.iid == 0 || !props.insert(prop.iid) {
                return Err(());
            }
            if !prop.access.iter().any(|item| item == "read") {
                continue;
            }
            let writable = prop.access.iter().any(|item| item == "write");
            let numeric = matches!(
                prop.format.as_str(),
                "float"
                    | "double"
                    | "int8"
                    | "int16"
                    | "int32"
                    | "uint8"
                    | "uint16"
                    | "uint32"
                    | "int64"
                    | "uint64"
            );
            let (kind, role, writable) = match (svc, name(&prop.urn, "property"), power) {
                (Some("light"), Some("brightness"), _) if has_light_power && writable => {
                    (Kind::Light, Role::Brightness, true)
                }
                (Some("light"), Some("color-temperature"), _) if has_light_power && writable => {
                    (Kind::Light, Role::ColorTemperature, true)
                }
                (Some("light"), Some("on"), Some(Kind::Light))
                    if prop.format == "bool" && writable =>
                {
                    (Kind::Light, Role::Power, true)
                }
                (Some("outlet"), Some("on"), Some(Kind::Outlet))
                    if prop.format == "bool" && writable =>
                {
                    (Kind::Outlet, Role::Power, true)
                }
                (Some("switch"), Some("on"), Some(Kind::Switch))
                    if prop.format == "bool" && writable =>
                {
                    (Kind::Switch, Role::Power, true)
                }
                (Some("environment" | "temperature-sensor"), Some("temperature"), _)
                    if numeric && prop.unit.as_deref() == Some("celsius") =>
                {
                    (Kind::Temperature, Role::Temperature, false)
                }
                (Some("environment" | "humidity-sensor"), Some("relative-humidity"), _)
                    if numeric && prop.unit.as_deref() == Some("percentage") =>
                {
                    (Kind::Humidity, Role::Humidity, false)
                }
                _ => continue,
            };
            let level = if matches!(role, Role::Brightness | Role::ColorTemperature) {
                let Some(level) = LightLevel::parse(prop, role) else {
                    continue;
                };
                Some(level)
            } else {
                None
            };
            if !roles.insert(role) {
                return Err(());
            }
            mapped.push(Capability {
                kind,
                role,
                property: Property {
                    did: String::new(),
                    siid: service.iid,
                    piid: prop.iid,
                },
                writable,
                level,
            });
            if mapped.len() > 12 {
                return Err(());
            }
        }
    }
    mapped.sort_by_key(|cap| (cap.property.siid, cap.property.piid));
    Ok(Profile {
        controls: controls::resolve(&spec, &mapped),
        capabilities: mapped,
    })
}

fn name<'a>(urn: &'a str, category: &str) -> Option<&'a str> {
    let mut parts = urn.strip_prefix("urn:miot-spec-v2:")?.split(':');
    if parts.next()? != category {
        return None;
    }
    parts.next()
}

pub(crate) fn normalize(role: Role, value: Value) -> Option<Value> {
    match role {
        Role::Power => value
            .as_bool()
            .or_else(|| match value.as_u64() {
                Some(0) => Some(false),
                Some(1) => Some(true),
                _ => None,
            })
            .map(Value::Bool),
        Role::Temperature => value
            .as_f64()
            .filter(|n| (-100.0..=100.0).contains(n))
            .map(|n| serde_json::json!(n)),
        Role::Brightness | Role::ColorTemperature => None,
        Role::Humidity => value
            .as_f64()
            .filter(|n| (0.0..=100.0).contains(n))
            .map(|n| serde_json::json!(n)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn recognizes_five_roles_and_checks_access_format_and_units() {
        for kind in ["switch", "outlet", "light"] {
            let urn = format!("urn:miot-spec-v2:device:{kind}:0:example:1");
            let body = json!({"type":urn,"services":[{"type":format!("urn:miot-spec-v2:service:{kind}:0"),"iid":2,"properties":[{"type":"urn:miot-spec-v2:property:on:0","iid":1,"format":"bool","access":["read","write"]}]}]});
            assert_eq!(
                parse(body.to_string().as_bytes(), &urn)
                    .unwrap()
                    .capabilities[0]
                    .role,
                Role::Power
            );
            let mut bad = body;
            bad["services"][0]["properties"][0]["access"] = json!(["read"]);
            assert!(
                parse(bad.to_string().as_bytes(), &urn)
                    .unwrap()
                    .capabilities
                    .is_empty()
            );
        }
        let urn = "urn:miot-spec-v2:device:sensor:0:example:1";
        let mut body = json!({"type":urn,"services":[{"type":"urn:miot-spec-v2:service:environment:0","iid":2,"properties":[
            {"type":"urn:miot-spec-v2:property:temperature:0","iid":1,"format":"float","unit":"celsius","access":["read"]},
            {"type":"urn:miot-spec-v2:property:relative-humidity:0","iid":2,"format":"uint8","unit":"percentage","access":["read"]}]}]});
        let roles = parse(body.to_string().as_bytes(), urn)
            .unwrap()
            .capabilities
            .into_iter()
            .map(|cap| cap.role)
            .collect::<Vec<_>>();
        assert_eq!(roles, [Role::Temperature, Role::Humidity]);
        body["services"][0]["properties"][0]["unit"] = json!("fahrenheit");
        assert_eq!(
            parse(body.to_string().as_bytes(), urn)
                .unwrap()
                .capabilities
                .len(),
            1
        );
        assert_eq!(normalize(Role::Humidity, json!(125)), None);
    }
}
