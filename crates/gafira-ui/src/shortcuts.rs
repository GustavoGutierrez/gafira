//! The keyboard shortcuts and the ones the person chose (spec 163).
//!
//! Every screen handles an action by its default keys. [`filter`] runs on
//! the raw input before anything sees it: the keys a person chose become
//! the default ones, and a default that was moved away does nothing. So
//! the handlers, the menus and the tooltips keep naming the defaults.

use std::collections::BTreeMap;
use std::sync::Arc;

use egui::{Event, Key, KeyboardShortcut, Modifiers, RawInput};

use crate::vector_ops::VectorOp;

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::COMMAND
};
const ALT_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..Modifiers::ALT
};
const CTRL_ALT: Modifiers = Modifiers {
    alt: true,
    ..Modifiers::COMMAND
};
const SHIFT: Modifiers = Modifiers::SHIFT;
const ALT: Modifiers = Modifiers::ALT;
const BARE: Modifiers = Modifiers::NONE;

const fn on(modifiers: Modifiers, key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(modifiers, key)
}

pub(crate) const UNDO: KeyboardShortcut = on(CTRL, Key::Z);
pub(crate) const REDO: KeyboardShortcut = on(CTRL_SHIFT, Key::Z);
/// Presentar en pantalla completa (spec 101).
pub(crate) const PRESENT: KeyboardShortcut = on(CTRL_ALT, Key::P);
/// Fold both side panels away, or bring them back (owner request).
pub(crate) const PANELS: KeyboardShortcut = on(CTRL, Key::Period);
/// «Atajos de teclado» of «Ayuda» (owner request).
pub(crate) const HELP_KEYS: KeyboardShortcut = on(CTRL, Key::Slash);
/// The tabs (spec 111): the next, the one before, close.
pub(crate) const TAB_NEXT: KeyboardShortcut = on(CTRL, Key::Tab);
pub(crate) const TAB_BACK: KeyboardShortcut = on(CTRL_SHIFT, Key::Tab);
pub(crate) const TAB_CLOSE: KeyboardShortcut = on(CTRL, Key::W);

pub(crate) const NEW: KeyboardShortcut = on(CTRL, Key::N);
pub(crate) const OPEN: KeyboardShortcut = on(CTRL, Key::O);
pub(crate) const SAVE: KeyboardShortcut = on(CTRL, Key::S);
pub(crate) const SAVE_AS: KeyboardShortcut = on(CTRL_SHIFT, Key::S);
/// Archivo → Imprimir… (spec 124).
pub(crate) const PRINT: KeyboardShortcut = on(CTRL, Key::P);
/// «Póster en varias hojas» (spec 145), next to Imprimir.
pub(crate) const POSTER: KeyboardShortcut = on(CTRL_SHIFT, Key::P);
pub(crate) const SETTINGS: KeyboardShortcut = on(CTRL, Key::Comma);

pub(crate) const SELECT_ALL: KeyboardShortcut = on(CTRL, Key::A);
/// Cortar, Copiar, Pegar, Duplicar, Agrupar and Desagrupar (03 §9.2, spec
/// 043).
pub(crate) const CUT: KeyboardShortcut = on(CTRL, Key::X);
pub(crate) const COPY: KeyboardShortcut = on(CTRL, Key::C);
pub(crate) const PASTE: KeyboardShortcut = on(CTRL, Key::V);
/// «Copiar estilo» and «Pegar estilo» (spec 105). Not Ctrl+Alt: AltGr
/// arrives as Ctrl+Alt on Windows, and Ctrl+Alt+C copies (S44-01).
pub(crate) const COPY_STYLE: KeyboardShortcut = on(CTRL_SHIFT, Key::C);
pub(crate) const PASTE_STYLE: KeyboardShortcut = on(CTRL_SHIFT, Key::V);
pub(crate) const DUPLICATE: KeyboardShortcut = on(CTRL, Key::D);
pub(crate) const GROUP: KeyboardShortcut = on(CTRL, Key::G);
pub(crate) const UNGROUP: KeyboardShortcut = on(CTRL_SHIFT, Key::G);
pub(crate) const FLIP_H: KeyboardShortcut = on(SHIFT, Key::H);
pub(crate) const FLIP_V: KeyboardShortcut = on(SHIFT, Key::V);
/// Hide and lock the selection (03 §11, spec 048).
pub(crate) const HIDE: KeyboardShortcut = on(CTRL_SHIFT, Key::H);
pub(crate) const LOCK: KeyboardShortcut = on(CTRL_SHIFT, Key::L);

/// Alinear (03 §9.2 «Capas», D-88): Alt with one letter, never Ctrl+Alt,
/// which locks the screen on some Linux desktops and is AltGr on Windows.
pub(crate) const ALIGN_LEFT: KeyboardShortcut = on(ALT, Key::A);
pub(crate) const ALIGN_CENTER: KeyboardShortcut = on(ALT, Key::H);
pub(crate) const ALIGN_RIGHT: KeyboardShortcut = on(ALT, Key::D);
pub(crate) const ALIGN_TOP: KeyboardShortcut = on(ALT, Key::W);
pub(crate) const ALIGN_MIDDLE: KeyboardShortcut = on(ALT, Key::V);
pub(crate) const ALIGN_BOTTOM: KeyboardShortcut = on(ALT, Key::S);
/// Orden de apilado (03 §9.2 «Capas», spec 042).
pub(crate) const FORWARD: KeyboardShortcut = on(CTRL, Key::CloseBracket);
pub(crate) const BACKWARD: KeyboardShortcut = on(CTRL, Key::OpenBracket);
pub(crate) const FRONT: KeyboardShortcut = on(CTRL_SHIFT, Key::CloseBracket);
pub(crate) const BACK: KeyboardShortcut = on(CTRL_SHIFT, Key::OpenBracket);

pub(crate) const ZOOM_IN: KeyboardShortcut = on(CTRL, Key::Equals);
pub(crate) const ZOOM_OUT: KeyboardShortcut = on(CTRL, Key::Minus);
pub(crate) const ZOOM_FIT: KeyboardShortcut = on(CTRL, Key::Num0);
pub(crate) const ZOOM_WIDTH: KeyboardShortcut = on(CTRL, Key::Num2);
const ZOOM_FULL: KeyboardShortcut = on(CTRL, Key::Num1);
/// «Lupa» on or off.
pub(crate) const LUPA: KeyboardShortcut = on(BARE, Key::Z);
/// «Pluma» in hand or down (spec 128).
pub(crate) const PEN: KeyboardShortcut = on(BARE, Key::P);
/// Back to selecting: the pen down, point editing left (spec 128).
pub(crate) const SELECT_TOOL: KeyboardShortcut = on(BARE, Key::V);
/// «Dibujo libre» in hand or down (spec 128).
pub(crate) const FREEHAND: KeyboardShortcut = on(BARE, Key::N);
/// Ver → Reglas, Guías and Imán (03 §9.2, FD-03, FD-06; spec 044).
pub(crate) const RULERS: KeyboardShortcut = on(CTRL_SHIFT, Key::R);
pub(crate) const GUIDES: KeyboardShortcut = on(CTRL, Key::Semicolon);
pub(crate) const MAGNET: KeyboardShortcut = on(CTRL_SHIFT, Key::Quote);

