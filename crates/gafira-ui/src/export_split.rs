//! «Dividir por guías» of «Exportar» (spec 156): one file per area the
//! guides mark on the page. Which pieces go out, under what names and into
//! what folder; the preview with its numbers and the list. The document is
//! never changed, but for the guides «Dividir» makes when there are none.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use egui::RichText;
use gafira_doc::flow::Flow;
use gafira_doc::{Guide, GuideAxis, GuideSet, PageId};
use gafira_edit::{Property, SetProperty};
use gafira_engine::Gafira;
use gafira_geom::{Length, Rect, Unit};
use gafira_ports::export::ExportPiece;

use crate::charts::plain;
use crate::guide_panel::{self, Sheet};
use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// The longest side of an image, as the image formats write it (D-71).
pub(crate) const MOST: u32 = 16_384;

/// Why the pieces cannot go out as they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Problem {
    /// No guide cuts the page.
    NoGuides,
    /// Nothing is chosen.
    NoneChosen,
    /// A name is empty or another file has it.
    Names,
    /// A piece is thinner than a pixel at this scale.
    Thin,
    /// A piece is past the limit of the image formats.
    Large,
}

impl Problem {
    /// What the dialog says; the first two are plain from the rest of it.
    fn key(self) -> Option<&'static str> {
        match self {
            Self::NoGuides | Self::NoneChosen => None,
            Self::Names => Some("export.split_names"),
            Self::Thin => Some("export.split_thin"),
            Self::Large => Some("export.split_large"),
        }
    }
}

/// One area of the page.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Piece {
    /// In px of page.
    pub(crate) area: Rect,
    pub(crate) chosen: bool,
    /// The name of its file, without extension, as the person types it.
    pub(crate) name: String,
}

/// The choices of «Dividir por guías».
#[derive(Clone, Debug, Default)]
pub(crate) struct Split {
    pub(crate) on: bool,
    pub(crate) pieces: Vec<Piece>,
    /// «Incluir página completa».
    pub(crate) whole: bool,
    /// The name of the design: the names come from it.
    base: String,
    pub(crate) folder: Option<PathBuf>,
    /// The files the person was told are there already, and how many.
    told: Option<(Vec<PathBuf>, usize)>,
    /// Columns and rows of «Dividir»; `None` until the page is known.
    by: Option<(u32, u32)>,
    /// The sections of the page, how wide it is and the shape of the pieces
    /// to cut them into (spec 177).
    flow: Option<Flow>,
    width: f64,
    shape: usize,
}

/// The cut asked for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Cut {
    /// Equal columns and rows.
    Even((u32, u32)),
    /// At these heights, between sections.
    At(Vec<f64>),
}

/// The shapes a piece of a carousel has at most: its height over its width.
const SHAPES: [(&str, f64); 3] = [("1:1", 1.0), ("4:5", 1.25), ("9:16", 16.0 / 9.0)];

impl Split {
    /// The pieces of `sheet`, all chosen, named after `base`. The choices
    /// stay while the cut is the same.
    pub(crate) fn sync(&mut self, sheet: &Sheet<'_>, base: &str, flow: Option<&Flow>) {
        self.by
            .get_or_insert_with(|| guide_panel::suggested(sheet.size));
        self.flow = flow.cloned();
        self.width = sheet.size.0;
        let areas = sheet.areas();
        if self.base == base && areas.iter().eq(self.pieces.iter().map(|p| &p.area)) {
            return;
        }
        base.clone_into(&mut self.base);
        let least = if flow.is_some() { 3 } else { 2 };
        let digits = areas.len().to_string().len().max(least);
        self.pieces = areas
            .into_iter()
            .enumerate()
            .map(|(at, area)| Piece {
                area,
                chosen: true,
                name: format!("{base}_{:0digits$}", at + 1),
            })
            .collect();
    }

    pub(crate) fn chosen(&self) -> usize {
        self.pieces.iter().filter(|p| p.chosen).count()
    }

