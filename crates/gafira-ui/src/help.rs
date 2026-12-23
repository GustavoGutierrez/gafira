//! «Ayuda» of the top bar (owner request): the keyboard shortcuts, the
//! licences of Gafira and of what it ships, the website, reporting a
//! problem and «Acerca de».

use egui::RichText;
use gafira_doc::msg::{Message, MessageKey};

use crate::shortcuts::{self, Held, Hold, Keymap};
use crate::style::Theme;
use crate::text::Texts;

/// The website of Gafira.
pub(crate) const WEBSITE: &str = "https://gafira.com";

/// Where problems are reported.
pub(crate) const ISSUES: &str = "https://github.com/GustavoGutierrez/gafira/issues";

/// The notice of the third-party works Gafira ships, and its own licence.
const NOTICES: &str = include_str!("../../../THIRD_PARTY_NOTICES.md");
const LICENSE: &str = include_str!("../../../LICENSE");

/// A dialog of «Ayuda».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dialog {
    Shortcuts,
    Notices,
}

fn t(texts: &Texts, key: &'static str) -> String {
    texts.t(&Message {
        key: MessageKey(key),
        args: Vec::new(),
    })
}

/// Draws `dialog`, if any, over the window; it closes with its button or a
/// click outside it. The shortcuts, when the person changed them.
pub(crate) fn show(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &Texts,
    dialog: &mut Option<Dialog>,
    keys: &mut crate::shortcuts_dialog::View,
) -> Option<Keymap> {
    match (*dialog)? {
        Dialog::Shortcuts => {
            let map = shortcuts::current(ctx);
            let out = crate::shortcuts_dialog::show(ctx, theme, texts, keys, &map);
            if out.close {
                *dialog = None;
            }
            return out.map;
        }
        Dialog::Notices => {}
    }
    let title = t(texts, "help.notices");
    let mut open = !matches!(shortcuts::take_held(ctx), Some(Held::Escape));
    let screen = ctx.content_rect();
    egui::Window::new(title)
        .id(egui::Id::new("help.dialog"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .fixed_size(egui::vec2(
            560.0_f32.min(screen.width() - 80.0),
            (screen.height() - 160.0).max(240.0),
        ))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| notices(ui, theme, texts));
        });
    if open {
        shortcuts::hold(ctx, Hold::Dialog);
    } else {
        *dialog = None;
    }
    None
}

/// The licence of Gafira and the notice of what it ships.
fn notices(ui: &mut egui::Ui, theme: &Theme, texts: &Texts) {
    ui.label(
        RichText::new(t(texts, "help.license_title"))
            .font(theme.font("ui-label"))
            .color(theme.c("text")),
    );
    ui.label(
        RichText::new(t(texts, "help.license_text"))
            .font(theme.font("body-sm"))
            .color(theme.c("text.secondary")),
    );
    egui::CollapsingHeader::new(t(texts, "help.license_full"))
        .id_salt("help.license")
        .show(ui, |ui| {
            ui.label(RichText::new(LICENSE).font(theme.font("caption")));
        });
    ui.add_space(12.0);
    ui.label(RichText::new(NOTICES).font(theme.font("body-sm")));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Owner request: the licence and the notice Gafira ships are the files
    // of the repository, whole.
    #[test]
    fn the_notices_are_the_files_of_the_repository() {
        assert!(LICENSE.contains("GNU GENERAL PUBLIC LICENSE"));
        assert!(NOTICES.contains("Open Font License"));
        assert!(WEBSITE.starts_with("https://") && ISSUES.starts_with("https://"));
    }
}
