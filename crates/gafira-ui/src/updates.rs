//! Updates in the window (spec 131): the check at start, the card that
//! offers a newer version, its download and install with their progress,
//! and «Reiniciar ahora»; and the rows of Ajustes → Acerca de.
//!
//! The work runs on threads of its own (`gafira_platform::update`); this
//! module only polls them and draws.

use std::sync::Arc;
use std::sync::mpsc;

use egui::{Color32, RichText, Sense};
use gafira_doc::msg::{Message, MessageKey};
use gafira_ports::update::{Progress, Release, Step, UpdateError, UpdateService};

use crate::style::Theme;
use crate::text::Texts;
use crate::widgets;

/// Gafira's symbol, for the card.
const SYMBOL: &[u8] = include_bytes!("../../../assets/gafira-logo-symbol.svg");

fn t(texts: &Texts, key: &'static str) -> String {
    texts.t(&Message {
        key: MessageKey(key),
        args: Vec::new(),
    })
}

/// Where updates are.
enum State {
    /// Nothing known.
    Idle,
    /// The manifest is being read; `manual` when asked from Ajustes, which
    /// then says the outcome even when there is nothing new.
    Checking {
        answer: mpsc::Receiver<Result<Option<Release>, UpdateError>>,
        manual: bool,
    },
    /// This version is the latest (said in Ajustes after a check).
    UpToDate,
    /// The check failed (said in Ajustes after a check asked there).
    CheckFailed(UpdateError),
    /// A newer version, not yet downloaded.
    Available(Release),
    /// Its installer being downloaded and put in place.
    Installing {
        release: Release,
        progress: Arc<Progress>,
        done: mpsc::Receiver<Result<(), UpdateError>>,
    },
    /// In place: a restart starts it.
    Ready(Release),
    /// The install failed.
    Failed(Release, UpdateError),
}

/// What the card asks the window to do.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum UpdateAsk {
    /// Close Gafira; the new version starts once it has closed.
    Restart,
}

/// Updates for the window.
pub(crate) struct Updates {
    updater: Option<Arc<dyn UpdateService>>,
    state: State,
    /// The card is shown (not dismissed for this session).
    card: bool,
    /// The check at start already ran.
    started: bool,
}

impl Updates {
    /// The updates of this copy; `None` turns them off (tests, a build
    /// without a data folder).
    pub(crate) fn new(updater: Option<Arc<dyn UpdateService>>) -> Self {
        Self {
            updater,
            state: State::Idle,
            card: false,
            started: false,
        }
    }

    /// The check at start, once, unless the person turned it off.
    pub(crate) fn start(&mut self, ctx: &egui::Context) {
        if std::mem::replace(&mut self.started, true) {
            return;
        }
        if self.updater.as_ref().is_some_and(|u| u.prefs().check) {
            self.check(ctx, false);
        }
    }

    fn check(&mut self, ctx: &egui::Context, manual: bool) {
        let Some(updater) = self.updater.clone() else {
            return;
        };
        if matches!(
            self.state,
            State::Checking { .. } | State::Installing { .. } | State::Ready(_)
        ) {
            return;
        }
        let (send, answer) = mpsc::channel();
        let waker = ctx.clone();
        std::thread::spawn(move || {
            let _ = send.send(updater.check());
            waker.request_repaint();
        });
        self.state = State::Checking { answer, manual };
    }

