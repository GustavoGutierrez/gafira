//! Text along a path (spec 171).

use gafira_pathops::{PathWalk, Vec2};

use crate::layout::finite;
use crate::{CurvedCluster, CurvedLine, TextAlign, TextError, TextLayout};

/// Where a text sits on its path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnPath {
    /// Which part of the path the lines take; justified, the letters are
    /// spread over all of it.
    pub align: TextAlign,
    /// How far along the path the text is moved, in px.
    pub shift: f64,
    /// How far over the path the first baseline is, in px.
    pub lift: f64,
}

/// Places the lines of a layout along `walk`: each cluster with the centre
/// of its advance on the path, turned as the stretch under it, so it does
/// not jump at a corner. The baseline of the first line is on the path and
/// the others under it. What does not fit goes on past the end.
pub fn path_layout(
    layout: &TextLayout,
    walk: &PathWalk,
    on: OnPath,
) -> Result<Vec<CurvedLine>, TextError> {
    finite("path.shift", on.shift)?;
    finite("path.lift", on.lift)?;
    let first = layout.lines.first().map_or(0.0, |l| f64::from(l.baseline));
    let lines: Vec<CurvedLine> = layout
        .lines
        .iter()
        .map(|line| {
            let advance = |c: &crate::Cluster| {
                if c.trailing {
                    0.0
                } else {
                    f64::from(c.advance)
                }
            };
            let content: f64 = line.clusters.iter().map(advance).sum();
            let room = walk.length() - content;
            let count = line.clusters.iter().filter(|c| !c.trailing).count();
            // Round a closed path there is a gap after the last one too.
            let gaps = if walk.is_closed() {
                count
            } else {
                count.saturating_sub(1)
            };
            let (from, gap) = match on.align {
                TextAlign::Left => (0.0, 0.0),
                TextAlign::Center => (room / 2.0, 0.0),
                TextAlign::Right => (room, 0.0),
                TextAlign::Justify if room > 0.0 && gaps > 0 => (0.0, room / gaps as f64),
                TextAlign::Justify => (0.0, 0.0),
            };
            let down = f64::from(line.baseline) - first - on.lift;
            let mut s = from + on.shift;
            let clusters = line
                .clusters
                .iter()
                .map(|c| {
                    let wide = advance(c);
                    let at = s + wide / 2.0;
                    let stretch = walk.at(s + wide) - walk.at(s);
                    s += wide + if c.trailing { 0.0 } else { gap };
                    let along = if stretch.hypot() > 1e-6 {
                        stretch.normalize()
                    } else {
                        walk.direction(at)
                    };
                    let place = walk.at(at) + Vec2::new(-along.y, along.x) * down;
                    CurvedCluster {
                        x: place.x,
                        y: place.y,
                        rotation: along.y.atan2(along.x),
                    }
                })
                .collect();
            CurvedLine {
                arc: None,
                clusters,
            }
        })
        .collect();
    let whole = lines
        .iter()
        .flat_map(|l| &l.clusters)
        .all(|c| c.x.is_finite() && c.y.is_finite() && c.rotation.is_finite());
    if whole {
        Ok(lines)
    } else {
        Err(TextError::NonFinite { field: "output" })
    }
}
