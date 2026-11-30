//! «Contorno» in the graph (spec 123, D-136): the silhouette of an element
//! is read from its own steps (the paths of a shape or of its letters, the
//! alpha of an image), laid on a grid, and its outline comes back as paths
//! filled after the element: vectors in every export, the same pixels on
//! the canvas and in an export.

use std::sync::Arc;

use gafira_color::Color;
use gafira_doc::{Gradient, GradientKind, GradientStop, OutlineFinish};
use gafira_geom::Affine;
use gafira_ports::render::RenderOp;
use gafira_raster::outline::{Ink, Pt, distance, fill, pieces, reach};
use gafira_raster::{ImageBuf, PixelBuf};
use kurbo::{BezPath, Rect, Shape};

/// The longest side of the grid of a silhouette, in grid px.
const MOST: f64 = 2048.0;

/// `color` with its alpha times `share`.
fn faint(color: Color, share: f64) -> Color {
    let mut c = color.to_linear_srgb();
    c.a *= share.clamp(0.0, 1.0) as f32;
    Color::LinearSrgb(c)
}

/// The steps that draw `outline` around what `ops` draw (the steps of one
/// element, its layer included), at `scale` device px per document unit.
#[must_use]
pub(crate) fn outline_ops(ops: &[RenderOp], outline: &OutlineFinish, scale: f64) -> Vec<RenderOp> {
    // What the element draws, its paths and its images, with where they
    // are on the page.
    let mut drawn: Vec<(&BezPath, Affine)> = Vec::new();
    let mut images: Vec<(&Arc<ImageBuf>, Affine)> = Vec::new();
    let mut bounds: Option<Rect> = None;
    let mut grow = |r: Rect| bounds = Some(bounds.map_or(r, |b| b.union(r)));
    for op in ops {
        match op {
            RenderOp::FillPath {
                path, transform, ..
            }
            | RenderOp::FillGradient {
                path, transform, ..
            }
            | RenderOp::Text {
                path, transform, ..
            } => {
                grow((*transform * (**path).clone()).bounding_box());
                drawn.push((&**path, *transform));
            }
            RenderOp::DrawImage { image, transform } => {
                let r = Rect::new(
                    0.0,
                    0.0,
                    f64::from(image.width()),
                    f64::from(image.height()),
                );
                grow((*transform * r.to_path(0.1)).bounding_box());
                images.push((image, *transform));
            }
            _ => {}
        }
    }
    let Some(page_bounds) = bounds else {
        return Vec::new();
    };
    // The work is done from a whole-px origin near the element, so where
    // the element is on the page changes no bit of its outline: the canvas,
    // which draws it moved, and the export agree.
    let origin = (page_bounds.x0.floor(), page_bounds.y0.floor());
    let shift = Affine::translate((-origin.0, -origin.1));
    let paths: Vec<BezPath> = drawn
        .iter()
        .map(|(path, transform)| (shift * *transform) * (*path).clone())
        .collect();
    let images: Vec<(&Arc<ImageBuf>, Affine)> = images
        .into_iter()
        .map(|(image, transform)| (image, shift * transform))
        .collect();
    let bounds = page_bounds.with_origin((page_bounds.x0 - origin.0, page_bounds.y0 - origin.1));
    if !(bounds.width() > 0.0 && bounds.height() > 0.0) {
        return Vec::new();
    }
    // The grid: the box grown by the reach of the outline, at most MOST a
    // side.
    let margin = (reach(outline) * scale + 2.0).ceil();
    let area = bounds.inflate(margin, margin);
    let k = (MOST / area.width().max(area.height())).min(1.0);
    let (w, h) = (
        (area.width() * k).ceil().max(1.0) as usize,
        (area.height() * k).ceil().max(1.0) as usize,
    );
    let to_grid = |p: kurbo::Point| ((p.x - area.x0) * k, (p.y - area.y0) * k);
    // The paths as polygons on the grid.
    let mut polygons: Vec<Vec<Pt>> = Vec::new();
    for path in &paths {
        let mut current: Vec<Pt> = Vec::new();
        kurbo::flatten(path.iter(), 0.2 / k.max(1e-6), |el| match el {
            kurbo::PathEl::MoveTo(p) => {
                if current.len() >= 3 {
                    polygons.push(std::mem::take(&mut current));
                }
                current.clear();
                current.push(to_grid(p));
            }
            kurbo::PathEl::LineTo(p) => current.push(to_grid(p)),
            kurbo::PathEl::ClosePath => {
                if current.len() >= 3 {
                    polygons.push(std::mem::take(&mut current));
                }
                current.clear();
            }
            _ => {}
        });
        if current.len() >= 3 {
            polygons.push(current);
        }
    }
    let mut mask = fill(&polygons, w, h);
    // The images by their alpha: a cut-out is outlined by its shape.
    for (image, transform) in images {
        let inverse = transform.inverse();
        let (iw, ih) = (image.width() as usize, image.height() as usize);
        let alpha_at = |x: usize, y: usize| -> f32 {
            let i = y * iw + x;
            match image.data() {
                PixelBuf::Rgba8(b) => f32::from(b[i * 4 + 3]) / 255.0,
                PixelBuf::RgbaF32(f) => f[i * 4 + 3],
                PixelBuf::Alpha8(a) => f32::from(a[i]) / 255.0,
            }
        };
        for gy in 0..h {
            for gx in 0..w {
                let page = kurbo::Point::new(
                    area.x0 + (gx as f64 + 0.5) / k,
                    area.y0 + (gy as f64 + 0.5) / k,
                );
                let p = inverse * page;
                if p.x < 0.0 || p.y < 0.0 || p.x >= iw as f64 || p.y >= ih as f64 {
                    continue;
                }
                let a = alpha_at(p.x as usize, p.y as usize);
                let m = &mut mask[gy * w + gx];
                *m = m.max(a);
            }
        }
    }
    for m in &mut mask {
        *m = m.clamp(0.0, 1.0);
    }
    let d = distance(&mask, w, h);
    let from_grid =
        |(x, y): Pt| kurbo::Point::new(origin.0 + area.x0 + x / k, origin.1 + area.y0 + y / k);
    painted(pieces(&d, (w, h), outline, scale * k), outline, from_grid)
}