/// The options of the menus that only the mouse reached (owner request).
/// Not Alt+Shift, which changes the keyboard layout on many systems.
pub(crate) const HOME: KeyboardShortcut = on(ALT, Key::Home);
pub(crate) const EXPORT: KeyboardShortcut = on(CTRL, Key::E);
pub(crate) const SAVE_COPY: KeyboardShortcut = on(CTRL_SHIFT, Key::D);
pub(crate) const SAVE_VERSION: KeyboardShortcut = on(CTRL_SHIFT, Key::E);
pub(crate) const VERSIONS: KeyboardShortcut = on(CTRL_SHIFT, Key::J);
pub(crate) const BRAND_TEMPLATE: KeyboardShortcut = on(CTRL_SHIFT, Key::T);
pub(crate) const COPY_IMAGE: KeyboardShortcut = on(CTRL_SHIFT, Key::I);
pub(crate) const DELETE: KeyboardShortcut = on(BARE, Key::Delete);
pub(crate) const COPY_EFFECTS: KeyboardShortcut = on(CTRL_SHIFT, Key::F);
pub(crate) const COPY_PROPERTIES: KeyboardShortcut = on(CTRL_SHIFT, Key::Y);
/// Q and E are at the left and the right of the hand.
pub(crate) const TURN_LEFT: KeyboardShortcut = on(ALT, Key::Q);
pub(crate) const TURN_RIGHT: KeyboardShortcut = on(ALT, Key::E);
pub(crate) const DISTRIBUTE_H: KeyboardShortcut = on(ALT, Key::X);
pub(crate) const DISTRIBUTE_V: KeyboardShortcut = on(ALT, Key::Y);
pub(crate) const PAGE_ADD: KeyboardShortcut = on(CTRL_SHIFT, Key::N);
pub(crate) const PAGE_COPY: KeyboardShortcut = on(ALT, Key::C);
pub(crate) const PAGE_DELETE: KeyboardShortcut = on(CTRL_SHIFT, Key::Backspace);
pub(crate) const PAGE_LOCK: KeyboardShortcut = on(ALT, Key::T);
pub(crate) const PAGE_HIDE: KeyboardShortcut = on(ALT, Key::O);
pub(crate) const RESIZE: KeyboardShortcut = on(CTRL, Key::R);
pub(crate) const FIT_PAGE: KeyboardShortcut = on(CTRL_SHIFT, Key::A);
/// «Guardar como diagrama…» (spec 154).
pub(crate) const DIAGRAM: KeyboardShortcut = on(CTRL_SHIFT, Key::K);
/// «Guardar en una marca…» (spec 174).
pub(crate) const BRAND_SAVE: KeyboardShortcut = on(ALT_SHIFT, Key::B);
pub(crate) const MARGINS: KeyboardShortcut = on(CTRL_SHIFT, Key::M);
pub(crate) const GUIDE_V: KeyboardShortcut = on(ALT, Key::J);
pub(crate) const GUIDE_H: KeyboardShortcut = on(ALT, Key::K);
pub(crate) const GUIDES_MANAGE: KeyboardShortcut = on(ALT, Key::G);
pub(crate) const GUIDES_ADD: KeyboardShortcut = on(ALT, Key::F);
pub(crate) const GUIDES_DELETE: KeyboardShortcut = on(ALT, Key::Z);
pub(crate) const GUIDES_LOCK: KeyboardShortcut = on(ALT, Key::L);
pub(crate) const GRID: KeyboardShortcut = on(ALT, Key::P);
/// The strip of pages under the canvas (spec 172).
pub(crate) const PAGE_STRIP: KeyboardShortcut = on(ALT_SHIFT, Key::M);
/// «Pausar las animaciones» (spec 173).
pub(crate) const HOLD_MOTION: KeyboardShortcut = on(ALT_SHIFT, Key::R);
pub(crate) const DARK: KeyboardShortcut = on(CTRL_SHIFT, Key::O);
pub(crate) const ABOUT: KeyboardShortcut = on(BARE, Key::F1);
/// The interface in the next language.
pub(crate) const INTERFACE_LANGUAGE: KeyboardShortcut = on(ALT, Key::I);
/// The next mistake of the texts (spec 167).
pub(crate) const NEXT_MISTAKE: KeyboardShortcut = on(BARE, Key::F7);
pub(crate) const NOTICES: KeyboardShortcut = on(SHIFT, Key::F1);
pub(crate) const WEBSITE: KeyboardShortcut = on(CTRL, Key::F1);
/// The vector operations (spec 169).
pub(crate) const VECTOR_UNION: KeyboardShortcut = on(ALT_SHIFT, Key::U);
pub(crate) const VECTOR_DIFFERENCE: KeyboardShortcut = on(ALT_SHIFT, Key::D);
pub(crate) const VECTOR_INTERSECTION: KeyboardShortcut = on(ALT_SHIFT, Key::I);
pub(crate) const VECTOR_EXCLUSION: KeyboardShortcut = on(ALT_SHIFT, Key::X);
pub(crate) const VECTOR_DIVISION: KeyboardShortcut = on(ALT_SHIFT, Key::V);
pub(crate) const VECTOR_CUT: KeyboardShortcut = on(ALT_SHIFT, Key::T);
pub(crate) const VECTOR_COMBINE: KeyboardShortcut = on(ALT_SHIFT, Key::K);
pub(crate) const VECTOR_UNCOMBINE: KeyboardShortcut = on(ALT_SHIFT, Key::J);
pub(crate) const VECTOR_SPLIT: KeyboardShortcut = on(ALT_SHIFT, Key::S);
pub(crate) const VECTOR_FRACTURE: KeyboardShortcut = on(ALT_SHIFT, Key::F);
pub(crate) const VECTOR_FLATTEN: KeyboardShortcut = on(ALT_SHIFT, Key::A);
pub(crate) const VECTOR_OUTLINE: KeyboardShortcut = on(ALT_SHIFT, Key::O);
pub(crate) const VECTOR_LETTERS: KeyboardShortcut = on(ALT_SHIFT, Key::L);
/// A text on the selected line or shape (spec 171).
pub(crate) const TEXT_ON_PATH: KeyboardShortcut = on(ALT_SHIFT, Key::P);
pub(crate) const REPORT: KeyboardShortcut = on(CTRL_SHIFT, Key::F1);
/// The tabs of the rail, top to bottom.
pub(crate) const RAIL: [KeyboardShortcut; 8] = [
    on(ALT, Key::Num1),
    on(ALT, Key::Num2),
    on(ALT, Key::Num3),
    on(ALT, Key::Num4),
    on(ALT, Key::Num5),
    on(ALT, Key::Num6),
    on(ALT, Key::Num7),
    on(ALT, Key::Num8),
];

