//! Ver → Agregar guías (owner request): columns and rows of guides made at
//! once from a preset («12 columnas», «Tres columnas», «Cuadrícula de 3×3»)
//! or from columns, rows, gap and margin. While the card is open the canvas
//! shows them dashed, as a preview; «Agregar guías» adds them as ordinary
//! guides, which move, go back to the ruler or hide like any other.

use egui::{Align2, Key, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use gafira_doc::GuideAxis;

use crate::charts::plain;
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// Columns and rows of guides, sizes in px of page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Layout {
    pub(crate) columns: u32,
    pub(crate) column_gap: f64,
    pub(crate) column_margin: f64,
    pub(crate) rows: u32,
    pub(crate) row_gap: f64,
    pub(crate) row_margin: f64,
}

/// The tiles of the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Preset {
    Twelve,
    Three,
    ThreeByThree,
    Custom,
}

impl Preset {
    const ALL: [Self; 4] = [Self::Twelve, Self::Three, Self::ThreeByThree, Self::Custom];

    fn key(self) -> &'static str {
        match self {
            Self::Twelve => "guides.twelve",
            Self::Three => "guides.three",
            Self::ThreeByThree => "guides.grid",
            Self::Custom => "guides.custom",
        }
    }

    /// The layout of a preset on a page `w` wide and `h` high; the gaps
    /// grow with the page so they read the same at any size.
    fn layout(self, (w, h): (f64, f64)) -> Option<Layout> {
        let gap = (w.min(h) / 100.0).round().max(1.0);
        let columns = |n, gap| Layout {
            columns: n,
            column_gap: gap,
            column_margin: 0.0,
            rows: 0,
            row_gap: 0.0,
            row_margin: 0.0,
        };
        match self {
            Self::Twelve => Some(columns(12, gap)),
            Self::Three => Some(columns(3, gap)),
            Self::ThreeByThree => Some(Layout {
                rows: 3,
                ..columns(3, 0.0)
            }),
            Self::Custom => None,
        }
    }
}

/// Where the guides of `n` bands with `gap` between them and `margin` at
/// both ends fall along a side `len` long, in order: the margins, then
/// both edges of every gap (one line when there is no gap). The bands
/// share the side: when the gaps and margins would leave them no room
/// they shrink, in proportion, to half of it (owner request).
pub(crate) fn lines(n: u32, gap: f64, margin: f64, len: f64) -> Vec<f64> {
    if n == 0
        || !(gap.is_finite() && margin.is_finite() && gap >= 0.0 && margin >= 0.0)
        || !(len.is_finite() && len > 0.0)
    {
        return Vec::new();
    }
    let spent = 2.0 * margin + f64::from(n - 1) * gap;
    let (gap, margin) = if spent > len / 2.0 {
        let k = len / 2.0 / spent;
        (gap * k, margin * k)
    } else {
        (gap, margin)
    };
    let inner = len - 2.0 * margin - f64::from(n - 1) * gap;
    let band = inner / f64::from(n);
    let mut out = Vec::new();
    if margin > 0.0 {
        out.push(margin);
    }
    for k in 1..n {
        let end = margin + f64::from(k) * band + f64::from(k - 1) * gap;
        out.push(end);
        if gap > 0.0 {
            out.push(end + gap);
        }
    }
    if margin > 0.0 {
        out.push(len - margin);
    }
    out
}

/// The guides of `layout` on a page `w` × `h`: vertical ones for the
/// columns, horizontal ones for the rows.
pub(crate) fn guides(layout: &Layout, (w, h): (f64, f64)) -> Vec<(GuideAxis, f64)> {
    let columns = lines(layout.columns, layout.column_gap, layout.column_margin, w);
    let rows = lines(layout.rows, layout.row_gap, layout.row_margin, h);
    columns
        .into_iter()
        .map(|x| (GuideAxis::Vertical, x))
        .chain(rows.into_iter().map(|y| (GuideAxis::Horizontal, y)))
        .collect()
}

/// What the card asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    Add(Vec<(GuideAxis, f64)>),
    Cancel,
}

/// The card «Agregar guías».
#[derive(Clone, Debug)]
pub(crate) struct Card {
    preset: Preset,
    columns: String,
    column_gap: String,
    column_margin: String,
    rows: String,
    row_gap: String,
    row_margin: String,
}

impl Default for Card {
    fn default() -> Self {
        Self {
            preset: Preset::Twelve,
            columns: "6".into(),
            column_gap: "18".into(),
            column_margin: "0".into(),
            rows: "0".into(),
            row_gap: "0".into(),
            row_margin: "0".into(),
        }
    }
}

