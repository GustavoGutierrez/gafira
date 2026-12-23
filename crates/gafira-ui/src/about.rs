//! «Acerca de Gafira» (spec 163): the picture of the Startup screen, the
//! version, the licence and the updates, over whatever is open.

use egui::{Align, CornerRadius, Layout, Rect, RichText, Sense, Vec2, pos2, vec2};
use gafira_doc::msg::{Message, MessageKey};

use crate::shortcuts::{self, Held, Hold};
use crate::splash;
use crate::style::{DISPLAY, Theme};
use crate::text::Texts;
use crate::widgets;

const WIDTH: f32 = 600.0;
const PICTURE: f32 = 280.0;
const RADIUS: u8 = 16;

fn t(texts: &Texts, key: &'static str) -> String {
    texts.t(&Message {
        key: MessageKey(key),
        args: Vec::new(),
    })
}

/// The part of an image of `size` that fills a `width` × `height` box
/// without deforming, from its middle, as texture coordinates.
fn crop(size: (f32, f32), width: f32, height: f32) -> Rect {
    let scale = (width / size.0).max(height / size.1);
    let part = vec2(width / (size.0 * scale), height / (size.1 * scale));
    Rect::from_center_size(pos2(0.5, 0.5), part)
}

/// Draws the dialog; `true` once it is closed.
pub(crate) fn show(
    ctx: &egui::Context,
    theme: &Theme,
    texts: &Texts,
    version: &str,
    updates: &mut crate::updates::Updates,
) -> bool {
    let mut close = matches!(shortcuts::take_held(ctx), Some(Held::Escape));
    let frame = egui::Frame::popup(&ctx.style())
        .inner_margin(0.0)
        .corner_radius(f32::from(RADIUS));
    let modal = egui::Modal::new(egui::Id::new("help.about"))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(WIDTH);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let (rect, _) = ui.allocate_exact_size(vec2(WIDTH, PICTURE), Sense::hover());
            egui::Image::from_bytes("bytes://splash_screen.jpg", splash::IMAGE)
                .uv(crop(splash::IMAGE_SIZE, WIDTH, PICTURE))
                .corner_radius(CornerRadius {
                    nw: RADIUS,
                    ne: RADIUS,
                    sw: 0,
                    se: 0,
                })
                .paint_at(ui, rect);
            egui::Frame::NONE
                .inner_margin(egui::Margin::same(28))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    close |= body(ui, theme, texts, version, updates);
                });
        });
    close |= modal.backdrop_response.clicked();
    if !close {
        shortcuts::hold(ctx, Hold::Dialog);
    }
    close
}

fn body(
    ui: &mut egui::Ui,
    theme: &Theme,
    texts: &Texts,
    version: &str,
    updates: &mut crate::updates::Updates,
) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        let (logo, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        // Its ink panel is lost on a dark dialog: it stands on the light of
        // the brand, in both themes, as on the Startup screen.
        ui.painter()
            .rect_filled(logo, 12.0, crate::style::color32(theme.tokens.splash.panel));
        egui::Image::from_bytes("bytes://gafira-logo-symbol.svg", splash::SYMBOL)
            .paint_at(ui, logo.shrink(8.0));
        ui.add_space(14.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(t(texts, "app.name"))
                    .font(egui::FontId::new(
                        30.0,
                        egui::FontFamily::Name(DISPLAY.into()),
                    ))
                    .color(theme.c("text")),
            );
            ui.label(
                RichText::new(t(texts, "brand.slogan"))
                    .font(theme.font("body-sm"))
                    .color(theme.c("text.secondary")),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // As tall as its words, not as the row.
            ui.set_max_height(28.0);
            egui::Frame::NONE
                .fill(theme.c("secondary.bg"))
                .corner_radius(14.0)
                .inner_margin(egui::Margin::symmetric(12, 5))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(texts.t(&gafira_doc::msg!(
                            "splash.version",
                            version = Text(version.to_owned())
                        )))
                        .font(theme.font("ui-label"))
                        .color(theme.c("secondary.fg")),
                    );
                });
        });
    });
    ui.add_space(20.0);
    ui.label(
        RichText::new(t(texts, "help.license_text"))
            .font(theme.font("body-sm"))
            .color(theme.c("text.secondary")),
    );
    ui.add_space(20.0);
    updates.settings_rows(ui, theme, texts);
    ui.add_space(24.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (key, url) in [
            ("help.website", crate::help::WEBSITE),
            ("help.report", crate::help::ISSUES),
        ] {
            if widgets::quiet(ui, theme, t(texts, key)).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            close = widgets::secondary(ui, theme, t(texts, "keys.close")).clicked();
        });
    });
    close
}

#[cfg(test)]
mod tests {
    use super::*;

    // S163-10: the picture fills its box without deforming.
    #[test]
    fn s163_10_the_picture_is_not_deformed() {
        let part = crop(splash::IMAGE_SIZE, WIDTH, PICTURE);
        let shown = vec2(
            part.width() * splash::IMAGE_SIZE.0,
            part.height() * splash::IMAGE_SIZE.1,
        );
        assert!((shown.x / shown.y - WIDTH / PICTURE).abs() < 1e-3);
        assert!(Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)).contains_rect(part));
    }
}
