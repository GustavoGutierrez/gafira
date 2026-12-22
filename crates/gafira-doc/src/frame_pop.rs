//! «Marco con desborde» (spec 162): a frame whose photo leaves it. The
//! shape of the frame paints a colour and cuts the photo, except where the
//! photo is let out.

use gafira_color::Color;
use gafira_geom::Rect;
use serde::{Deserialize, Serialize};

use crate::{Fit, FrameNode, Placement};

/// The side of the frame the photo leaves by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PopSide {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
    /// By none: only the zones drawn by hand let it out.
    None,
}

/// A zone drawn by hand, in shares of the box of the frame: it shows or
/// hides what is outside of the shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PopEdit {
    pub show: bool,
    pub points: Vec<[f64; 2]>,
}

/// How the photo leaves its frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FramePop {
    /// The colour of the shape, under the photo; `None` for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<Color>,
    #[serde(default)]
    pub side: PopSide,
    /// How much of the frame, from `side`, lets the photo out: 0 to 1.
    pub limit: f64,
    /// In the order they were drawn: the last one wins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<PopEdit>,
}

impl PopEdit {
    /// The most points of a zone.
    pub const MAX_POINTS: usize = 256;
    /// The furthest a point may be, in boxes.
    pub const REACH: f64 = 50.0;

    fn is_valid(&self) -> bool {
        (3..=Self::MAX_POINTS).contains(&self.points.len())
            && self
                .points
                .iter()
                .flatten()
                .all(|v| (-Self::REACH..=Self::REACH).contains(v))
    }
}

impl FramePop {
    /// The most zones drawn by hand.
    pub const MAX_EDITS: usize = 32;

    #[must_use]
    pub fn new(fill: Option<Color>) -> Self {
        Self {
            fill,
            side: PopSide::Top,
            limit: 0.5,
            edits: Vec::new(),
        }
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        (0.0..=1.0).contains(&self.limit)
            && self.fill.is_none_or(|c| c.is_finite())
            && self.edits.len() <= Self::MAX_EDITS
            && self.edits.iter().all(PopEdit::is_valid)
    }

    /// The part of `all` the guide lets out, for a frame of `w` × `h`; both
    /// in px of the box of the frame. `None` when it lets nothing out.
    #[must_use]
    pub fn released(&self, (w, h): (f64, f64), all: Rect) -> Option<Rect> {
        if self.side == PopSide::None || self.limit <= 0.0 {
            return None;
        }
        // All of it, not only what is level with the frame.
        if self.limit >= 1.0 {
            return Some(all);
        }
        let mut out = all;
        match self.side {
            PopSide::Top => out.y1 = out.y1.min(h * self.limit),
            PopSide::Bottom => out.y0 = out.y0.max(h * (1.0 - self.limit)),
            PopSide::Left => out.x1 = out.x1.min(w * self.limit),
            PopSide::Right => out.x0 = out.x0.max(w * (1.0 - self.limit)),
            PopSide::None => return None,
        }
        (out.x1 > out.x0 && out.y1 > out.y0).then_some(out)
    }
}

impl FrameNode {
    /// The box of the whole photo as it is turned, in px of the box of the
    /// frame `w` × `h`; `None` for an empty frame.
    #[must_use]
    pub fn turned_photo(&self, w: f64, h: f64) -> Option<Rect> {
        let content = self.content?;
        let natural = Rect::new(
            0.0,
            0.0,
            f64::from(content.natural.0),
            f64::from(content.natural.1),
        );
        Some(self.content_transform(w, h)?.transform_rect_bbox(natural))
    }

    /// What the frame may draw on, in px of its box: the box, and past it
    /// where its photo is let out (S162-06).
    #[must_use]
    pub fn drawn_box(&self, w: f64, h: f64) -> Rect {
        let own = Rect::new(0.0, 0.0, w, h);
        let (Some(pop), Some(photo)) = (&self.pop, self.turned_photo(w, h)) else {
            return own;
        };
        let guide = pop.released((w, h), photo);
        let zones = pop.edits.iter().filter(|e| e.show).filter_map(|e| {
            let mut points = e.points.iter().map(|p| (p[0] * w, p[1] * h));
            let first = points.next()?;
            let zone = points.fold(Rect::from_points(first, first), |r, p| r.union_pt(p));
            let cut = zone.intersect(photo);
            (cut.width() > 0.0 && cut.height() > 0.0).then_some(cut)
        });
        guide.into_iter().chain(zones).fold(own, |a, b| a.union(b))
    }

    /// `part`, in px of the box at `at`, as a box of its own on the page.
    #[must_use]
    pub fn part_of(at: &Placement, part: Rect) -> Placement {
        crate::image_look::boxed(at, (part.x0, part.y0), (part.width(), part.height()))
    }