fn number(text: &str) -> f64 {
    text.trim()
        .trim_end_matches("px")
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(0.0)
}

fn count(text: &str) -> u32 {
    text.trim().parse::<u32>().unwrap_or(0).min(100)
}

impl Card {
    /// The layout chosen on a page `size`.
    pub(crate) fn layout(&self, size: (f64, f64)) -> Layout {
        self.preset.layout(size).unwrap_or_else(|| Layout {
            columns: count(&self.columns),
            column_gap: number(&self.column_gap),
            column_margin: number(&self.column_margin),
            rows: count(&self.rows),
            row_gap: number(&self.row_gap),
            row_margin: number(&self.row_margin),
        })
    }

    /// The guides the card would add on a page `size`: the preview.
    pub(crate) fn preview(&self, size: (f64, f64)) -> Vec<(GuideAxis, f64)> {
        guides(&self.layout(size), size)
    }

    /// Shows the card over the top right of the canvas, for a page `size`.
    pub(crate) fn show(
        &mut self,
        ctx: &egui::Context,
        (theme, texts): (&Theme, &Texts),
        size: (f64, f64),
    ) -> Option<Ask> {
        let mut ask = None;
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            return Some(Ask::Cancel);
        }
        egui::Area::new(egui::Id::new("guides.card"))
            .anchor(Align2::RIGHT_TOP, egui::vec2(-24.0, 96.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(16.0)
                    .show(ui, |ui| {
                        ui.set_width(316.0);
                        widgets::section_heading_top(ui, theme, plain(texts, "guides.title"));
                        ui.add_space(8.0);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for preset in Preset::ALL {
                                if self.tile(ui, theme, texts, preset, size).clicked() {
                                    self.preset = preset;
                                }
                            }
                        });
                        if self.preset == Preset::Custom {
                            ui.add_space(8.0);
                            self.custom(ui, theme, texts);
                        }
                        ui.add_space(12.0);
                        let wide = Vec2::new(ui.available_width(), 0.0);
                        let add = ui
                            .add_sized(wide, |ui: &mut egui::Ui| {
                                widgets::primary(ui, theme, plain(texts, "guides.add"))
                            })
                            .clicked();
                        let preview = self.preview(size);
                        if add || ui.input(|i| i.key_pressed(Key::Enter)) {
                            ask = Some(Ask::Add(preview));
                        }
                        ui.add_space(4.0);
                        if ui
                            .add_sized(wide, |ui: &mut egui::Ui| {
                                widgets::secondary(ui, theme, plain(texts, "guides.cancel"))
                            })
                            .clicked()
                        {
                            ask = Some(Ask::Cancel);
                        }
                    });
            });
        ask
    }

    /// A tile: a small page with the guides of `preset` and its name.
    fn tile(
        &self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        preset: Preset,
        size: (f64, f64),
    ) -> egui::Response {
        let width = 70.0;
        ui.vertical(|ui| {
            ui.set_width(width);
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(width), Sense::click());
            let on = self.preset == preset;
            let painter = ui.painter();
            painter.rect_filled(rect, 8.0, theme.c("surface.sunken"));
            let border = if on {
                Stroke::new(2.0, theme.c("accent"))
            } else if response.hovered() {
                Stroke::new(1.0, theme.c("border.strong"))
            } else {
                Stroke::new(1.0, theme.c("border"))
            };
            // The page of the tile, in the shape of the real one.
            let (w, h) = size;
            let k = (f64::from(width - 20.0) / w.max(h).max(1.0)) as f32;
            let page = Rect::from_center_size(
                rect.center(),
                Vec2::new((w as f32 * k).max(8.0), (h as f32 * k).max(8.0)),
            );
            painter.rect_filled(page, 2.0, theme.c("surface"));
            let layout = match preset {
                Preset::Custom => self.layout(size),
                other => other.layout(size).unwrap_or(self.layout(size)),
            };
            let line = Stroke::new(1.0, theme.c("canvas.guide"));
            for (axis, at) in guides(&layout, size) {
                let at = at as f32 * k;
                let points = match axis {
                    GuideAxis::Vertical => [
                        Pos2::new(page.min.x + at, page.min.y),
                        Pos2::new(page.min.x + at, page.max.y),
                    ],
                    GuideAxis::Horizontal => [
                        Pos2::new(page.min.x, page.min.y + at),
                        Pos2::new(page.max.x, page.min.y + at),
                    ],
                };
                painter.line_segment(points, line);
            }
            painter.rect_stroke(rect, 8.0, border, egui::StrokeKind::Inside);
            ui.add_space(4.0);
            ui.label(
                RichText::new(plain(texts, preset.key()))
                    .font(theme.font("caption"))
                    .color(theme.c("text.secondary")),
            );
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        })
        .inner
    }

    /// The fields of «Personalizar»: columns and rows, each with its gap
    /// and margin.
    fn custom(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        let gap = plain(texts, "guides.gap");
        let margin = plain(texts, "guides.margin");
        egui::Grid::new("guides.custom")
            .num_columns(3)
            .spacing([8.0, 4.0])
            .show(ui, |ui| {
                for (name, n, g, m) in [
                    (
                        plain(texts, "guides.columns"),
                        &mut self.columns,
                        &mut self.column_gap,
                        &mut self.column_margin,
                    ),
                    (
                        plain(texts, "guides.rows"),
                        &mut self.rows,
                        &mut self.row_gap,
                        &mut self.row_margin,
                    ),
                ] {
                    for label in [&name, &gap, &margin] {
                        ui.label(
                            RichText::new(label.as_str())
                                .font(theme.font("ui-label"))
                                .color(theme.c("text")),
                        );
                    }
                    ui.end_row();
                    let bands = count(n);
                    ui.add(widgets::field(n, String::new()).desired_width(80.0));
                    // A gap needs two bands; a margin, one.
                    ui.add_enabled(
                        bands > 1,
                        widgets::field(g, "px".into()).desired_width(80.0),
                    );
                    ui.add_enabled(
                        bands > 0,
                        widgets::field(m, "px".into()).desired_width(80.0),
                    );
                    ui.end_row();
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Three columns with no gap or margin: two lines at the thirds.
    #[test]
    fn three_bands_without_gap_cut_at_the_thirds() {
        assert_eq!(lines(3, 0.0, 0.0, 300.0), vec![100.0, 200.0]);
    }

    // A gap gives both of its edges; a margin, a line at each end.
    #[test]
    fn gaps_and_margins_give_their_edges() {
        // 3 bands of (400 - 2·20 - 2·10) / 3 = 113.33…
        let out = lines(3, 10.0, 20.0, 400.0);
        let band = 340.0 / 3.0;
        let want = [
            20.0,
            20.0 + band,
            30.0 + band,
            30.0 + 2.0 * band,
            40.0 + 2.0 * band,
            380.0,
        ];
        assert_eq!(out.len(), want.len());
        for (a, b) in out.iter().zip(want) {
            assert!((a - b).abs() < 1e-9, "{out:?}");
        }
    }

    // Nothing when no bands are asked or a value is not a number; gaps
    // too wide for the page shrink so every band fits.
    #[test]
    fn bands_always_fit_the_page() {
        assert!(lines(0, 0.0, 0.0, 300.0).is_empty());
        assert!(lines(2, f64::NAN, 0.0, 300.0).is_empty());
        // Two gaps of 200 on 300: they shrink to 75 each, bands of 50.
        assert_eq!(lines(3, 200.0, 0.0, 300.0), vec![50.0, 125.0, 175.0, 250.0]);
        assert_eq!(lines(1, 0.0, 0.0, 300.0), Vec::<f64>::new());
    }

    // The presets: 12 columns give 11 gaps of two lines; the 3×3 grid two
    // lines each way.
    #[test]
    fn presets_make_their_guides() {
        let size = (1920.0, 1080.0);
        let twelve = guides(&Preset::Twelve.layout(size).expect("layout"), size);
        assert_eq!(twelve.len(), 22);
        assert!(twelve.iter().all(|(a, _)| *a == GuideAxis::Vertical));
        let grid = guides(&Preset::ThreeByThree.layout(size).expect("layout"), size);
        assert_eq!(
            grid,
            vec![
                (GuideAxis::Vertical, 640.0),
                (GuideAxis::Vertical, 1280.0),
                (GuideAxis::Horizontal, 360.0),
                (GuideAxis::Horizontal, 720.0),
            ]
        );
    }

    // «Personalizar» reads its fields, «18 px» and «18» alike.
    #[test]
    fn custom_reads_its_fields() {
        let card = Card {
            preset: Preset::Custom,
            columns: "2".into(),
            column_gap: "18 px".into(),
            ..Card::default()
        };
        assert_eq!(
            card.preview((218.0, 100.0)),
            vec![(GuideAxis::Vertical, 100.0), (GuideAxis::Vertical, 118.0)]
        );
    }
}