/// An option the editor runs by its name instead of reading its keys: the
/// filter tells it what was pressed ([`take_commands`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuCommand {
    Home,
    Export,
    SaveCopy,
    SaveVersion,
    Versions,
    BrandTemplate,
    BrandSave,
    CopyImage,
    CopyEffects,
    CopyProperties,
    TurnLeft,
    TurnRight,
    DistributeH,
    DistributeV,
    PageAdd,
    PageCopy,
    PageDelete,
    PageLock,
    PageHide,
    Resize,
    FitPage,
    Diagram,
    Margins,
    GuideV,
    GuideH,
    GuidesManage,
    GuidesAdd,
    GuidesDelete,
    GuidesLock,
    Grid,
    PageStrip,
    /// All that moves, stopped or on again (spec 173).
    HoldMotion,
    Dark,
    InterfaceLanguage,
    /// The next mistake of the texts (spec 167).
    NextMistake,
    About,
    Notices,
    Website,
    Report,
    /// An operation on the outlines of the selection (spec 169).
    Vector(VectorOp),
    /// A text on the selected line or shape (spec 171).
    TextOnPath,
    /// The tab of the rail at this place.
    Rail(usize),
}

/// Something a shortcut does.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Action {
    /// Its name in the settings file: never changes.
    pub(crate) id: &'static str,
    /// The catalog key of its name.
    pub(crate) label: &'static str,
    pub(crate) keys: KeyboardShortcut,
    /// Other keys that do the same while `keys` are the default ones.
    also: &'static [KeyboardShortcut],
    /// Whether it also works while a text is written.
    writing: bool,
    /// The system gives these keys their meaning: they stay.
    pub(crate) fixed: bool,
    /// What the editor runs, when no screen reads its keys.
    command: Option<MenuCommand>,
}

const fn act(id: &'static str, label: &'static str, keys: KeyboardShortcut) -> Action {
    Action {
        id,
        label,
        keys,
        also: &[],
        writing: false,
        fixed: false,
        command: None,
    }
}

/// An action the editor runs by its name.
const fn run(
    id: &'static str,
    label: &'static str,
    keys: KeyboardShortcut,
    command: MenuCommand,
) -> Action {
    let mut action = act(id, label, keys);
    action.command = Some(command);
    action
}

impl Action {
    const fn anywhere(mut self) -> Self {
        self.writing = true;
        self
    }

    const fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    const fn also(mut self, keys: &'static [KeyboardShortcut]) -> Self {
        self.also = keys;
        self
    }
}

/// A titled group of actions, as «Atajos de teclado» lists them.
pub(crate) struct Group {
    pub(crate) title: &'static str,
    pub(crate) actions: &'static [Action],
}

