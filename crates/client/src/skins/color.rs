//! Hue, saturation and brightness: the three sliders of the skin editor.

use strata_core::texture::Rgba;

/// Each from 0 to 1; a grey has hue 0.
pub fn to_hsv(Rgba([r, g, b, _]): Rgba) -> [f32; 3] {
    let [r, g, b] = [r, g, b].map(|c| f32::from(c) / 255.0);
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let span = high - low;
    if span <= 0.0 {
        return [0.0, 0.0, high];
    }
    let sixth = if high == r {
        ((g - b) / span).rem_euclid(6.0)
    } else if high == g {
        (b - r) / span + 2.0
    } else {
        (r - g) / span + 4.0
    };
    [sixth / 6.0, span / high, high]
}

pub fn from_hsv([hue, saturation, value]: [f32; 3]) -> Rgba {
    let part = |shift: f32| {
        let turn = (hue * 6.0 + shift).rem_euclid(6.0);
        let strength = (turn - 3.0).abs() - 1.0;
        let c = value * (1.0 - saturation * (1.0 - strength.clamp(0.0, 1.0)));
        (c * 255.0).round() as u8
    };
    Rgba::rgb(part(0.0), part(4.0), part(2.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_come_back_the_same() {
        for r in (0..=255).step_by(15) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(51) {
                    let color = Rgba::rgb(r, g, b);
                    assert_eq!(from_hsv(to_hsv(color)), color);
                }
            }
        }
        assert_eq!(from_hsv([1.0 / 3.0, 1.0, 1.0]), Rgba::rgb(0, 255, 0));
    }
}
