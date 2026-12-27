//! The plot of the charts with axes (S83-04).

use gafira_doc::LabelFit;
use kurbo::{BezPath, Point, Rect, Shape as _};

use crate::scale::{short, ticks};
use crate::scene::{Anchor, Scene};

/// The room the values take in the plot.
pub(crate) struct Plot {
    pub area: Rect,
    /// Whether the values go along x.
    pub along_x: bool,
    /// Where the box of the chart ends.
    right: f64,
    min: f64,
    max: f64,
    /// How many labels share the other side.
    pub count: usize,
    /// The mark and what it says.
    mark: Option<(f64, String)>,
}

/// What the plot writes.
pub(crate) struct Want<'a> {
    pub along_x: bool,
    /// The values the axis covers.
    pub min: f64,
    pub max: f64,
    pub labels: &'a [String],
    /// Whether the labels lie at the ends of the side, not in bands.
    pub to_ends: bool,
    /// Room past the largest value, for the numbers on the bars.
    pub room: f64,
    /// Whether the axis is written.
    pub axis: bool,
    pub percent: bool,
    /// Whether the mark of the chart is on these values.
    pub marked: bool,
}

/// The most of a side the margins take.
const MOST_MARGIN: f64 = 0.45;

/// How much the names lean, in degrees.
const LEAN: f64 = 45.0;

