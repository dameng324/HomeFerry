use std::{collections::BTreeMap, sync::LazyLock};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Property, Spec, SpecProperty};

#[derive(Deserialize)]
struct Registry {
    models: BTreeMap<String, String>,
    profiles: BTreeMap<String, Rules>,
}

#[derive(Deserialize)]
struct Rules {
    fields: BTreeMap<String, Rule>,
    #[serde(default)]
    actions: BTreeMap<String, Rule>,
}

#[derive(Deserialize)]
struct Rule {
    path: String,
    label: String,
    #[serde(default)]
    write: bool,
    #[serde(default)]
    card: bool,
    button: Option<String>,
    namespace: Option<String>,
}

impl Rule {
    fn matches(&self, urn: &str, category: &str, expected: &str) -> bool {
        let mut parts = urn.split(':');
        parts.next() == Some("urn")
            && parts.next() == Some(self.namespace.as_deref().unwrap_or("miot-spec-v2"))
            && parts.next() == Some(category)
            && parts.next() == Some(expected)
    }
}

static REGISTRY: LazyLock<Registry> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../web/src/appliance-models.json"))
        .expect("appliance model registry")
});

pub(crate) fn supports(urn: &str) -> bool {
    REGISTRY.models.contains_key(urn)
}

#[derive(Default)]
pub(crate) struct Appliance {
    pub(crate) fields: BTreeMap<String, Field>,
    pub(crate) commands: BTreeMap<String, Command>,
}

#[derive(Clone, Serialize)]
pub(crate) struct Field {
    #[serde(skip)]
    pub(crate) key: Property,
    pub(crate) label: String,
    pub(crate) writable: bool,
    pub(crate) card: bool,
    pub(crate) unit: Option<String>,
    #[serde(flatten)]
    shape: Shape,
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Shape {
    Boolean,
    Number { range: Option<[f64; 3]> },
    Enum { choices: Vec<Choice> },
}

#[derive(Clone, Serialize)]
struct Choice {
    value: i64,
    label: String,
}

pub(crate) struct Command {
    pub(crate) label: String,
    pub(crate) target: CommandTarget,
}

#[derive(Clone)]
pub(crate) enum CommandTarget {
    Property(Property, Value),
    Action { siid: u16, aiid: u16 },
}

impl Field {
    pub(crate) fn observe(&self, value: &Value) -> Option<Value> {
        match &self.shape {
            Shape::Boolean => super::normalize(super::Role::Power, value.clone()),
            Shape::Number { range } => {
                let number = value.as_f64()?;
                range
                    .is_none_or(|[min, max, _]| (min..=max).contains(&number))
                    .then(|| value.clone())
            }
            Shape::Enum { .. } => value.as_i64().map(Value::from),
        }
    }