    /// The files that go out, in order; the whole page, last. `scale` is
    /// that of an image format, and `full` the pixels of the page at it.
    pub(crate) fn files(
        &self,
        scale: Option<(f64, (u32, u32))>,
    ) -> Result<Vec<ExportPiece>, Problem> {
        if self.pieces.len() < 2 {
            return Err(Problem::NoGuides);
        }
        if self.chosen() == 0 {
            return Err(Problem::NoneChosen);
        }
        let mut out: Vec<ExportPiece> = self
            .pieces
            .iter()
            .filter(|p| p.chosen)
            .map(|p| ExportPiece {
                name: gafira_bulk::sanitize(&p.name),
                area: Some(p.area),
            })
            .collect();
        if self.whole {
            out.push(ExportPiece {
                name: self.base.clone(),
                area: None,
            });
        }
        // Without case, as some systems compare names.
        let mut taken = BTreeSet::new();
        if out
            .iter()
            .any(|p| p.name.is_empty() || !taken.insert(p.name.to_lowercase()))
        {
            return Err(Problem::Names);
        }
        if let Some((scale, full)) = scale {
            for piece in &out {
                let px = piece.pixels(scale, full).ok_or(Problem::Thin)?;
                if px.width() > MOST || px.height() > MOST {
                    return Err(Problem::Large);
                }
            }
        }
        Ok(out)
    }

    /// Whether `paths` can be written: none is there, or the person was told
    /// of these same ones and went on.
    pub(crate) fn may_write(&mut self, paths: Vec<PathBuf>) -> bool {
        if self.told.as_ref().is_some_and(|(told, _)| *told == paths) {
            return true;
        }
        let there = paths.iter().filter(|path| path.exists()).count();
        self.told = (there > 0).then_some((paths, there));
        there == 0
    }

    /// How many files the next «Exportar» replaces, once told.
    fn replaces(&self, paths: Option<&[PathBuf]>) -> Option<usize> {
        let (told, there) = self.told.as_ref()?;
        (paths == Some(told.as_slice())).then_some(*there)
    }

    /// The text of the button that exports.
    pub(crate) fn action(&self, texts: &Texts, paths: Option<&[PathBuf]>) -> String {
        if self.replaces(paths).is_some() {
            return plain(texts, "export.split_replace_action");
        }
        let count = self.chosen() as u64;
        texts.t(&if self.whole {
            gafira_doc::msg!("export.split_action_whole", count = Count(count))
        } else {
            gafira_doc::msg!("export.split_action", count = Count(count))
        })
    }

    /// Under the options: the whole page, the folder, and what is wrong.
    pub(crate) fn rows(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        problem: Option<Problem>,
        paths: Option<&[PathBuf]>,
    ) -> bool {
        let name = |ui: &mut egui::Ui, key| {
            ui.label(RichText::new(plain(texts, key)).font(theme.font("ui-label")));
        };
        name(ui, "export.split_whole");
        widgets::toggle(ui, theme, &mut self.whole);
        ui.end_row();
        name(ui, "export.split_folder");
        let mut choose = false;
        ui.horizontal(|ui| {
            let (text, key) = match &self.folder {
                Some(folder) => (
                    folder.file_name().map_or_else(
                        || folder.display().to_string(),
                        |n| n.to_string_lossy().into_owned(),
                    ),
                    "export.split_change",
                ),
                None => (
                    plain(texts, "export.split_no_folder"),
                    "export.split_choose",
                ),
            };
            choose = widgets::quiet(ui, theme, plain(texts, key)).clicked();
            let label = ui.add(
                egui::Label::new(RichText::new(text).color(theme.c("text.secondary"))).truncate(),
            );
            if let Some(folder) = &self.folder {
                label.on_hover_text(folder.display().to_string());
            }
        });
        ui.end_row();
        let told = self.replaces(paths).map(|there| {
            texts.t(&gafira_doc::msg!(
                "export.split_replace",
                count = Count(there as u64)
            ))
        });
        let wrong = problem.and_then(Problem::key).map(|key| plain(texts, key));
        if let Some(text) = wrong.or(told) {
            ui.label("");
            let label =
                ui.add(egui::Label::new(RichText::new(text).color(theme.c("error.fg"))).wrap());
            guide_panel::live(ui, label.id);
            ui.end_row();
        }
        choose
    }