pub(crate) static GROUPS: [Group; 8] = [
    Group {
        title: "help.group_tools",
        actions: &[
            run("rail_elements", "tab.pieces", RAIL[0], MenuCommand::Rail(0)),
            run("rail_text", "tab.text", RAIL[1], MenuCommand::Rail(1)),
            run("rail_library", "tab.library", RAIL[2], MenuCommand::Rail(2)),
            run("rail_drawing", "tab.drawing", RAIL[3], MenuCommand::Rail(3)),
            run("rail_bulk", "tab.bulk", RAIL[4], MenuCommand::Rail(4)),
            run("rail_brand", "tab.identity", RAIL[5], MenuCommand::Rail(5)),
            run("rail_themes", "tab.themes", RAIL[6], MenuCommand::Rail(6)),
            run(
                "rail_templates",
                "tab.templates",
                RAIL[7],
                MenuCommand::Rail(7),
            ),
        ],
    },
    Group {
        title: "help.group_general",
        actions: &[
            act("undo", "editor.undo", UNDO).anywhere(),
            act("redo", "editor.redo", REDO)
                .anywhere()
                .also(&[on(CTRL, Key::Y)]),
            act("present", "bottom.present", PRESENT).anywhere(),
            act("panels", "view.panels", PANELS).anywhere(),
            act("tab_next", "tabs.next", TAB_NEXT).anywhere(),
            act("tab_back", "tabs.back", TAB_BACK).anywhere(),
            act("tab_close", "tabs.close_current", TAB_CLOSE).anywhere(),
            run("home", "nav.home", HOME, MenuCommand::Home).anywhere(),
            act("shortcuts", "help.shortcuts", HELP_KEYS).anywhere(),
            run(
                "next_mistake",
                "spelling.next",
                NEXT_MISTAKE,
                MenuCommand::NextMistake,
            )
            .anywhere(),
            run("about", "help.about", ABOUT, MenuCommand::About).anywhere(),
            run("notices", "help.notices", NOTICES, MenuCommand::Notices).anywhere(),
            run("website", "help.website", WEBSITE, MenuCommand::Website).anywhere(),
            run("report", "help.report", REPORT, MenuCommand::Report).anywhere(),
        ],
    },
    Group {
        title: "help.group_file",
        actions: &[
            act("new", "file.new", NEW).anywhere(),
            act("open", "file.open", OPEN).anywhere(),
            act("save", "file.save", SAVE).anywhere(),
            act("save_as", "file.save_as", SAVE_AS).anywhere(),
            run("export", "editor.export", EXPORT, MenuCommand::Export).anywhere(),
            run(
                "save_copy",
                "file.save_copy",
                SAVE_COPY,
                MenuCommand::SaveCopy,
            )
            .anywhere(),
            run(
                "save_version",
                "file.save_version",
                SAVE_VERSION,
                MenuCommand::SaveVersion,
            )
            .anywhere(),
            run(
                "versions",
                "editor.versions",
                VERSIONS,
                MenuCommand::Versions,
            )
            .anywhere(),
            run(
                "brand_template",
                "brand.save_as_template",
                BRAND_TEMPLATE,
                MenuCommand::BrandTemplate,
            )
            .anywhere(),
            act("print", "file.print", PRINT),
            act("poster", "file.poster", POSTER),
            act("settings", "settings.title", SETTINGS).anywhere(),
        ],
    },
    Group {
        title: "help.group_edit",
        actions: &[
            act("select_all", "editor.select_all", SELECT_ALL),
            act("cut", "editor.cut", CUT).fixed(),
            act("copy", "editor.copy", COPY).fixed(),
            act("paste", "editor.paste", PASTE).fixed(),
            act("duplicate", "editor.duplicate", DUPLICATE),
            act("delete", "editor.delete", DELETE).fixed(),
            run(
                "copy_image",
                "editor.copy_image",
                COPY_IMAGE,
                MenuCommand::CopyImage,
            ),
            act("copy_style", "table.copy_style", COPY_STYLE),
            act("paste_style", "table.paste_style", PASTE_STYLE),
            run(
                "copy_effects",
                "paint.copy_effects",
                COPY_EFFECTS,
                MenuCommand::CopyEffects,
            ),
            run(
                "copy_properties",
                "paint.copy_properties",
                COPY_PROPERTIES,
                MenuCommand::CopyProperties,
            ),
            act("group", "editor.group", GROUP),
            act("ungroup", "editor.ungroup", UNGROUP),
            run(
                "rotate_left",
                "editor.rotate_left",
                TURN_LEFT,
                MenuCommand::TurnLeft,
            ),
            run(
                "rotate_right",
                "editor.rotate_right",
                TURN_RIGHT,
                MenuCommand::TurnRight,
            ),
            act("flip_horizontal", "editor.flip_horizontal", FLIP_H),
            act("flip_vertical", "editor.flip_vertical", FLIP_V),
            act("hide", "keys.hide", HIDE),
            act("lock", "keys.lock", LOCK),
            run("diagram", "diagram.save_as", DIAGRAM, MenuCommand::Diagram),
            run(
                "brand_save",
                "brand.save_element",
                BRAND_SAVE,
                MenuCommand::BrandSave,
            ),
        ],
    },
    Group {
        title: "help.group_arrange",
        actions: &[
            act("align_left", "arrange.align_left", ALIGN_LEFT),
            act("align_center", "arrange.align_center", ALIGN_CENTER),
            act("align_right", "arrange.align_right", ALIGN_RIGHT),
            act("align_top", "arrange.align_top", ALIGN_TOP),
            act("align_middle", "arrange.align_middle", ALIGN_MIDDLE),
            act("align_bottom", "arrange.align_bottom", ALIGN_BOTTOM),
            run(
                "distribute_horizontal",
                "arrange.distribute_horizontal",
                DISTRIBUTE_H,
                MenuCommand::DistributeH,
            ),
            run(
                "distribute_vertical",
                "arrange.distribute_vertical",
                DISTRIBUTE_V,
                MenuCommand::DistributeV,
            ),
            act("forward", "arrange.forward", FORWARD)
                .also(&[on(CTRL, Key::CloseCurlyBracket), on(ALT, Key::ArrowUp)]),
            act("backward", "arrange.backward", BACKWARD)
                .also(&[on(CTRL, Key::OpenCurlyBracket), on(ALT, Key::ArrowDown)]),
            act("front", "arrange.front", FRONT).also(&[on(CTRL_SHIFT, Key::CloseCurlyBracket)]),
            act("back", "arrange.back", BACK).also(&[on(CTRL_SHIFT, Key::OpenCurlyBracket)]),
        ],
    },
    Group {
        title: "vector.title",
        actions: &[
            run(
                "vector_union",
                "vector.union",
                VECTOR_UNION,
                MenuCommand::Vector(VectorOp::Union),
            ),
            run(
                "vector_difference",
                "vector.difference",
                VECTOR_DIFFERENCE,
                MenuCommand::Vector(VectorOp::Difference),
            ),
            run(
                "vector_intersection",
                "vector.intersection",
                VECTOR_INTERSECTION,
                MenuCommand::Vector(VectorOp::Intersection),
            ),
            run(
                "vector_exclusion",
                "vector.exclusion",
                VECTOR_EXCLUSION,
                MenuCommand::Vector(VectorOp::Exclusion),
            ),
            run(
                "vector_division",
                "vector.division",
                VECTOR_DIVISION,
                MenuCommand::Vector(VectorOp::Division),
            ),
            run(
                "vector_cut",
                "vector.cut",
                VECTOR_CUT,
                MenuCommand::Vector(VectorOp::Cut),
            ),
            run(
                "vector_combine",
                "vector.combine",
                VECTOR_COMBINE,
                MenuCommand::Vector(VectorOp::Combine),
            ),
            run(
                "vector_uncombine",
                "vector.uncombine",
                VECTOR_UNCOMBINE,
                MenuCommand::Vector(VectorOp::Uncombine),
            ),
            run(
                "vector_split",
                "vector.split",
                VECTOR_SPLIT,
                MenuCommand::Vector(VectorOp::Split),
            ),
            run(
                "vector_fracture",
                "vector.fracture",
                VECTOR_FRACTURE,
                MenuCommand::Vector(VectorOp::Fracture),
            ),
            run(
                "vector_flatten",
                "vector.flatten",
                VECTOR_FLATTEN,
                MenuCommand::Vector(VectorOp::Flatten),
            ),
            run(
                "vector_outline",
                "vector.outline",
                VECTOR_OUTLINE,
                MenuCommand::Vector(VectorOp::Outline),
            ),
            run(
                "vector_letters",
                "vector.letters",
                VECTOR_LETTERS,
                MenuCommand::Vector(VectorOp::Letters),
            ),
            run(
                "text_on_path",
                "textpath.add",
                TEXT_ON_PATH,
                MenuCommand::TextOnPath,
            ),
        ],
    },
    Group {
        title: "help.group_page",
        actions: &[
            run("page_add", "page.add", PAGE_ADD, MenuCommand::PageAdd).anywhere(),
            run(
                "page_copy",
                "page.duplicate",
                PAGE_COPY,
                MenuCommand::PageCopy,
            ),
            run(
                "page_delete",
                "page.delete",
                PAGE_DELETE,
                MenuCommand::PageDelete,
            ),
            run(
                "page_lock",
                "keys.page_lock",
                PAGE_LOCK,
                MenuCommand::PageLock,
            ),
            run(
                "page_hide",
                "keys.page_hide",
                PAGE_HIDE,
                MenuCommand::PageHide,
            ),
            run("resize", "menu.resize", RESIZE, MenuCommand::Resize).anywhere(),
            run(
                "fit_page",
                "resize.fit_selection",
                FIT_PAGE,
                MenuCommand::FitPage,
            ),
        ],
    },
    Group {
        title: "help.group_view",
        actions: &[
            act("zoom_in", "zoom.in", ZOOM_IN)
                .anywhere()
                .also(&[on(CTRL, Key::Plus)]),
            act("zoom_out", "zoom.out", ZOOM_OUT).anywhere(),
            act("zoom_fit", "zoom.fit", ZOOM_FIT).anywhere(),
            act("zoom_width", "zoom.fit_width", ZOOM_WIDTH).anywhere(),
            act("zoom_full", "keys.zoom_full", ZOOM_FULL).anywhere(),
            act("lupa", "zoom.lupa", LUPA),
            act("pen", "pen.tool", PEN),
            act("freehand", "freehand.tool", FREEHAND),
            act("select_tool", "pen.select_tool", SELECT_TOOL),
            act("rulers", "view.rulers", RULERS),
            act("guides", "view.guides", GUIDES),
            act("magnet", "view.magnet", MAGNET),
            run("margins", "view.margins", MARGINS, MenuCommand::Margins),
            run(
                "guide_vertical",
                "guides.menu_vertical",
                GUIDE_V,
                MenuCommand::GuideV,
            ),
            run(
                "guide_horizontal",
                "guides.menu_horizontal",
                GUIDE_H,
                MenuCommand::GuideH,
            ),
            run(
                "guides_manage",
                "guides.manage",
                GUIDES_MANAGE,
                MenuCommand::GuidesManage,
            ),
            run(
                "guides_add",
                "view.add_guides",
                GUIDES_ADD,
                MenuCommand::GuidesAdd,
            ),
            run(
                "guides_delete",
                "view.delete_guides",
                GUIDES_DELETE,
                MenuCommand::GuidesDelete,
            ),
            run(
                "guides_lock",
                "keys.guides_lock",
                GUIDES_LOCK,
                MenuCommand::GuidesLock,
            ),
            run("grid", "grid.title", GRID, MenuCommand::Grid),
            run(
                "page_strip",
                "view.page_strip",
                PAGE_STRIP,
                MenuCommand::PageStrip,
            ),
            run(
                "hold_motion",
                "keys.hold_motion",
                HOLD_MOTION,
                MenuCommand::HoldMotion,
            )
            .anywhere(),
            run("dark", "view.dark_mode", DARK, MenuCommand::Dark).anywhere(),
            run(
                "interface_language",
                "view.interface_language_next",
                INTERFACE_LANGUAGE,
                MenuCommand::InterfaceLanguage,
            )
            .anywhere(),
        ],
    },
];

