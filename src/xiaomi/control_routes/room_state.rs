use serde::Serialize;
use serde_json::Value;

use crate::miot::{self, ControlGroup, Profile, Property, Role, RoomKind};

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum RoomState {
    Contact {
        open: Option<bool>,
    },
    Climate {
        temperature: Option<f64>,
        humidity: Option<f64>,
    },
    Presence {
        occupied: Option<bool>,
        illuminance: Option<f64>,
    },
    Fan {
        on: Option<bool>,
        level: Option<usize>,
        swing: Option<bool>,
    },
    Purifier {
        on: Option<bool>,
        mode: Option<&'static str>,
        particulates: Option<f64>,
        filter_life: Option<f64>,
        temperature: Option<f64>,
        humidity: Option<f64>,
    },
}

pub(super) fn keys(profile: &Profile) -> impl Iterator<Item = &Property> {
    profile
        .capabilities
        .iter()
        .map(|cap| &cap.property)
        .chain(profile.controls.iter().flat_map(ControlGroup::properties))
}

impl RoomState {
    pub(super) fn read<'a>(
        kind: RoomKind,
        profile: &Profile,
        lookup: impl Fn(&Property) -> Option<&'a Value>,
    ) -> Self {
        let state = |role| {
            let cap = profile.capabilities.iter().find(|cap| cap.role == role)?;
            miot::normalize(role, lookup(&cap.property)?.clone())
        };
        let number = |role| state(role)?.as_f64();
        let binary_sensor = |role| state(role)?.as_u64().map(|value| value == 1);
        let binary_control =
            |property| miot::normalize(Role::Power, lookup(property)?.clone())?.as_bool();
        let enum_index = |property, values: &[u8]| {
            let value = u8::try_from(lookup(property)?.as_u64()?).ok()?;
            values.iter().position(|code| *code == value)
        };
        match kind {
            RoomKind::Contact => Self::Contact {
                open: binary_sensor(Role::Contact),
            },
            RoomKind::Climate => Self::Climate {
                temperature: number(Role::Temperature),
                humidity: number(Role::Humidity),
            },
            RoomKind::Presence => Self::Presence {
                occupied: binary_sensor(Role::Occupancy),
                illuminance: number(Role::Illuminance),
            },
            RoomKind::Fan => {
                let (on, level, swing) = match &profile.controls {
                    Some(ControlGroup::Fan {
                        power,
                        speed,
                        swing,
                        levels,
                    }) => (
                        binary_control(power),
                        enum_index(speed, levels).map(|index| index + 1),
                        binary_control(swing),
                    ),
                    _ => (None, None, None),
                };
                Self::Fan { on, level, swing }
            }
            RoomKind::Purifier => {
                let (on, mode) = match &profile.controls {
                    Some(ControlGroup::Purifier { power, mode, modes }) => (
                        binary_control(power),
                        enum_index(mode, modes).map(|index| ["favorite", "auto", "sleep"][index]),
                    ),
                    _ => (None, None),
                };
                Self::Purifier {
                    on,
                    mode,
                    particulates: number(Role::Particulates),
                    filter_life: number(Role::FilterLife),
                    temperature: number(Role::Temperature),
                    humidity: number(Role::Humidity),
                }
            }
        }
    }
}
