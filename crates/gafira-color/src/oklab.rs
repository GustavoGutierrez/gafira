//! Oklab (Björn Ottosson, 2020; CSS Color 4 §9): a perceptual space whose
//! lightness and chroma the artistic effects of photos work in (spec 137).
//! Channels are `f32`: it is meant for whole images.

/// A colour in Oklab: lightness 0 to 1, and two opponent axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklab {
    pub l: f32,
    /// Green-red axis.
    pub a: f32,
    /// Blue-yellow axis.
    pub b: f32,
}

impl Oklab {
    /// From linear sRGB.
    #[must_use]
    pub fn from_linear_srgb([r, g, b]: [f32; 3]) -> Self {
        let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
        let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
        let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
        let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
        Self {
            l: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            a: 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            b: 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        }
    }

    /// To linear sRGB, out of `0..=1` when it is out of the gamut.
    #[must_use]
    pub fn to_linear_srgb(self) -> [f32; 3] {
        let l = self.l + 0.396_337_78 * self.a + 0.215_803_76 * self.b;
        let m = self.l - 0.105_561_346 * self.a - 0.063_854_17 * self.b;
        let s = self.l - 0.089_484_18 * self.a - 1.291_485_5 * self.b;
        let (l, m, s) = (l * l * l, m * m * m, s * s * s);
        [
            4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
            -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
            -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
        ]
    }

    fn in_gamut(self) -> bool {
        const SLACK: f32 = 1e-5;
        self.to_linear_srgb()
            .iter()
            .all(|c| (-SLACK..=1.0 + SLACK).contains(c))
    }

    /// Inside the sRGB gamut: its chroma lowered, its lightness and hue kept,
    /// by a bounded binary search; its lightness clamped when no chroma is.
    #[must_use]
    pub fn into_gamut(self) -> Self {
        if self.in_gamut() {
            return self;
        }
        let grey = Self {
            l: self.l.clamp(0.0, 1.0),
            a: 0.0,
            b: 0.0,
        };
        if grey.l != self.l {
            return grey;
        }
        let at = |t: f32| Self {
            l: self.l,
            a: self.a * t,
            b: self.b * t,
        };
        let (mut low, mut high) = (0.0_f32, 1.0_f32);
        for _ in 0..16 {
            let mid = 0.5 * (low + high);
            if at(mid).in_gamut() {
                low = mid;
            } else {
                high = mid;
            }
        }
        at(low)
    }
}
