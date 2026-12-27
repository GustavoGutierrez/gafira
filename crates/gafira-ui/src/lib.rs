//! Layer-4 adapter `gafira-ui` (02 §2.1, spec 017): the egui/eframe desktop
//! shell of Gafira.
//!
//! This first delivery draws the Startup screen (03 §7.10, D-09), Inicio
//! (03 §7.2) and the regions of the Design editor (03 §7.1, §7.3) with the
//! tokens of `gafira-theme` and the texts of `gafira-i18n`. Every visible text
//! comes from the catalogs by key (ARQ-97); no colour is written in code.
//! Since spec 018 the editor runs on the engine's Facade: «Empezar a
//! diseñar» creates the document, the canvas draws its snapshot, and undo,
//! redo and «Añadir página» go through `EditService` (02 §5.5).

#![forbid(unsafe_code)]

mod about;
mod app_icon;
mod arrange;
mod artistic_panel;
mod brand;
mod brand_panel;
mod brand_screen;
mod brushes;
mod bulk;
mod bulk_export;
mod bulk_files;
mod bulk_run;
mod bundled_mockups;
mod canvas;
mod chart_axis;
mod chart_templates;
mod charts;
mod clipboard;
mod collage;
mod color_field;
mod colors;
mod create;
mod crop;
mod data_grid;
mod data_link;
mod design_art;
pub mod design_fit;
mod design_resize;
mod design_sizes;
mod design_themes;
mod diagrams;
mod dialogs;
mod draw;
mod editor;
mod elements;
mod emoji_library;
mod equations;
mod eraser;
mod export;
mod export_desk;
mod export_split;
mod eyedropper;
mod figures;
mod files;
mod finish_panel;
mod finished;
mod format;
mod frames;
mod fusion_panel;
mod gems;
mod gradient_edit;
mod gradients;
mod group;
mod guide_layout;
mod guide_panel;
mod help;
mod home;
mod icon_library;
mod icons;
mod illustrations;
mod image_panel;
mod layer_rows;
mod layers;
mod library;
mod lines;
mod looks;
mod magnet;
mod mockups;
mod model3d;
mod motions;
mod outline_panel;
mod pack_dialog;
mod pack_panel;
mod pack_signature;
mod packs;
mod page_grid;
mod page_match;
mod page_shots;
mod page_strip;
mod paint;
mod pairings;
mod paper_frames;
mod path_tools;
mod pdf_import;
mod pen;
mod pen_fit;
mod people_panel;
mod perspective;
mod photos;
mod picture;
mod pop_panel;
mod poster;
mod present;
mod present_ink;
mod present_motion;
mod presets;
mod print;
mod qr;
mod recent;
mod recolor;
mod relief_panel;
mod resize;
mod rotation;
mod ruler;
mod saving;
mod sections_panel;
mod selection;
mod settings;
mod shades_panel;
mod shadow_panel;
mod shapes;
mod sheets;
mod shell;
mod shortcuts;
mod shortcuts_dialog;
mod slider;
mod soften_panel;
mod spell;
mod spell_ui;
mod splash;
mod style;
mod symbol_library;
mod system_fonts;
mod table_templates;
mod tables;
mod tabs;
mod template_fit;
mod template_panel;
mod templates;
mod text;
mod text_effects;
mod textbox;
mod texture_panel;
mod theme_panel;
mod transfer;
mod transitions;
mod updates;
mod vector_ops;
mod versions;
mod vintage_frames;
mod vision;
mod widgets;
mod zones;
mod zoom;

pub use brand::{
    BRAND_TAG, BrandColor, BrandFiles, BrandKit, BrandPalette, BrandStore, BrandTextStyle,
    KIT_EXTENSION, KitError, new_id as new_kit_id, parse_hex as parse_brand_hex,
    template_meta as brand_template_meta,
};
pub use data_link::DataPlaces;
pub use diagrams::DiagramStore;
pub use export::{ExportPresets, PresetValue};
pub use library::{LibraryEntry, LibraryStore};
pub use pack_signature::{
    PackSigner, SIGNATURE_PATH as PACK_SIGNATURE_PATH, TRUSTED_KEYS as PACK_TRUSTED_KEYS,
    TrustedKey as PackTrustedKey, signed_message as pack_signed_message,
    signed_path as pack_signed_path, signer as pack_signer,
};
pub use packs::{
    ContentFit as PackContentFit, DeviceScreen as PackDeviceScreen, InstalledPack, PACK_EXTENSION,
    PACK_THUMBNAIL, PackInspection, PackManifest, PackProblem, PackProgress, PackStore, PackUse,
    Version as PackVersion, asset_problems as pack_asset_problems,
    file_problems as pack_file_problems, manifest_problems as pack_manifest_problems,
    safe_path as pack_safe_path, sha256 as pack_sha256,
    thumbnail_problems as pack_thumbnail_problems,
};
pub use recent::{RecentProject, RecentStore, RecentThumbnail};
pub use shell::{EngineFactory, OpenRequests, OpenWaker, ShowInFolder, UiConfig, run};
pub use system_fonts::{SystemFont, SystemFonts};
pub use templates::{TemplateListing, TemplateStore};

/// The guides a page of the size named `key` starts with in «Crear un
/// diseño» (spec 076): the folds, locked, and the safe margins. The
/// templates of that size carry the same ones (spec 091).
#[must_use]
pub fn size_guides(key: &str) -> Option<gafira_doc::GuideSet> {
    design_sizes::by_key(key).map(design_sizes::DesignSize::guides)
}

/// The line icon of the Iconos panel named `name` (Tabler) as the one
/// shape the panel adds, and its proportions (width over height), for the
/// generator of the templates.
#[must_use]
pub fn icon_geometry(name: &str) -> Option<(gafira_doc::ShapeGeometry, f64)> {
    let icon = icon_library::library()
        .icons
        .iter()
        .find(|icon| icon.name == name)?;
    let svg = icon.svg(icon_library::Style::Line, "#000000")?;
    let drawing = gafira_io_vector::svg_drawing_outlined(svg.as_bytes()).ok()?;
    let shape = gafira_io_vector::as_one_shape(&drawing)?;
    let (_, _, w, h) = shape.bounds;
    (w > 0.0 && h > 0.0).then(|| (gafira_doc::ShapeGeometry::Path(shape.path), w / h))
}

/// The shape of the Formas panel whose key is `key` and its proportions
/// (width over height), for the generator of the templates (spec 098).
#[must_use]
pub fn piece_geometry(key: &str) -> Option<(gafira_doc::ShapeGeometry, f64)> {
    shapes::Piece::ALL
        .iter()
        .find(|piece| piece.key() == key)
        .map(|piece| (piece.geometry(), piece.aspect()))
}