impl Plot {
    pub fn new(scene: &mut Scene<'_>, area: Rect, want: &Want<'_>) -> Self {
        let (line, gap) = (scene.line(), scene.size * 0.4);
        let steps = if want.along_x {
            area.width() / (scene.size * 6.0)
        } else {
            area.height() / (scene.size * 3.0)
        };
        let mark = scene.mark().filter(|_| want.marked);
        // The axis reaches the mark.
        let reach = mark.as_ref().map(|(v, _)| *v);
        let (min, max) = reach.map_or((want.min, want.max), |v| (want.min.min(v), want.max.max(v)));
        // Two to six: the cast is exact.
        let marks = ticks(min, max, steps.clamp(2.0, 6.0) as usize);
        let (min, max) = match (marks.first(), marks.last()) {
            (Some(a), Some(b)) => (*a, *b),
            _ => (0.0, 1.0),
        };
        let most = min.abs().max(max.abs());
        let written: Vec<String> = marks
            .iter()
            .map(|v| {
                if want.percent {
                    crate::data::plain(*v, true, scene.data.comma)
                } else {
                    scene.with_unit(short(*v, most, scene.data.comma))
                }
            })
            .collect();
        let widest = |scene: &Scene<'_>, list: &[String]| {
            list.iter().map(|t| scene.width(t)).fold(0.0, f64::max)
        };
        let axis = want.axis;
        let named = want.labels.iter().any(|l| !l.trim().is_empty());
        let (mut left, mut bottom, mut top, mut right) = (0.0, 0.0, 0.0, 0.0);
        if want.along_x {
            if named {
                left = widest(scene, want.labels).min(area.width() * 0.35) + gap;
            }
            if axis {
                bottom = line + gap;
                right = written.last().map_or(0.0, |t| scene.width(t) / 2.0);
            }
            right = f64::max(right, want.room);
        } else {
            if axis {
                left = widest(scene, &written) + gap;
                top = line / 2.0;
            }
            if named {
                bottom = line + gap;
                if scene.fit_of() == LabelFit::Turned {
                    let long = widest(scene, want.labels) * LEAN.to_radians().sin();
                    bottom = (long + line).min(area.height() * 0.35) + gap;
                }
            }
            top = f64::max(top, want.room);
        }
        // What the mark says has its own room.
        if let Some((_, text)) = &mark {
            if want.along_x {
                top = f64::max(top, line);
            } else {
                right = f64::max(right, (scene.width(text) + gap).min(area.width() * 0.25));
            }
        }
        let x = |v: f64| v.min(area.width() * MOST_MARGIN);
        let y = |v: f64| v.min(area.height() * MOST_MARGIN);
        let plot = Self {
            area: Rect::new(
                area.x0 + x(left),
                area.y0 + y(top),
                area.x1 - x(right),
                area.y1 - y(bottom),
            ),
            along_x: want.along_x,
            right: area.x1,
            min,
            max,
            count: want.labels.len().max(1),
            mark,
        };
        plot.write_axis(scene, &marks, &written, axis);
        if named {
            plot.write_labels(scene, area, want);
        }
        plot
    }

    /// The line of the mark, over what is drawn, and what it says.
    pub fn write_mark(&self, scene: &mut Scene<'_>) {
        let Some((v, text)) = &self.mark else {
            return;
        };
        let (at, a) = (self.at(*v), self.area);
        let thin = (scene.size / 8.0).clamp(1.0, 4.0);
        let (from, to) = if self.along_x {
            (a.y0, a.y1)
        } else {
            (a.x0, a.x1)
        };
        // Dashes, so it is not one more line of the grid.
        let dash = (scene.size * 0.6).max((to - from) / 200.0);
        let color = scene.chart.text.color;
        let mut path = BezPath::new();
        let mut start = from;
        while start < to {
            let end = (start + dash).min(to);
            let rect = if self.along_x {
                Rect::new(at - thin / 2.0, start, at + thin / 2.0, end)
            } else {
                Rect::new(start, at - thin / 2.0, end, at + thin / 2.0)
            };
            path.extend(rect.path_elements(0.1));
            start = end + dash * 0.7;
        }
        scene.fill(path, color);
        let gap = scene.size * 0.4;
        if self.along_x {
            let half = scene.width(text) / 2.0;
            let x = at.min(a.x1 - half).max(a.x0 + half);
            let at = Point::new(x, a.y0 - gap * 0.4);
            scene.words(text, at, Anchor::Middle, Anchor::End);
        // Half a pixel over, for what the sums lose.
        } else if let Some(text) = scene.fit(text, self.right - a.x1 - gap + 0.5) {
            let at = Point::new(a.x1 + gap, at);
            scene.words(&text, at, Anchor::Start, Anchor::Middle);
        }
    }

    fn write_axis(&self, scene: &mut Scene<'_>, marks: &[f64], written: &[String], axis: bool) {
        let gap = scene.size * 0.4;
        let thin = (scene.size / 14.0).clamp(0.5, 2.0);
        let faint = scene.faint();
        for (v, text) in marks.iter().zip(written) {
            let at = self.at(*v);
            if scene.chart.grid {
                let a = self.area;
                let rect = if self.along_x {
                    Rect::new(at - thin / 2.0, a.y0, at + thin / 2.0, a.y1)
                } else {
                    Rect::new(a.x0, at - thin / 2.0, a.x1, at + thin / 2.0)
                };
                scene.fill(rect.to_path(0.1), faint);
            }
            if axis && self.along_x {
                let at = Point::new(at, self.area.y1 + gap);
                scene.words(text, at, Anchor::Middle, Anchor::Start);
            } else if axis {
                let at = Point::new(self.area.x0 - gap, at);
                scene.words(text, at, Anchor::End, Anchor::Middle);
            }
        }
    }

    fn write_labels(&self, scene: &mut Scene<'_>, area: Rect, want: &Want<'_>) {
        let gap = scene.size * 0.4;
        let labels = want.labels;
        if self.along_x {
            let step = (scene.line() / self.band()).ceil().max(1.0) as usize;
            scene.hidden += labels.len() - labels.len().div_ceil(step);
            for (i, label) in labels.iter().enumerate().step_by(step) {
                let room = self.area.x0 - gap - area.x0;
                let text = scene.fit(label, room);
                scene.hidden += usize::from(text.as_ref() != Some(label));
                if let Some(text) = text {
                    let at = Point::new(self.area.x0 - gap, self.middle(i));
                    scene.words(&text, at, Anchor::End, Anchor::Middle);
                }
            }
            return;
        }
        // Each label has the room of its band; when that is too little, one
        // in every few is written.
        let band = if want.to_ends {
            self.area.width() / (self.count.max(2) - 1) as f64
        } else {
            self.band()
        };
        if scene.fit_of() == LabelFit::Turned {
            self.write_leaning(scene, area, want);
            return;
        }
        let widest = labels.iter().map(|l| scene.width(l)).fold(0.0, f64::max);
        let wanted = (widest + gap).min(scene.size * 7.0);
        // At most one step for each label: the cast is exact.
        let step = (wanted / band).ceil().clamp(1.0, self.count as f64) as usize;
        scene.hidden += labels.len() - labels.len().div_ceil(step);
        for (i, label) in labels.iter().enumerate().step_by(step) {
            let text = scene.fit(label, band * step as f64 - gap);
            scene.hidden += usize::from(text.as_ref() != Some(label));
            let Some(text) = text else {
                continue;
            };
            let half = scene.width(&text) / 2.0;
            let x = if want.to_ends {
                self.end(i)
            } else {
                self.middle(i)
            };
            // Inside the box of the chart.
            let x = x.min(area.x1 - half).max(area.x0 + half);
            let at = Point::new(x, self.area.y1 + gap);
            scene.words(&text, at, Anchor::Middle, Anchor::Start);
        }
    }

    /// The labels leaning, each one ending under its place.
    fn write_leaning(&self, scene: &mut Scene<'_>, area: Rect, want: &Want<'_>) {
        let (sin, cos) = LEAN.to_radians().sin_cos();
        let gap = scene.size * 0.4;
        let down = (area.y1 - self.area.y1 - gap - scene.line() * cos).max(0.0) / sin;
        // Leaning, each takes the height of its line across.
        let across = if want.to_ends {
            self.area.width() / (self.count.max(2) - 1) as f64
        } else {
            self.band()
        };
        // At most one step for each label: the cast is exact.
        let step = (scene.line() / sin / across)
            .ceil()
            .clamp(1.0, self.count as f64) as usize;
        scene.hidden += want.labels.len() - want.labels.len().div_ceil(step);
        for (i, label) in want.labels.iter().enumerate().step_by(step) {
            let x = if want.to_ends {
                self.end(i)
            } else {
                self.middle(i)
            };
            let text = scene.fit(label, down.min((x - area.x0) / cos));
            scene.hidden += usize::from(text.as_ref() != Some(label));
            if let Some(text) = text {
                let at = Point::new(x, self.area.y1 + gap);
                scene.leaning(&text, at, -LEAN);
            }
        }
    }

    /// Where `v` lies along the axis of the values.
    pub fn at(&self, v: f64) -> f64 {
        let share = ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0);
        if self.along_x {
            self.area.x0 + share * self.area.width()
        } else {
            self.area.y1 - share * self.area.height()
        }
    }

    /// Where the bars start.
    pub fn zero(&self) -> f64 {
        self.at(0.0)
    }

    /// The room of a label across the values.
    pub fn band(&self) -> f64 {
        let side = if self.along_x {
            self.area.height()
        } else {
            self.area.width()
        };
        // Few labels: the cast is exact.
        side / self.count as f64
    }

    /// The middle of the room of the label at `index`.
    pub fn middle(&self, index: usize) -> f64 {
        let start = if self.along_x {
            self.area.y0
        } else {
            self.area.x0
        };
        start + self.band() * (index as f64 + 0.5)
    }

    /// Where the label at `index` lies when they go from end to end.
    pub fn end(&self, index: usize) -> f64 {
        if self.count < 2 {
            return self.area.center().x;
        }
        self.area.x0 + self.area.width() * index as f64 / (self.count - 1) as f64
    }
}