    /// The frame with the box `to`, in px of the box it has at `at`, and
    /// its photo where it was on the page (S162-04).
    #[must_use]
    pub fn reboxed(&self, at: &Placement, to: Rect) -> Option<(Placement, Self)> {
        let (w, h) = (to.width(), to.height());
        if !(w > 0.0 && h > 0.0) {
            return None;
        }
        let photo = self.photo_bounds(at.w, at.h)?;
        let mut next = self.clone();
        next.content_scale = 1.0;
        // How large the photo would be in the new box, against how it is.
        let (dw, _) = next.photo_size(w, h)?;
        next.content_scale = photo.width() / dw;
        let centre = photo.center();
        next.content_offset = (
            (centre.x - to.x0 - w / 2.0) / w,
            (centre.y - to.y0 - h / 2.0) / h,
        );
        Some((crate::image_look::boxed(at, (to.x0, to.y0), (w, h)), next))
    }

    /// The frame turned by `degrees` about its centre, its photo still.
    #[must_use]
    pub fn turned(&self, at: &Placement, degrees: f64) -> (Placement, Self) {
        let mut next = self.clone();
        let mut placement = *at;
        placement.rotation_deg += degrees;
        // Mirrored once, a turn goes the other way inside of the frame.
        let inner = if at.flip.x == at.flip.y {
            -degrees
        } else {
            degrees
        };
        let (sin, cos) = inner.to_radians().sin_cos();
        let (x, y) = (self.content_offset.0 * at.w, self.content_offset.1 * at.h);
        next.content_offset = (
            (x * cos - y * sin) / at.w.max(f64::MIN_POSITIVE),
            (x * sin + y * cos) / at.h.max(f64::MIN_POSITIVE),
        );
        next.content_rotation_deg += inner;
        (placement, next)
    }

    /// Where the whole photo is on the page, as an image of its own.
    #[must_use]
    pub fn photo_placement(&self, at: &Placement) -> Option<Placement> {
        let b = self.photo_bounds(at.w, at.h)?;
        let mut placement = crate::image_look::boxed(at, (b.x0, b.y0), (b.width(), b.height()));
        placement.rotation_deg += if at.flip.x == at.flip.y {
            self.content_rotation_deg
        } else {
            -self.content_rotation_deg
        };
        Some(placement)
    }

    /// A frame of `geometry` round `seen`, the part of `image` with
    /// something in it in shares of its sides, at `at` on the page: the
    /// photo stays where it is and leaves by the top, or by the side of its
    /// `head` when it is wide (S162-01). `size` is
    /// the size of the asset in px.
    #[must_use]
    pub fn popping(
        image: &crate::ImageNode,
        size: (u32, u32),
        at: &Placement,
        geometry: crate::ShapeGeometry,
        fill: Option<Color>,
        (seen, head): ([f64; 4], PopSide),
    ) -> Option<(Placement, Self)> {
        let whole = image.crop.as_ref().map_or(*at, |crop| crop.whole_box(at));
        if !(whole.w > 0.0 && whole.h > 0.0) {
            return None;
        }
        // The proportions it is shown with, also when it was stretched.
        let own = f64::from(size.0) / f64::from(size.1.max(1));
        let natural = if (whole.w / whole.h / own - 1.0).abs() < 0.01 {
            size
        } else {
            let k = 16384.0 / whole.w.max(whole.h);
            let side = |v: f64| (v * k).round().clamp(1.0, 16384.0) as u32;
            (side(whole.w), side(whole.h))
        };
        let mut frame = Self::new(geometry);
        frame.content = Some(crate::FrameContent {
            asset: image.asset,
            natural,
        });
        frame = frame.with_photo(image);
        frame.fit = Fit::Fit;
        let [x, y, sw, sh] = seen;
        let (cw, ch) = (sw * whole.w, sh * whole.h);
        let wide = cw / ch.max(1e-9);
        let mut pop = FramePop::new(fill);
        // Something wide has its head at a side, below a guide at the top: it
        // leaves by that side and the shape cuts the other.
        if wide > 1.3 {
            pop.side = head;
        }
        frame.pop = Some(Box::new(pop));
        // As high as it is wide, its foot a little over that of what is
        // seen: the head is out and the feet are cut by the shape.
        // Something as wide as it is high would fill the shape: it is smaller
        // there, so the head is always out.
        let side = ch * wide.sqrt().min(0.88 * wide.max(1.0));
        let x0 = x * whole.w + (cw - side) / 2.0;
        let y1 = (y + sh * 0.95) * whole.h;
        frame.reboxed(&whole, Rect::new(x0, y1 - side, x0 + side, y1))
    }
}