pub(crate) fn actions() -> impl Iterator<Item = &'static Action> {
    GROUPS.iter().flat_map(|group| group.actions)
}

/// The modifiers that count, the same on every system: Cmd on macOS is
/// Ctrl elsewhere, and only macOS tells Control apart from it.
fn plain(m: Modifiers) -> Modifiers {
    Modifiers {
        alt: m.alt,
        ctrl: m.ctrl && !m.command,
        shift: m.shift,
        mac_cmd: false,
        command: m.command,
    }
}

/// `m` as the system reports it.
fn native(m: Modifiers) -> Modifiers {
    let mac = cfg!(target_os = "macos");
    Modifiers {
        ctrl: m.ctrl || (m.command && !mac),
        mac_cmd: m.command && mac,
        ..m
    }
}

fn combo(modifiers: Modifiers, key: Key) -> KeyboardShortcut {
    on(plain(modifiers), key)
}

/// Whether `key` is a sign that some keyboards write with Shift or AltGr.
fn sign(key: Key) -> bool {
    matches!(
        key,
        Key::Colon
            | Key::Comma
            | Key::Backslash
            | Key::Slash
            | Key::Pipe
            | Key::Questionmark
            | Key::Exclamationmark
            | Key::OpenBracket
            | Key::CloseBracket
            | Key::OpenCurlyBracket
            | Key::CloseCurlyBracket
            | Key::Backtick
            | Key::Minus
            | Key::Period
            | Key::Plus
            | Key::Equals
            | Key::Semicolon
            | Key::Quote
    )
}

/// Whether `pressed` is `keys` with the Shift or Alt its sign needs on this
/// keyboard: Ctrl+/ is Ctrl+Shift+7 on a Spanish one.
fn same_sign(pressed: KeyboardShortcut, keys: KeyboardShortcut) -> bool {
    let (p, k) = (pressed.modifiers, keys.modifiers);
    sign(pressed.logical_key)
        && pressed.logical_key == keys.logical_key
        && p.command == k.command
        && p.ctrl == k.ctrl
        && (p.shift || !k.shift)
        && (p.alt || !k.alt)
}

/// Whether `key` is a function key.
fn function(key: Key) -> bool {
    let name = key.name();
    name.len() > 1 && name.starts_with('F') && name[1..].bytes().all(|b| b.is_ascii_digit())
}

/// Keys no action may take: the system or the canvas already use them.
pub(crate) fn reserved(keys: KeyboardShortcut) -> bool {
    let (m, key) = (keys.modifiers, keys.logical_key);
    match key {
        Key::Escape | Key::Insert | Key::Copy | Key::Cut | Key::Paste | Key::BrowserBack => true,
        // The window turns them into clipboard events.
        Key::C | Key::X | Key::V => m.command,
        Key::Enter
        | Key::Tab
        | Key::Space
        | Key::Backspace
        | Key::Delete
        | Key::ArrowUp
        | Key::ArrowDown
        | Key::ArrowLeft
        | Key::ArrowRight => !m.command,
        // Closing the window, and the menu of the selection.
        Key::F4 => m.alt,
        Key::F10 => m.shift,
        _ => false,
    }
}

/// `keys` as the settings file writes them: `mod+shift+Z`.
fn encode(keys: KeyboardShortcut) -> String {
    let m = keys.modifiers;
    let mut text = String::new();
    for (held, name) in [
        (m.command, "mod+"),
        (m.ctrl, "ctrl+"),
        (m.alt, "alt+"),
        (m.shift, "shift+"),
    ] {
        if held {
            text.push_str(name);
        }
    }
    text.push_str(keys.logical_key.name());
    text
}

fn decode(text: &str) -> Option<KeyboardShortcut> {
    let mut modifiers = Modifiers::NONE;
    let mut rest = text;
    loop {
        let Some((name, after)) = rest.split_once('+') else {
            return Key::from_name(rest).map(|key| on(modifiers, key));
        };
        match name {
            "mod" => modifiers.command = true,
            "ctrl" => modifiers.ctrl = true,
            "alt" => modifiers.alt = true,
            "shift" => modifiers.shift = true,
            _ => return None,
        }
        rest = after;
    }
}

/// Who has some keys, and whether they are its main ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Owner {
    pub(crate) action: &'static Action,
    /// `false` for a second way of doing it, as Ctrl+Y for Rehacer: taking
    /// it leaves the action with its main keys.
    pub(crate) main: bool,
}

/// The shortcuts in force: the defaults and what the person changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Keymap {
    /// By the id of the action; `None` leaves it with no shortcut.
    changed: BTreeMap<&'static str, Option<KeyboardShortcut>>,
}

