//! Layer-2 text engine for Gafira: shaping, bidi, line breaking and box layout.
//!
//! Fonts arrive as bytes. The output has no pixels (ARQ-116). Every public
//! function checks its numbers first and returns `Err` for the whole call
//! (ARQ-110).

#![forbid(unsafe_code)]

mod columns;
mod curve;
mod error;
mod fit;
mod layout;
mod list;
mod on_path;
mod outline;

pub use columns::{Column, ColumnSizing, ColumnsLayout, TextColumns, layout_columns};
pub use curve::{Arc, CurvedCluster, CurvedLine, CurvedText, curve_layout, layout_curved};
pub use error::TextError;
pub use fit::{FitBox, FitResult, FitRun, fit_box};
pub use layout::{
    Cluster, Decoration, FaceRun, FontStack, Line, TextAlign, TextLayout, TextStyle, layout_box,
    layout_box_face, layout_box_runs,
};
pub use list::{ListEntry, ListItem, ListKind, layout_list};
pub use on_path::{OnPath, path_layout};
pub use outline::{ClusterOutline, outline_text};