    /// Polls the threads: the outcome of a check or of an install.
    pub(crate) fn pump(&mut self, ctx: &egui::Context) {
        let Some(updater) = self.updater.clone() else {
            return;
        };
        match &self.state {
            State::Checking { answer, manual } => {
                let manual = *manual;
                match answer.try_recv() {
                    Ok(Ok(Some(release))) => {
                        // A version set aside is not offered by the check at
                        // start; asked from Ajustes, it is.
                        if manual || updater.prefs().offers(&release, updater.current()) {
                            self.card = true;
                            self.state = State::Available(release);
                        } else {
                            self.state = State::Idle;
                        }
                    }
                    Ok(Ok(None)) => {
                        self.state = if manual { State::UpToDate } else { State::Idle };
                    }
                    Ok(Err(error)) => {
                        // A check at start that fails says nothing: the
                        // person may simply be offline.
                        eprintln!("updates: {error}");
                        self.state = if manual {
                            State::CheckFailed(error)
                        } else {
                            State::Idle
                        };
                    }
                    Err(mpsc::TryRecvError::Empty) => {}
                    Err(mpsc::TryRecvError::Disconnected) => self.state = State::Idle,
                }
            }
            State::Installing { release, done, .. } => match done.try_recv() {
                Ok(Ok(())) => {
                    self.card = true;
                    self.state = State::Ready(release.clone());
                }
                Ok(Err(error)) => {
                    eprintln!("updates: {error}");
                    self.card = true;
                    self.state = State::Failed(release.clone(), error);
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(150));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.state =
                        State::Failed(release.clone(), UpdateError::Failed("stopped".to_owned()));
                }
            },
            _ => {}
        }
    }

    fn install(&mut self, ctx: &egui::Context, release: Release) {
        let Some(updater) = self.updater.clone() else {
            return;
        };
        let progress = Arc::new(Progress::new());
        let (send, done) = mpsc::channel();
        let (working, wanted, waker) = (Arc::clone(&progress), release.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = send.send(updater.install_release(&wanted, &working));
            waker.request_repaint();
        });
        self.state = State::Installing {
            release,
            progress,
            done,
        };
    }

    /// The card over the window, unless another dialog is open (`blocked`)
    /// or it was dismissed.
    pub(crate) fn card(
        &mut self,
        ctx: &egui::Context,
        theme: &Theme,
        texts: &Texts,
        (blocked, unsaved): (bool, usize),
    ) -> Option<UpdateAsk> {
        let showing = matches!(
            self.state,
            State::Available(_) | State::Installing { .. } | State::Ready(_) | State::Failed(..)
        );
        if !self.card || !showing || blocked {
            return None;
        }
        let updater = self.updater.clone()?;
        let mut ask = None;
        let mut next: Option<Next> = None;
        let current = updater.current().to_owned();
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::new("updates.dim"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(110));
            });
        egui::Area::new(egui::Id::new("updates.card"))
            .order(egui::Order::Tooltip)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(screen.center())
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(theme.c("surface"))
                    .stroke(egui::Stroke::new(1.0, theme.c("border")))
                    .corner_radius(14.0)
                    .inner_margin(egui::Margin::same(24))
                    .show(ui, |ui| {
                        ui.set_width(440.0);
                        heading(ui, theme, texts, &self.state, &current);
                        ui.add_space(14.0);
                        next = self.card_body(ui, theme, texts, (updater.as_ref(), unsaved));
                    });
            });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape))
            && !matches!(self.state, State::Installing { .. })
        {
            next = Some(Next::Dismiss);
        }
        match next {
            Some(Next::Install(release)) => self.install(ctx, release),
            Some(Next::Download(page)) => ctx.open_url(egui::OpenUrl::new_tab(page)),
            Some(Next::Notes(url)) => ctx.open_url(egui::OpenUrl::new_tab(url)),
            Some(Next::Skip(version)) => {
                let mut prefs = updater.prefs();
                prefs.skipped = Some(version);
                if let Err(error) = updater.set_prefs(&prefs) {
                    eprintln!("updates: {error}");
                }
                self.card = false;
                self.state = State::Idle;
            }
            Some(Next::Dismiss) => self.card = false,
            Some(Next::Cancel) => {
                if let State::Installing {
                    progress, release, ..
                } = &self.state
                {
                    progress.cancel();
                    self.state = State::Available(release.clone());
                }
            }
            Some(Next::Restart(release)) => {
                updater.restart_after_exit(&release);
                ask = Some(UpdateAsk::Restart);
            }
            None => {}
        }
        ask
    }

    fn card_body(
        &self,
        ui: &mut egui::Ui,
        theme: &Theme,
        texts: &Texts,
        (updater, unsaved): (&dyn UpdateService, usize),
    ) -> Option<Next> {
        let mut next = None;
        let line = |ui: &mut egui::Ui, text: String| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .font(theme.font("body"))
                        .color(theme.c("text.secondary")),
                )
                .wrap(),
            );
        };
        match &self.state {
            State::Available(release) => {
                let own = updater.can_install(release);
                line(
                    ui,
                    t(
                        texts,
                        if own {
                            "updates.available_text"
                        } else {
                            "updates.available_manual"
                        },
                    ),
                );
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    let first = if own {
                        t(texts, "updates.install")
                    } else {
                        t(texts, "updates.download")
                    };
                    if widgets::primary(ui, theme, first).clicked() {
                        next = Some(if own {
                            Next::Install(release.clone())
                        } else {
                            Next::Download(release.page.clone())
                        });
                    }
                    if widgets::secondary(ui, theme, t(texts, "updates.notes")).clicked() {
                        next = Some(Next::Notes(release.notes.clone()));
                    }
                    if widgets::secondary(ui, theme, t(texts, "updates.later")).clicked() {
                        next = Some(Next::Dismiss);
                    }
                });
                ui.add_space(10.0);
                if link(ui, theme, t(texts, "updates.skip")).clicked() {
                    next = Some(Next::Skip(release.version.clone()));
                }
            }
            State::Installing { progress, .. } => {
                let (done, total) = progress.bytes();
                let step = progress.step();
                let doing = match step {
                    Step::Downloading => t(texts, "updates.downloading"),
                    Step::Checking => t(texts, "updates.checking_file"),
                    Step::Installing => t(texts, "updates.installing"),
                };
                line(ui, doing);
                ui.add_space(10.0);
                let share = if step == Step::Downloading && total > 0 {
                    done as f32 / total as f32
                } else {
                    1.0
                };
                ui.add(
                    egui::ProgressBar::new(share)
                        .desired_height(10.0)
                        .fill(theme.c("accent"))
                        .corner_radius(5.0)
                        .animate(step != Step::Downloading),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("{} / {}", megabytes(done), megabytes(total)))
                        .font(theme.font("caption"))
                        .color(theme.c("text.secondary")),
                );
                ui.add_space(14.0);
                // A file being put in place is not stopped half way.
                ui.add_enabled_ui(step == Step::Downloading, |ui| {
                    if widgets::secondary(ui, theme, t(texts, "updates.cancel")).clicked() {
                        next = Some(Next::Cancel);
                    }
                });
            }
            State::Ready(release) => {
                line(ui, t(texts, "updates.ready_text"));
                // Restarting closes the projects: say so while some have
                // changes not saved.
                if unsaved > 0 {
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(texts.t(&gafira_doc::msg!(
                                "updates.unsaved",
                                count = Count(unsaved as u64)
                            )))
                            .font(theme.font("body"))
                            .color(theme.c("warning.fg")),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    if widgets::primary(ui, theme, t(texts, "updates.restart")).clicked() {
                        next = Some(Next::Restart(release.clone()));
                    }
                    if widgets::secondary(ui, theme, t(texts, "updates.later")).clicked() {
                        next = Some(Next::Dismiss);
                    }
                });
            }
            State::Failed(release, error) => {
                line(ui, failure_text(texts, error));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(error.to_string())
                        .font(theme.font("caption"))
                        .color(theme.c("text.secondary")),
                );
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    if widgets::primary(ui, theme, t(texts, "updates.retry")).clicked() {
                        next = Some(Next::Install(release.clone()));
                    }
                    if widgets::secondary(ui, theme, t(texts, "updates.download")).clicked() {
                        next = Some(Next::Download(release.page.clone()));
                    }
                    if widgets::secondary(ui, theme, t(texts, "updates.later")).clicked() {
                        next = Some(Next::Dismiss);
                    }
                });
            }
            _ => {}
        }
        next
    }

    /// The rows of Ajustes → Acerca de: the check at start on or off, «Buscar
    /// actualizaciones» and what the last check found.
    /// Whether the card of a new version is asked for.
    pub(crate) fn card_open(&self) -> bool {
        self.card
    }

    pub(crate) fn settings_rows(&mut self, ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
        let Some(updater) = self.updater.clone() else {
            return;
        };
        let mut prefs = updater.prefs();
        ui.horizontal(|ui| {
            if widgets::toggle(ui, theme, &mut prefs.check).changed()
                && let Err(error) = updater.set_prefs(&prefs)
            {
                eprintln!("updates: {error}");
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(t(texts, "updates.check_at_start"))
                    .font(theme.font("body"))
                    .color(theme.c("text")),
            );
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let busy = matches!(
                self.state,
                State::Checking { .. } | State::Installing { .. }
            );
            let clicked = ui
                .add_enabled_ui(!busy, |ui| {
                    widgets::secondary(ui, theme, t(texts, "updates.check_now")).clicked()
                })
                .inner;
            if clicked {
                // A version set aside is offered when asked for.
                self.state = State::Idle;
                self.check(ui.ctx(), true);
            }
            ui.add_space(10.0);
            let said = match &self.state {
                State::Checking { .. } => Some(t(texts, "updates.checking")),
                State::UpToDate => Some(t(texts, "updates.up_to_date")),
                State::CheckFailed(error) => Some(failure_text(texts, error)),
                State::Available(release)
                | State::Ready(release)
                | State::Installing { release, .. }
                | State::Failed(release, _) => Some(texts.t(&gafira_doc::msg!(
                    "updates.found",
                    version = Text(release.version.clone())
                ))),
                State::Idle => None,
            };
            if let Some(said) = said {
                ui.label(
                    RichText::new(said)
                        .font(theme.font("body-sm"))
                        .color(theme.c("text.secondary")),
                );
            }
        });
        // A known update opens its card again from here.
        if matches!(
            self.state,
            State::Available(_) | State::Ready(_) | State::Failed(..)
        ) && !self.card
        {
            ui.add_space(8.0);
            if link(ui, theme, t(texts, "updates.show")).clicked() {
                self.card = true;
            }
        }
    }
}

