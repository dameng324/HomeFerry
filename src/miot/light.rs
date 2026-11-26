use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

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
            Role::ColorTemperature => 1000..=10000,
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

    pub(crate) fn encode(self, value: &Value) -> Option<Value> {
        let value = u32::try_from(value.as_u64()?).ok()?;
        let (min, max) = self.hap_range();
        if !(min..=max).contains(&value) {
            return None;
        }
        let native = match self.role {
            Role::Brightness => value,
            Role::ColorTemperature => reciprocal(value),
            _ => return None,
        }
        .clamp(self.min, self.max);
        let steps = (native - self.min + self.step / 2) / self.step;
        Some(json!(self.min + steps * self.step))
    }

    pub(crate) fn observe(self, value: &Value) -> Option<Value> {
        let value = u32::try_from(value.as_u64()?).ok()?;
        match self.role {
            Role::Brightness if value <= self.max => Some(json!(value)),
            Role::ColorTemperature if (self.min..=self.max).contains(&value) => {
                Some(json!(reciprocal(value)))
            }
            _ => None,
        }
    }

    pub(crate) fn native_range(self) -> (u32, u32, u32) {
        (self.min, self.max, self.step)
    }

    pub(crate) fn accepts_native(self, value: u32) -> bool {
        (self.min..=self.max).contains(&value) && (value - self.min).is_multiple_of(self.step)
    }

    pub(crate) fn hap_range(self) -> (u32, u32) {
        match self.role {
            Role::Brightness => (0, self.max),
            Role::ColorTemperature => (reciprocal(self.max), reciprocal(self.min)),
            _ => unreachable!("light adjustment role"),
        }
    }
}

fn reciprocal(value: u32) -> u32 {
    (1_000_000 + value / 2) / value
}