/// The path of `polygons` on a grid, laid on the page by `from_grid`.
pub(crate) fn path_of(polygons: &[Vec<Pt>], from_grid: impl Fn(Pt) -> kurbo::Point) -> BezPath {
    let mut path = BezPath::new();
    for poly in polygons {
        let mut points = poly.iter().map(|p| from_grid(*p));
        if let Some(first) = points.next() {
            path.move_to(first);
            for p in points {
                path.line_to(p);
            }
            path.close_path();
        }
    }
    path
}

/// The steps that fill `pieces` of `outline` in its inks, laid on the page
/// by `from_grid`.
pub(crate) fn painted(
    pieces: Vec<gafira_raster::outline::Piece>,
    outline: &OutlineFinish,
    from_grid: impl Fn(Pt) -> kurbo::Point,
) -> Vec<RenderOp> {
    let opacity = outline.opacity;
    let mut out = Vec::new();
    for piece in pieces {
        let path = path_of(&piece.polygons, &from_grid);
        let share = f64::from(piece.alpha) * opacity;
        let second = outline
            .second
            .unwrap_or(Color::Srgb(gafira_color::Rgba::new(1.0, 1.0, 1.0, 1.0)));
        match (piece.ink, outline.gradient) {
            (Ink::First, Some(to)) => {
                // The gradient over the box of the piece.
                let b = path.bounding_box();
                let local = Affine::translate((-b.x0, -b.y0)) * path;
                let gradient = Gradient {
                    kind: GradientKind::Linear {
                        angle_deg: outline.gradient_angle_deg,
                    },
                    stops: vec![
                        GradientStop {
                            offset: 0.0,
                            color: faint(outline.color, share),
                        },
                        GradientStop {
                            offset: 1.0,
                            color: faint(to, share),
                        },
                    ],
                };
                out.push(RenderOp::FillGradient {
                    path: Arc::new(local),
                    gradient: Arc::new(gradient),
                    size: (b.width(), b.height()),
                    transform: Affine::translate((b.x0, b.y0)),
                });
            }
            (ink, _) => {
                let color = if ink == Ink::Second {
                    second
                } else {
                    outline.color
                };
                out.push(RenderOp::FillPath {
                    path: Arc::new(path),
                    color: faint(color, share),
                    transform: Affine::IDENTITY,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use gafira_doc::OutlineKind;

    use super::*;

    // S123-01, S123-05: a cut-out image gives an outline of its shape, as a
    // path: none of its points at the corners of the image.
    #[test]
    fn s123_01_an_image_is_outlined_by_its_alpha() {
        // A 40 px image with a disc of radius 15 and the rest clear.
        let mut px = vec![0u8; 40 * 40 * 4];
        for y in 0..40 {
            for x in 0..40 {
                let r = (x as f64 + 0.5 - 20.0).hypot(y as f64 + 0.5 - 20.0);
                if r <= 15.0 {
                    px[(y * 40 + x) * 4..][..4].copy_from_slice(&[200, 80, 40, 255]);
                }
            }
        }
        let image = Arc::new(ImageBuf::new(40, 40, PixelBuf::Rgba8(px)).expect("image"));
        let ops = vec![
            RenderOp::PushLayer,
            RenderOp::DrawImage {
                image,
                transform: Affine::translate((100.0, 100.0)),
            },
        ];
        let out = outline_ops(&ops, &OutlineFinish::for_kind(OutlineKind::Solid), 1.0);
        assert_eq!(out.len(), 1);
        let RenderOp::FillPath { path, .. } = &out[0] else {
            panic!("a path");
        };
        let b = path.bounding_box();
        // The ring: radius 15 + 4 around (120, 120).
        assert!(
            (b.x0 - 101.0).abs() < 1.5 && (b.x1 - 139.0).abs() < 1.5,
            "{b:?}"
        );
        // The corners of the image are not on it.
        assert!(!path.contains(kurbo::Point::new(102.0, 102.0)));
    }
}