/// What a click on the card does.
enum Next {
    Install(Release),
    Download(String),
    Notes(String),
    Skip(String),
    Dismiss,
    Cancel,
    Restart(Release),
}

/// The title of the card and the two versions under it.
fn heading(ui: &mut egui::Ui, theme: &Theme, texts: &Texts, state: &State, current: &str) {
    let (key, version) = match state {
        State::Available(r) | State::Installing { release: r, .. } => ("updates.title", r),
        State::Ready(r) => ("updates.ready_title", r),
        State::Failed(r, _) => ("updates.failed_title", r),
        _ => return,
    };
    ui.horizontal(|ui| {
        // The symbol: the horizontal logo is for dark backgrounds.
        let (logo, _) = ui.allocate_exact_size(egui::Vec2::splat(32.0), Sense::hover());
        egui::Image::from_bytes("bytes://gafira-logo-symbol.svg", SYMBOL).paint_at(ui, logo);
        ui.add_space(10.0);
        ui.label(
            RichText::new(t(texts, "updates.badge"))
                .font(theme.font("caption"))
                .color(theme.c("primary.fg"))
                .background_color(theme.c("primary.bg")),
        );
    });
    ui.add_space(12.0);
    ui.label(
        RichText::new(t(texts, key))
            .font(theme.font("h3"))
            .color(theme.c("text")),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new(texts.t(&gafira_doc::msg!(
            "updates.versions",
            from = Text(current.to_owned()),
            to = Text(version.version.clone())
        )))
        .font(theme.font("body"))
        .color(theme.c("text.secondary")),
    );
}