impl Keymap {
    /// What the settings file holds. An unknown action, keys that cannot be
    /// read and keys that are not allowed count as never written.
    pub(crate) fn read(stored: &BTreeMap<String, String>) -> Self {
        let mut map = Self::default();
        for action in actions().filter(|a| !a.fixed) {
            let Some(text) = stored.get(action.id) else {
                continue;
            };
            if text.is_empty() {
                map.changed.insert(action.id, None);
            } else if let Some(keys) = decode(text).filter(|keys| !reserved(*keys)) {
                map.set(action, keys);
            }
        }
        map
    }

    pub(crate) fn stored(&self) -> BTreeMap<String, String> {
        self.changed
            .iter()
            .map(|(id, keys)| ((*id).to_owned(), keys.map(encode).unwrap_or_default()))
            .collect()
    }

    pub(crate) fn keys(&self, action: &Action) -> Option<KeyboardShortcut> {
        self.changed
            .get(action.id)
            .copied()
            .unwrap_or(Some(action.keys))
    }

    pub(crate) fn is_changed(&self, action: &Action) -> bool {
        self.changed.contains_key(action.id)
    }

    pub(crate) fn any_changed(&self) -> bool {
        !self.changed.is_empty()
    }

    /// The action `keys` belong to, if any.
    pub(crate) fn owner(&self, keys: KeyboardShortcut) -> Option<Owner> {
        let main = |action| Owner { action, main: true };
        actions()
            .find(|a| self.keys(a) == Some(keys))
            .map(main)
            .or_else(|| {
                actions()
                    .find(|a| !self.is_changed(a) && a.also.contains(&keys))
                    .map(|action| Owner {
                        action,
                        main: false,
                    })
            })
            .or_else(|| {
                actions()
                    .find(|a| self.keys(a).is_some_and(|k| same_sign(keys, k)))
                    .map(main)
            })
    }

    /// Who loses its keys if `action` takes `keys`.
    pub(crate) fn clash(&self, action: &Action, keys: KeyboardShortcut) -> Option<Owner> {
        self.owner(keys).filter(|owner| owner.action != action)
    }

    /// Gives `keys` to `action`; who had them as its main ones is left with
    /// none.
    pub(crate) fn assign(&mut self, action: &'static Action, keys: KeyboardShortcut) {
        if let Some(Owner {
            action: other,
            main: true,
        }) = self.clash(action, keys)
        {
            self.changed.insert(other.id, None);
        }
        self.set(action, keys);
    }

    fn set(&mut self, action: &'static Action, keys: KeyboardShortcut) {
        if keys == action.keys {
            self.changed.remove(action.id);
        } else {
            self.changed.insert(action.id, Some(keys));
        }
    }

    pub(crate) fn clear(&mut self, action: &'static Action) {
        self.changed.insert(action.id, None);
    }

