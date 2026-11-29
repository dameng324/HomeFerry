use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub(in crate::hap) enum Component {
    Hue,
    Saturation,
}

impl Component {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Hue => 0,
            Self::Saturation => 1,
        }
    }

    pub(super) fn input(self, value: &Value) -> Option<f64> {
        let max = match self {
            Self::Hue => 360.0,
            Self::Saturation => 100.0,
        };
        value
            .as_f64()
            .filter(|value| (0.0..=max).contains(value))
            .map(f64::round)
    }
}

pub(super) fn unpack(value: &Value, remembered_hue: f64) -> Option<[f64; 2]> {
    let rgb = value.as_u64().filter(|&value| value <= 0xff_ff_ff)?;
    let [r, g, b] = [16, 8, 0].map(|shift| ((rgb >> shift) & 255) as f64);
    let max = r.max(g).max(b);
    let difference = max - r.min(g).min(b);
    if difference == 0.0 {
        return Some([remembered_hue, 0.0]);
    }
    let section = if max == r {
        (g - b) / difference
    } else if max == g {
        (b - r) / difference + 2.0
    } else {
        (r - g) / difference + 4.0
    };
    Some([
        (60.0 * section).rem_euclid(360.0).round(),
        (100.0 * difference / max).round(),
    ])
}

pub(super) fn pack([hue, saturation]: [f64; 2]) -> Value {
    let section = hue.rem_euclid(360.0) / 60.0;
    let chroma = saturation / 100.0;
    let x = chroma * (1.0 - (section % 2.0 - 1.0).abs());
    let color = match section as u8 {
        0 => [chroma, x, 0.0],
        1 => [x, chroma, 0.0],
        2 => [0.0, chroma, x],
        3 => [0.0, x, chroma],
        4 => [x, 0.0, chroma],
        _ => [chroma, 0.0, x],
    };
    let [r, g, b] = color.map(|value| (255.0 * (value + 1.0 - chroma)).round() as u32);
    json!((r << 16) | (g << 8) | b)
}
