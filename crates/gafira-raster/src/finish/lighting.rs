//! The light every finish shares (spec 117): Lambert with an ambient term
//! and a Blinn specular, in linear light. The light by default is the upper
//! left (225°), so the upper-left side of a relief is the lit one.

/// The share of light that reaches a surface turned away from the light.
pub const AMBIENT: f32 = 0.28;
/// The shininess of the specular term by default.
pub const SHININESS: f32 = 32.0;

/// A directional light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// The unit vector towards the light: `x` right, `y` down the page, `z`
    /// out of the surface.
    pub dir: [f32; 3],
}

impl Light {
    /// The light from `azimuth_deg` (clockwise from the right, so 225 is
    /// the upper left on a page whose `y` grows down) at `elevation_deg`
    /// over the surface.
    #[must_use]
    pub fn new(azimuth_deg: f64, elevation_deg: f64) -> Self {
        let (sin_t, cos_t) = azimuth_deg.to_radians().sin_cos();
        let (sin_p, cos_p) = elevation_deg.to_radians().sin_cos();
        Self {
            dir: normalize([(cos_t * cos_p) as f32, (sin_t * cos_p) as f32, sin_p as f32]),
        }
    }

    /// The shading of a surface of unit normal `n`:
    /// `ambient + (1 − ambient)·max(n·l, 0)`.
    #[must_use]
    pub fn shade(&self, n: [f32; 3]) -> f32 {
        AMBIENT + (1.0 - AMBIENT) * dot(n, self.dir).max(0.0)
    }

    /// The specular light on a surface of unit normal `n`, on the half
    /// vector between the light and the viewer straight above.
    #[must_use]
    pub fn specular(&self, n: [f32; 3], shininess: f32) -> f32 {
        let [x, y, z] = self.dir;
        let half = normalize([x, y, z + 1.0]);
        dot(n, half).max(0.0).powf(shininess)
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize([x, y, z]: [f32; 3]) -> [f32; 3] {
    let len = (x * x + y * y + z * z).sqrt();
    if len > 0.0 {
        [x / len, y / len, z / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// The unit normal at `(x, y)` of the `width` × `height` height field `h`:
/// `normalize(−∂h/∂x, −∂h/∂y, 1)`, central differences, one-sided at the
/// edges.
#[must_use]
pub fn normal_from_height(h: &[f32], width: usize, height: usize, x: usize, y: usize) -> [f32; 3] {
    if width == 0 || height == 0 || h.len() != width * height {
        return [0.0, 0.0, 1.0];
    }
    let at = |x: usize, y: usize| h[y * width + x];
    let (x0, x1) = (x.saturating_sub(1), (x + 1).min(width - 1));
    let (y0, y1) = (y.saturating_sub(1), (y + 1).min(height - 1));
    let dx = (at(x1, y) - at(x0, y)) / (x1 - x0).max(1) as f32;
    let dy = (at(x, y1) - at(x, y0)) / (y1 - y0).max(1) as f32;
    normalize([-dx, -dy, 1.0])
}