    /// What pressing `keys` does.
    fn resolve(&self, keys: KeyboardShortcut, writing: bool) -> Press {
        let owner = self.owner(keys);
        if let Some(Owner { action, .. }) = owner {
            if !self.is_changed(action) && action.command.is_none() {
                return Press::Pass;
            }
            // A bare letter is written, never a shortcut, inside a text.
            let m = keys.modifiers;
            let typed = !m.command && !m.ctrl && !m.alt && !function(keys.logical_key);
            if !writing || (action.writing && !typed) {
                return action.command.map_or(Press::Do(action), Press::Run);
            }
            if !self.is_changed(action) {
                return Press::Pass;
            }
        }
        // The keys an action was moved away from; its handler may take them
        // with more modifiers too, as Ctrl+Alt+S for Guardar.
        let was = |a: &&Action| {
            std::iter::once(&a.keys).chain(a.also).any(|k| {
                *k == keys
                    || same_sign(keys, *k)
                    || (k.modifiers.command
                        && keys.modifiers.command
                        && k.logical_key == keys.logical_key)
            })
        };
        let moved = actions()
            .filter(|a| self.is_changed(a) && (!writing || a.writing))
            .any(|a| was(&a));
        if moved { Press::Drop } else { Press::Pass }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Press {
    /// Leave it as it came.
    Pass,
    Drop,
    /// Stand in for the default keys of this action.
    Do(&'static Action),
    /// Tell the editor.
    Run(MenuCommand),
}

/// What a dialog over the window asks of the keys, every frame it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hold {
    /// Only what moves through the dialog and writes in its fields.
    Dialog,
    /// Every key: the next one pressed is the new shortcut.
    Record,
}

/// What was pressed while a dialog held the keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Held {
    Escape,
    Keys(KeyboardShortcut),
}

fn map_id() -> egui::Id {
    egui::Id::new("shortcuts.map")
}

fn hold_id() -> egui::Id {
    egui::Id::new("shortcuts.hold")
}

fn held_id() -> egui::Id {
    egui::Id::new("shortcuts.held")
}

fn commands_id() -> egui::Id {
    egui::Id::new("shortcuts.commands")
}

/// The options asked by keys in this frame, once.
pub(crate) fn take_commands(ctx: &egui::Context) -> Vec<MenuCommand> {
    ctx.data_mut(|d| d.remove_temp(commands_id()))
        .unwrap_or_default()
}

/// Puts `map` in force for the whole window.
pub(crate) fn install(ctx: &egui::Context, map: Keymap) {
    ctx.data_mut(|d| d.insert_temp(map_id(), Arc::new(map)));
}

pub(crate) fn current(ctx: &egui::Context) -> Arc<Keymap> {
    ctx.data(|d| d.get_temp(map_id())).unwrap_or_default()
}

/// Keeps the keys of the next frame for the dialog that asks.
pub(crate) fn hold(ctx: &egui::Context, hold: Hold) {
    ctx.data_mut(|d| d.insert_temp(hold_id(), Some(hold)));
}

/// What was pressed since the last frame, once.
pub(crate) fn take_held(ctx: &egui::Context) -> Option<Held> {
    ctx.data_mut(|d| d.remove_temp::<Option<Held>>(held_id()))
        .flatten()
}

/// The keys of an event, if it is a press; the window reports the ones of
/// the clipboard as events of their own.
fn pressed(event: &Event, modifiers: Modifiers) -> Option<KeyboardShortcut> {
    match event {
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => Some(combo(*modifiers, *key)),
        Event::Copy if modifiers.command => Some(combo(modifiers, Key::C)),
        Event::Cut if modifiers.command => Some(combo(modifiers, Key::X)),
        Event::Paste(_) if modifiers.command => Some(combo(modifiers, Key::V)),
        _ => None,
    }
}

/// The events that stand for the default keys of `action`.
fn events_of(action: &Action) -> Vec<Event> {
    let modifiers = native(action.keys.modifiers);
    let key = |pressed| Event::Key {
        key: action.keys.logical_key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    match action.keys {
        COPY_STYLE => vec![Event::Copy],
        // The release ends the paste, as the window reports it.
        PASTE_STYLE => vec![Event::Paste(String::new()), key(false)],
        _ => vec![key(true), key(false)],
    }
}

/// Runs over the raw input of each frame, before any screen reads it.
pub(crate) fn filter(ctx: &egui::Context, raw: &mut RawInput) {
    let hold = ctx
        .data_mut(|d| d.remove_temp::<Option<Hold>>(hold_id()))
        .flatten();
    let writing = ctx.wants_keyboard_input();
    // What a screen without those options left is not for the next one.
    take_commands(ctx);
    if let Some(hold) = hold {
        let held = held_back(hold, writing, raw);
        if let Some(held) = held {
            ctx.data_mut(|d| d.insert_temp(held_id(), Some(held)));
        }
        return;
    }
    let commands = translate(&current(ctx), writing, raw);
    if !commands.is_empty() {
        ctx.data_mut(|d| d.insert_temp(commands_id(), commands));
    }
}

fn held_back(hold: Hold, writing: bool, raw: &mut RawInput) -> Option<Held> {
    let modifiers = raw.modifiers;
    let mut held = None;
    raw.events.retain(|event| {
        let Some(keys) = pressed(event, modifiers) else {
            return hold == Hold::Dialog || !matches!(event, Event::Text(_));
        };
        if keys == on(BARE, Key::Escape) {
            held = held.or(Some(Held::Escape));
            return false;
        }
        if hold == Hold::Record {
            held = held.or(Some(Held::Keys(keys)));
            return false;
        }
        let (m, key) = (keys.modifiers, keys.logical_key);
        if writing && m.command {
            matches!(key, Key::A | Key::C | Key::X | Key::V)
        } else {
            writing || (!m.command && matches!(key, Key::Enter | Key::Space | Key::Tab))
        }
    });
    held
}

fn translate(map: &Keymap, writing: bool, raw: &mut RawInput) -> Vec<MenuCommand> {
    let modifiers = raw.modifiers;
    let mut commands = Vec::new();
    let mut events = Vec::with_capacity(raw.events.len());
    for event in std::mem::take(&mut raw.events) {
        match pressed(&event, modifiers).map(|keys| map.resolve(keys, writing)) {
            None | Some(Press::Pass) => events.push(event),
            Some(Press::Drop) => {}
            Some(Press::Run(command)) => commands.push(command),
            Some(Press::Do(action)) => {
                // Most handlers read the modifiers of the frame.
                raw.modifiers = native(action.keys.modifiers);
                events.extend(events_of(action));
            }
        }
    }
    raw.events = events;
    commands
}

/// Each key of `keys` as the platform writes it: `["Ctrl", "Shift", "]"]`.
pub(crate) fn caps(ctx: &egui::Context, keys: KeyboardShortcut) -> Vec<String> {
    let mut caps = held_caps(ctx, keys.modifiers);
    // egui names `]` «CloseBracket» and `=` «Equals» (spec 042).
    caps.push(match keys.logical_key {
        Key::Quote => "'".to_owned(),
        key => key.symbol_or_name().to_owned(),
    });
    caps
}

/// The modifiers of `m`, each as the platform writes it.
pub(crate) fn held_caps(ctx: &egui::Context, m: Modifiers) -> Vec<String> {
    let names = egui::ModifierNames::NAMES;
    let text = names.format(&plain(m), ctx.os() == egui::os::OperatingSystem::Mac);
    text.split('+')
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

pub(crate) fn text(ctx: &egui::Context, keys: KeyboardShortcut) -> String {
    caps(ctx, keys).join("+")
}

/// The keys in force of the action whose default is `keys`, as the platform
/// writes them; empty when it has none.
pub(crate) fn keys_text(ctx: &egui::Context, keys: &KeyboardShortcut) -> String {
    let map = current(ctx);
    let now = match actions().find(|a| a.keys == *keys) {
        Some(action) => map.keys(action),
        None => Some(*keys),
    };
    now.map(|keys| text(ctx, keys)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(id: &str) -> &'static Action {
        actions().find(|a| a.id == id).expect("an action")
    }

    fn raw(keys: KeyboardShortcut) -> RawInput {
        let modifiers = native(keys.modifiers);
        RawInput {
            modifiers,
            events: vec![Event::Key {
                key: keys.logical_key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..RawInput::default()
        }
    }

    /// The default keys the handlers see after `keys` are pressed.
    fn seen(map: &Keymap, keys: KeyboardShortcut, writing: bool) -> Vec<KeyboardShortcut> {
        let mut input = raw(keys);
        translate(map, writing, &mut input);
        let modifiers = input.modifiers;
        input
            .events
            .iter()
            .filter_map(|event| pressed(event, modifiers))
            .collect()
    }

    // S163-01: no two actions share an id or keys, and every default can be
    // written and read back.
    #[test]
    fn s163_01_the_defaults_do_not_clash() {
        let mut ids = std::collections::BTreeSet::new();
        let mut all = std::collections::BTreeSet::new();
        for a in actions() {
            assert!(ids.insert(a.id), "{} twice", a.id);
            for keys in std::iter::once(&a.keys).chain(a.also) {
                assert!(all.insert(encode(*keys)), "{} twice", encode(*keys));
                assert_eq!(decode(&encode(*keys)), Some(*keys));
                assert_eq!(Keymap::default().owner(*keys).map(|o| o.action), Some(a));
            }
        }
    }

    // S163-02: the chosen keys arrive as the default ones, and the default
    // ones do nothing.
    #[test]
    fn s163_02_chosen_keys_stand_for_the_default_ones() {
        let mut map = Keymap::default();
        let new = on(CTRL_ALT, Key::K);
        map.assign(action("duplicate"), new);
        assert_eq!(seen(&map, new, false), [DUPLICATE]);
        assert!(seen(&map, DUPLICATE, false).is_empty());
        // The rest is as it was, and nothing changes with no choice made.
        assert_eq!(seen(&map, SAVE, false), [SAVE]);
        assert_eq!(seen(&Keymap::default(), new, false), [new]);
        // A moved Guardar does not answer to more modifiers either.
        map.assign(action("save"), on(BARE, Key::F6));
        assert!(seen(&map, on(CTRL_ALT, Key::S), false).is_empty());
        assert_eq!(seen(&map, SAVE_AS, false), [SAVE_AS]);
    }

    // S163-03: inside a text a letter is a letter, and an action of the
    // canvas leaves its keys to the text.
    #[test]
    fn s163_03_writing_is_not_disturbed() {
        let mut map = Keymap::default();
        let k = on(BARE, Key::K);
        map.assign(action("save"), k);
        assert_eq!(seen(&map, k, false), [SAVE]);
        assert_eq!(seen(&map, k, true), [k]);
        map.assign(action("save"), on(CTRL, Key::K));
        assert_eq!(seen(&map, on(CTRL, Key::K), true), [SAVE]);
        map.assign(action("select_all"), on(CTRL, Key::E));
        assert_eq!(seen(&map, SELECT_ALL, true), [SELECT_ALL]);
        assert!(seen(&map, SELECT_ALL, false).is_empty());
    }

    // S163-04: keys in use are told, and taking them leaves the other
    // action with none; a second way only stops being one.
    #[test]
    fn s163_04_taken_keys_are_told_and_moved() {
        let mut map = Keymap::default();
        let group = action("group");
        let owner = map.clash(group, DUPLICATE).expect("in use");
        assert_eq!((owner.action.id, owner.main), ("duplicate", true));
        assert!(map.clash(group, GROUP).is_none(), "its own keys");
        map.assign(group, DUPLICATE);
        assert_eq!(map.keys(action("duplicate")), None);
        assert_eq!(seen(&map, DUPLICATE, false), [GROUP]);

        let y = on(CTRL, Key::Y);
        let owner = map.clash(group, y).expect("Rehacer too");
        assert_eq!((owner.action.id, owner.main), ("redo", false));
        map.assign(group, y);
        assert_eq!(map.keys(action("redo")), Some(REDO));
        assert_eq!(seen(&map, y, false), [GROUP]);
        assert_eq!(seen(&map, REDO, false), [REDO]);

        // Ctrl+/ needs Shift on some keyboards: it is the same press.
        let slash = on(CTRL_SHIFT, Key::Slash);
        assert_eq!(
            map.clash(group, slash).map(|o| o.action.id),
            Some("shortcuts")
        );
    }

    // S163-05: what the system or the canvas use cannot be taken.
    #[test]
    fn s163_05_reserved_keys() {
        for keys in [
            COPY,
            PASTE_STYLE,
            on(BARE, Key::Escape),
            on(BARE, Key::Delete),
            on(SHIFT, Key::ArrowUp),
            on(ALT, Key::F4),
        ] {
            assert!(reserved(keys), "{}", encode(keys));
        }
        for keys in [on(BARE, Key::C), on(BARE, Key::F4), on(CTRL, Key::ArrowUp)] {
            assert!(!reserved(keys), "{}", encode(keys));
        }
    }

    // S163-06: the choices are written and read back; what cannot be read
    // is the default, and a fixed action stays.
    #[test]
    fn s163_06_the_choices_are_kept() {
        let mut map = Keymap::default();
        map.assign(action("save"), on(CTRL_ALT, Key::J));
        map.clear(action("pen"));
        let stored = map.stored();
        assert_eq!(stored["save"], "mod+alt+J");
        assert_eq!(stored["pen"], "");
        assert_eq!(Keymap::read(&stored), map);
        let odd = [
            ("save", "mod+nope"),
            ("copy", "mod+K"),
            ("gone", "mod+K"),
            ("undo", "Escape"),
            ("redo", "mod+shift+Z"),
        ]
        .map(|(id, keys)| (id.to_owned(), keys.to_owned()));
        assert_eq!(Keymap::read(&odd.into()), Keymap::default());
        // Back to the default is not a change.
        map.assign(action("save"), SAVE);
        map.assign(action("pen"), PEN);
        assert!(!map.any_changed());
    }

    // S163-11: an option of the menus is run by name, by its own keys or the
    // chosen ones; writing goes on, but for the ones that work anywhere.
    #[test]
    fn s163_11_the_menus_answer_to_keys() {
        let pressed = |map: &Keymap, keys, writing| {
            let mut input = raw(keys);
            let commands = translate(map, writing, &mut input);
            (commands, input.events.len())
        };
        let mut map = Keymap::default();
        assert_eq!(pressed(&map, EXPORT, false), (vec![MenuCommand::Export], 0));
        assert_eq!(pressed(&map, EXPORT, true), (vec![MenuCommand::Export], 0));
        assert_eq!(
            pressed(&map, RAIL[2], false),
            (vec![MenuCommand::Rail(2)], 0)
        );
        assert_eq!(pressed(&map, RAIL[2], true), (vec![], 1));
        let new = on(BARE, Key::F6);
        map.assign(action("rail_library"), new);
        assert_eq!(pressed(&map, new, false), (vec![MenuCommand::Rail(2)], 0));
        assert_eq!(pressed(&map, RAIL[2], false), (vec![], 0));
    }

    // S163-07: the style is pasted through the clipboard events the canvas
    // reads, and the paste is closed.
    #[test]
    fn s163_07_the_style_keys_can_move() {
        let mut map = Keymap::default();
        let new = on(CTRL_ALT, Key::J);
        map.assign(action("paste_style"), new);
        let mut input = raw(new);
        translate(&map, false, &mut input);
        assert!(input.modifiers.shift && input.modifiers.command && !input.modifiers.alt);
        assert!(matches!(input.events[0], Event::Paste(_)));
        assert!(matches!(
            input.events[1],
            Event::Key {
                key: Key::V,
                pressed: false,
                ..
            }
        ));
        // The keys it had no longer paste.
        let mut input = RawInput {
            modifiers: native(CTRL_SHIFT),
            events: vec![Event::Paste("text".to_owned())],
            ..RawInput::default()
        };
        translate(&map, false, &mut input);
        assert!(input.events.is_empty());
    }

    // S163-08: while a shortcut is recorded no key goes through, and over a
    // dialog the canvas gets none.
    #[test]
    fn s163_08_a_dialog_keeps_the_keys() {
        let mut input = raw(SAVE);
        input.events.push(Event::Text("s".to_owned()));
        assert_eq!(
            held_back(Hold::Record, false, &mut input),
            Some(Held::Keys(SAVE))
        );
        assert!(input.events.is_empty());
        for (keys, writing, passes) in [
            (on(BARE, Key::Delete), false, false),
            (on(BARE, Key::Delete), true, true),
            (on(BARE, Key::Tab), false, true),
            (UNDO, true, false),
            (SELECT_ALL, true, true),
        ] {
            let mut input = raw(keys);
            assert_eq!(held_back(Hold::Dialog, writing, &mut input), None);
            assert_eq!(!input.events.is_empty(), passes, "{}", encode(keys));
        }
        let mut escape = raw(on(BARE, Key::Escape));
        assert_eq!(
            held_back(Hold::Dialog, true, &mut escape),
            Some(Held::Escape)
        );
        assert!(escape.events.is_empty());
    }
}