    /// The pieces over the page drawn at `at`: their limits and numbers,
    /// dimmed when they stay. A click on one switches it.
    pub(crate) fn over_preview(
        &mut self,
        (painter, theme): (&egui::Painter, &Theme),
        (at, size): (egui::Rect, (f64, f64)),
        clicked: Option<egui::Pos2>,
    ) {
        let on_screen = |area: &Rect| {
            let x = |v: f64| at.min.x + (v / size.0) as f32 * at.width();
            let y = |v: f64| at.min.y + (v / size.1) as f32 * at.height();
            egui::Rect::from_min_max(
                egui::pos2(x(area.x0), y(area.y0)),
                egui::pos2(x(area.x1), y(area.y1)),
            )
        };
        if self.pieces.len() < 2 {
            return;
        }
        for (index, piece) in self.pieces.iter_mut().enumerate() {
            let rect = on_screen(&piece.area);
            if clicked.is_some_and(|p| rect.contains(p)) {
                piece.chosen = !piece.chosen;
            }
            if !piece.chosen {
                painter.rect_filled(rect, 0.0, theme.c("surface").gamma_multiply(0.75));
            }
            let line = egui::Stroke::new(1.0, theme.c("canvas.guide"));
            painter.rect_stroke(rect, 0.0, line, egui::StrokeKind::Middle);
            let radius = 10.0_f32.min(rect.width() / 2.0).min(rect.height() / 2.0);
            if radius < 5.0 {
                continue;
            }
            let (fill, ink) = if piece.chosen {
                (theme.c("primary.bg"), theme.c("primary.fg"))
            } else {
                (theme.c("surface"), theme.c("text.secondary"))
            };
            painter.circle(rect.center(), radius, fill, egui::Stroke::new(1.0, ink));
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                (index + 1).to_string(),
                egui::FontId::proportional(radius * 1.1),
                ink,
            );
        }
    }

    /// «Cortar entre secciones», and what to do with one that is taller than
    /// a piece: that is for the person to say (S177-15).
    fn sections(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) -> Option<Cut> {
        let flow = self.flow.as_ref().filter(|f| f.sections.len() > 1)?;
        let mut cut = None;
        ui.horizontal(|ui| {
            let label = ui.label(plain(texts, "export.sections_shape"));
            egui::ComboBox::from_id_salt("export.shape")
                .width(70.0)
                .selected_text(SHAPES[self.shape].0)
                .show_ui(ui, |ui| {
                    for (at, (name, _)) in SHAPES.iter().enumerate() {
                        ui.selectable_value(&mut self.shape, at, *name);
                    }
                })
                .response
                .labelled_by(label.id);
        });
        let most = self.width * SHAPES[self.shape].1;
        let taller = flow.taller(most);
        if taller.is_empty() {
            if widgets::quiet(ui, theme, plain(texts, "export.sections_cut")).clicked() {
                cut = Some(Cut::At(flow.cuts(most)));
            }
        } else {
            let names: Vec<String> = taller
                .iter()
                .map(|at| crate::sections_panel::name_of(texts, flow, *at))
                .collect();
            let text = texts.t(&gafira_doc::msg::Message {
                key: gafira_doc::msg::MessageKey("export.sections_taller"),
                args: vec![("names", gafira_doc::msg::MsgArg::Text(names.join(", ")))],
            });
            let text = RichText::new(text).font(theme.font("body-sm"));
            widgets::note(ui, crate::icons::Icon::Warning, text, theme.c("text"));
            ui.horizontal_wrapped(|ui| {
                if widgets::quiet(ui, theme, plain(texts, "export.sections_whole")).clicked() {
                    cut = Some(Cut::At(flow.cuts(most)));
                }
                if widgets::quiet(ui, theme, plain(texts, "export.sections_part")).clicked() {
                    cut = Some(Cut::At(flow.parted(most)));
                }
            });
        }
        ui.add_space(8.0);
        cut
    }

    /// Under the preview: the pieces with their names, or the way to make
    /// them when no guide cuts the page. The columns and rows to make.
    pub(crate) fn list(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        pixels: impl Fn(&Rect) -> (u64, u64),
    ) -> Option<Cut> {
        if let Some(cut) = self.sections(ui, theme, texts) {
            return Some(cut);
        }
        if self.pieces.len() < 2 {
            ui.add(egui::Label::new(plain(texts, "export.split_none")).wrap());
            let by = self.by.get_or_insert((2, 1));
            guide_panel::steppers(ui, theme, texts, by);
            let make = ui.add_enabled_ui(*by != (1, 1), |ui| {
                widgets::primary(ui, theme, plain(texts, "export.split_make"))
            });
            return make.inner.clicked().then_some(Cut::Even(*by));
        }
        let total = ui.label(
            RichText::new(texts.t(&gafira_doc::msg!(
                "export.split_total",
                selected = Int(self.chosen() as i64),
                count = Count(self.pieces.len() as u64)
            )))
            .color(theme.c("text.secondary")),
        );
        guide_panel::live(ui, total.id);
        ui.horizontal(|ui| {
            for (key, on) in [("export.split_all", true), ("export.split_clear", false)] {
                if widgets::quiet(ui, theme, plain(texts, key)).clicked() {
                    for piece in &mut self.pieces {
                        piece.chosen = on;
                    }
                }
            }
        });
        egui::ScrollArea::vertical()
            .id_salt("export.pieces")
            .max_height(190.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (index, piece) in self.pieces.iter_mut().enumerate() {
                    let (w, h) = pixels(&piece.area);
                    let number = index as u64 + 1;
                    // Rows as tall as their field, so the names are centred.
                    ui.spacing_mut().interact_size.y = 33.0;
                    ui.horizontal(|ui| {
                        let text = texts.t(&gafira_doc::msg!(
                            "export.split_piece",
                            number = Count(number),
                            width = Count(w),
                            height = Count(h)
                        ));
                        ui.checkbox(&mut piece.chosen, text);
                        let spoken = texts.t(&gafira_doc::msg!(
                            "export.split_name",
                            number = Count(number)
                        ));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(12.0);
                            let field = ui.add_enabled(
                                piece.chosen,
                                widgets::field(&mut piece.name, String::new()).desired_width(130.0),
                            );
                            ui.ctx().accesskit_node_builder(field.id, |node| {
                                node.set_label(spoken);
                            });
                        });
                    });
                }
            });
        None
    }
}

