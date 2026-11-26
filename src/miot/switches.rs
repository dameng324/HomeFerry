use serde::Serialize;
use serde_json::Value;
use url::Url;

use super::{Spec, SpecProperty, name, spec_body, valid_urn};

#[derive(Clone)]
pub(crate) struct SwitchChannel {
    pub(crate) siid: u16,
    pub(crate) power: u16,
    pub(crate) label: Option<u16>,
    pub(crate) mode: Option<SwitchMode>,
}

#[derive(Clone, Serialize)]
pub(crate) struct SwitchMode {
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

pub(crate) fn is_switch(urn: &str) -> bool {
    valid_urn(urn) && name(urn, "device") == Some("switch")
}

pub(crate) async fn switch_channels(
    client: &reqwest::Client,
    endpoint: &Url,
    urn: &str,
) -> Result<Vec<SwitchChannel>, ()> {
    if !is_switch(urn) {
        return Ok(Vec::new());
    }
    let body = spec_body(client, endpoint, urn).await?;
    let spec: Spec = serde_json::from_slice(&body).map_err(|_| ())?;
    if spec.urn != urn {
        return Err(());
    }
    let mut channels = Vec::new();
    let mut service_ids = std::collections::BTreeSet::new();
    for service in spec.services {
        if service.iid == 0 || !service_ids.insert(service.iid) {
            return Err(());
        }
        if name(&service.urn, "service") != Some("switch") {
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
        let find = |property| {
            let mut matches = service
                .properties
                .iter()
                .filter(|p| name(&p.urn, "property") == Some(property));
            matches
                .next()
                .filter(|_| matches.next().is_none())
                .filter(|p| has_access(p, "read"))
        };
        let Some(on) = find("on").filter(|prop| prop.format == "bool" && has_access(prop, "write"))
        else {
            continue;
        };
        channels.push(SwitchChannel {
            siid: service.iid,
            power: on.iid,
            label: find("name")
                .filter(|prop| prop.format == "string")
                .map(|prop| prop.iid),
            mode: find("mode").and_then(mode),
        });
    }
    channels.sort_by_key(|channel| channel.siid);
    Ok(channels)
}

fn has_access(property: &SpecProperty, access: &str) -> bool {
    property.access.iter().any(|value| value == access)
}

fn mode(property: &SpecProperty) -> Option<SwitchMode> {
    if !matches!(
        property.format.as_str(),
        "uint8" | "uint16" | "uint32" | "int16" | "int32"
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
    Some(SwitchMode {
        piid: property.iid,
        writable: has_access(property, "write"),
        choices,
    })
}
