//! OKLCH color representation and simple blending helpers.

use serde::{Deserialize, Serialize};

/// Perceptual color: lightness `l` in 0..1, chroma `c`, hue `h` in degrees, alpha `a`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Oklch {
    pub l: f32,
    pub c: f32,
    pub h: f32,
    pub a: f32,
}

impl Default for Oklch {
    fn default() -> Self {
        Self::BLACK
    }
}

impl Oklch {
    pub const BLACK: Self = Self {
        l: 0.0,
        c: 0.0,
        h: 0.0,
        a: 1.0,
    };
    pub const WHITE: Self = Self {
        l: 1.0,
        c: 0.0,
        h: 0.0,
        a: 1.0,
    };

    pub fn new(l: f32, c: f32, h: f32, a: f32) -> Self {
        Self {
            l: l.clamp(0.0, 1.0),
            c: c.max(0.0),
            h: h.rem_euclid(360.0),
            a: a.clamp(0.0, 1.0),
        }
    }

    pub fn from_srgb_u8(r: u8, g: u8, b: u8, a: u8) -> Self {
        let (l, c, h) = srgb_to_oklch(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
        );
        Self::new(l, c, h, f32::from(a) / 255.0)
    }

    pub fn to_srgb_f32(self) -> [f32; 4] {
        let (r, g, b) = oklch_to_srgb(self.l, self.c, self.h);
        [r, g, b, self.a]
    }

    pub fn to_srgb_u8(self) -> [u8; 4] {
        let [r, g, b, a] = self.to_srgb_f32();
        [
            (r * 255.0).round().clamp(0.0, 255.0) as u8,
            (g * 255.0).round().clamp(0.0, 255.0) as u8,
            (b * 255.0).round().clamp(0.0, 255.0) as u8,
            (a * 255.0).round().clamp(0.0, 255.0) as u8,
        ]
    }

    pub fn css_hex(self) -> String {
        let [r, g, b, _] = self.to_srgb_u8();
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    /// Mix in OKLCH. Hue takes the shorter arc.
    pub fn mix(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let dh = shortest_hue_delta(self.h, other.h);
        Self::new(
            self.l + (other.l - self.l) * t,
            self.c + (other.c - self.c) * t,
            self.h + dh * t,
            self.a + (other.a - self.a) * t,
        )
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self {
            a: a.clamp(0.0, 1.0),
            ..self
        }
    }
}

fn shortest_hue_delta(from: f32, to: f32) -> f32 {
    let mut d = (to - from).rem_euclid(360.0);
    if d > 180.0 {
        d -= 360.0;
    }
    d
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_to_oklch(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let r = f64::from(srgb_to_linear(r));
    let g = f64::from(srgb_to_linear(g));
    let b = f64::from(srgb_to_linear(b));
    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;
    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();
    let ll = 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_;
    let aa = 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_;
    let bb = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_;
    let c = (aa * aa + bb * bb).sqrt();
    let h = bb.atan2(aa).to_degrees().rem_euclid(360.0);
    (ll as f32, c as f32, h as f32)
}

fn oklch_to_srgb(l: f32, c: f32, h: f32) -> (f32, f32, f32) {
    let l = f64::from(l);
    let c = f64::from(c);
    let hr = f64::from(h).to_radians();
    let a = c * hr.cos();
    let b = c * hr.sin();
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.2914855480 * b;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    let r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s;
    let g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s;
    let b = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s;
    (
        linear_to_srgb(r as f32),
        linear_to_srgb(g as f32),
        linear_to_srgb(b as f32),
    )
}

/// Porter-Duff source-over in linear-ish sRGB (export helper).
pub fn blend_over(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let out_a = src[3] + dst[3] * (1.0 - src[3]);
    if out_a <= f32::EPSILON {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let mut out = [0.0; 4];
    for i in 0..3 {
        out[i] = (src[i] * src[3] + dst[i] * dst[3] * (1.0 - src[3])) / out_a;
    }
    out[3] = out_a;
    out
}