/// Cuts the page with new guides, one undo step. Equal parts go on every
/// page; the cuts between sections are of the `page` that has them.
pub(crate) fn cut(engine: &mut Gafira, sheet: &Sheet<'_>, page: PageId, cut: &Cut) {
    let ys = match cut {
        Cut::Even(by) => {
            let set = guide_panel::evenly(sheet.guides, sheet.size, *by, sheet.dpi);
            return guide_panel::set_guides(engine, &set);
        }
        Cut::At(ys) => ys,
    };
    let guides = Property::Guides(between(sheet, ys));
    let command = SetProperty::page(page, guides, None);
    if let Err(error) = engine.edit().execute(Box::new(command)) {
        eprintln!("guides: {error}");
    }
}

/// The guides of `sheet` with these cuts in place of the ones across that
/// are not locked.
fn between(sheet: &Sheet<'_>, ys: &[f64]) -> GuideSet {
    let stays = |g: &&Guide| g.locked || g.axis == GuideAxis::Vertical;
    let mut set = GuideSet(sheet.guides.0.iter().filter(stays).copied().collect());
    set.0.extend(ys.iter().map(|y| Guide {
        axis: GuideAxis::Horizontal,
        position: Length::new(*y, Unit::Px),
        locked: false,
    }));
    set
}

/// The name the files take from the project at `path`.
pub(crate) fn base_name(path: Option<&Path>) -> String {
    crate::files::project_name(path)
        .map(|name| gafira_bulk::sanitize(&name))
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Gafira".to_owned())
}
