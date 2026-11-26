use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Role, SpecProperty};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct LightLevel {
    pub(crate) role: Role,
    min: u32,
    max: u32,
    step: u32,
}

impl LightLevel {
    pub(super) fn parse(property: &SpecProperty, role: Role) -> Option<Self> {
        let unit = match role {
            Role::Brightness => "percentage",
            Role::ColorTemperature => "kelvin",
            _ => return None,
        };
        if property.unit.as_deref() != Some(unit)
            || !matches!(
                property.format.as_str(),
                "uint8" | "uint16" | "uint32" | "int16" | "int32"
            )
        {
            return None;
        }
        let bounds = property.range.as_ref()?.as_array()?;
        let [min, max, step] = bounds.as_slice() else {
            return None;
        };
        let min = u32::try_from(min.as_u64()?).ok()?;
        let max = u32::try_from(max.as_u64()?).ok()?;
        let step = u32::try_from(step.as_u64()?).ok()?;
        let allowed = match role {
            Role::Brightness => 0..=100,
            Role::ColorTemperature => 1..=u32::MAX,
            _ => return None,
        };
        if !allowed.contains(&min)
            || !allowed.contains(&max)
            || min >= max
            || step == 0
            || !(max - min).is_multiple_of(step)
        {
            return None;
        }
        Some(Self {
            role,
            min,
            max,
            step,
        })
    }

    pub(crate) fn observe_native(self, value: &Value) -> Option<u32> {
        let value = u32::try_from(value.as_u64()?).ok()?;
        (self.min..=self.max).contains(&value).then_some(value)
    }

    pub(crate) fn native_range(self) -> (u32, u32, u32) {
        (self.min, self.max, self.step)
    }

    pub(crate) fn accepts_native(self, value: u32) -> bool {
        (self.min..=self.max).contains(&value) && (value - self.min).is_multiple_of(self.step)
    }
}