/// What went wrong, in plain words.
fn failure_text(texts: &Texts, error: &UpdateError) -> String {
    t(
        texts,
        match error {
            UpdateError::Offline => "updates.error_offline",
            UpdateError::Damaged => "updates.error_damaged",
            UpdateError::Write(_) => "updates.error_write",
            UpdateError::Cancelled => "updates.error_cancelled",
            UpdateError::Signature | UpdateError::Invalid(_) => "updates.error_manifest",
            UpdateError::Failed(_) => "updates.error_other",
        },
    )
}

/// `bytes` in MB with one decimal.
fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
}

/// A quiet text button.
fn link(ui: &mut egui::Ui, theme: &Theme, text: String) -> egui::Response {
    let response = ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(theme.font("body-sm"))
                .color(theme.c("text.secondary"))
                .underline(),
        )
        .sense(Sense::click()),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s131_06_sizes_read_in_megabytes() {
        assert_eq!(megabytes(0), "0.0 MB");
        assert_eq!(megabytes(129_096_184), "129.1 MB");
    }

    #[test]
    fn s131_06_without_an_updater_nothing_is_checked_or_shown() {
        let ctx = egui::Context::default();
        let mut updates = Updates::new(None);
        updates.start(&ctx);
        updates.pump(&ctx);
        assert!(matches!(updates.state, State::Idle));
        assert!(!updates.card);
    }
}