    pub(crate) fn encode(&self, value: &Value) -> Option<Value> {
        if !self.writable {
            return None;
        }
        match &self.shape {
            Shape::Boolean => value.as_bool().map(Value::from),
            Shape::Number {
                range: Some([min, max, step]),
            } => {
                let number = value.as_f64()?;
                let offset = (number - min) / step;
                ((*min..=*max).contains(&number) && (offset - offset.round()).abs() < 1e-6)
                    .then(|| value.clone())
            }
            Shape::Enum { choices } => {
                let value = value.as_i64()?;
                choices
                    .iter()
                    .any(|choice| choice.value == value)
                    .then(|| Value::from(value))
            }
            _ => None,
        }
    }
}

pub(super) fn parse(body: &[u8], urn: &str) -> Result<Appliance, ()> {
    let rules = REGISTRY
        .models
        .get(urn)
        .and_then(|profile| REGISTRY.profiles.get(profile))
        .ok_or(())?;
    let spec: Spec = serde_json::from_slice(body).map_err(|_| ())?;
    if spec.urn != urn {
        return Err(());
    }
    let mut profile = Appliance::default();
    for (id, rule) in &rules.fields {
        let Some((siid, service_name, property_name)) = path(&rule.path) else {
            continue;
        };
        let Some(service) = unique(spec.services.iter().filter(|service| service.iid == siid))
            .filter(|service| rule.matches(&service.urn, "service", service_name))
        else {
            continue;
        };
        let Some(property) = unique(
            service
                .properties
                .iter()
                .filter(|property| rule.matches(&property.urn, "property", property_name)),
        )
        .filter(|property| {
            property.iid != 0
                && service
                    .properties
                    .iter()
                    .filter(|item| item.iid == property.iid)
                    .count()
                    == 1
        }) else {
            continue;
        };
        let key = Property {
            did: String::new(),
            siid,
            piid: property.iid,
        };
        let access = |mode: &str| property.access.iter().any(|entry| entry == mode);
        if let Some(button) = &rule.button {
            if access("write")
                && let Some(value) = find_button(property, button)
            {
                profile.commands.insert(
                    id.clone(),
                    Command {
                        label: rule.label.clone(),
                        target: CommandTarget::Property(key, value),
                    },
                );
            }
            continue;
        }
        if !access("read") {
            continue;
        }
        let Some(shape) = shape(property) else {
            continue;
        };
        let writable =
            rule.write && access("write") && !matches!(shape, Shape::Number { range: None });
        profile.fields.insert(
            id.clone(),
            Field {
                key,
                label: rule.label.clone(),
                writable,
                card: rule.card,
                unit: property.unit.clone().filter(|unit| unit != "none"),
                shape,
            },
        );
    }
    for (id, rule) in &rules.actions {
        let Some((siid, service_name, action_name)) = path(&rule.path) else {
            continue;
        };
        let Some(service) = unique(spec.services.iter().filter(|service| service.iid == siid))
            .filter(|service| rule.matches(&service.urn, "service", service_name))
        else {
            continue;
        };
        let Some(action) = unique(
            service
                .actions
                .iter()
                .filter(|action| rule.matches(&action.urn, "action", action_name)),
        )
        .filter(|action| {
            action.iid != 0
                && action.inputs.is_empty()
                && action.outputs.is_empty()
                && service
                    .actions
                    .iter()
                    .filter(|item| item.iid == action.iid)
                    .count()
                    == 1
        }) else {
            continue;
        };
        profile.commands.insert(
            id.clone(),
            Command {
                label: rule.label.clone(),
                target: CommandTarget::Action {
                    siid,
                    aiid: action.iid,
                },
            },
        );
    }
    Ok(profile)
}

fn path(path: &str) -> Option<(u16, &str, &str)> {
    let (siid, path) = path.split_once('/')?;
    let (service, name) = path.split_once('/')?;
    Some((siid.parse().ok()?, service, name))
}

fn unique<T>(mut items: impl Iterator<Item = T>) -> Option<T> {
    let first = items.next()?;
    items.next().is_none().then_some(first)
}

fn shape(property: &SpecProperty) -> Option<Shape> {
    match property.format.as_str() {
        "bool" => Some(Shape::Boolean),
        "float" | "double" => Some(Shape::Number {
            range: bounds(property),
        }),
        "uint8" | "uint16" | "uint32" | "uint64" | "int8" | "int16" | "int32" | "int64" => {
            if property.values.is_some() {
                Some(Shape::Enum {
                    choices: choices(property)?,
                })
            } else {
                Some(Shape::Number {
                    range: bounds(property)
                        .filter(|bounds| bounds.iter().all(|n| n.fract() == 0.0)),
                })
            }
        }
        _ => None,
    }
}

fn bounds(property: &SpecProperty) -> Option<[f64; 3]> {
    let [min, max, step] = property.range.as_ref()?.as_array()?.as_slice() else {
        return None;
    };
    let (min, max, step) = (min.as_f64()?, max.as_f64()?, step.as_f64()?);
    (min <= max && step > 0.0).then_some([min, max, step])
}

fn choices(property: &SpecProperty) -> Option<Vec<Choice>> {
    let entries = property.values.as_ref()?.as_array()?;
    if entries.is_empty() || entries.len() > 64 {
        return None;
    }
    let mut codes = std::collections::BTreeSet::new();
    entries
        .iter()
        .map(|entry| {
            let value = entry["value"].as_i64()?;
            let label = entry["description"].as_str()?.trim();
            (codes.insert(value)
                && !label.is_empty()
                && label.len() <= 120
                && !label.chars().any(char::is_control))
            .then(|| Choice {
                value,
                label: label.into(),
            })
        })
        .collect()
}

fn find_button(property: &SpecProperty, label: &str) -> Option<Value> {
    let Shape::Enum { choices } = shape(property)? else {
        return None;
    };
    unique(
        choices
            .into_iter()
            .filter(|choice| choice.label.eq_ignore_ascii_case(label)),
    )
    .map(|choice| Value::from(choice.value))
}
