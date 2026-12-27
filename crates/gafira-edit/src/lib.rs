//! Layer-1 edit commands for Gafira: the `Command` contract, `Transaction`
//! and the history built on them.
//!
//! Pure domain code: no I/O, no clocks, no `unsafe`. Depends only on
//! `gafira-geom`, `gafira-color` and `gafira-doc`.

#![forbid(unsafe_code)]

mod assets;
mod budget;
mod command;
mod data;
mod dirty;
mod error;
mod flowed;
mod history;
mod insert_nodes;
mod moves;
mod pages;
mod remove_nodes;
mod reorder;
mod reparent;
mod resize_pages;
mod restore;
mod sections;
mod set_property;
mod tables;
mod themes;
mod transaction;

pub use assets::InsertAsset;
pub use command::{Applied, Command, GestureId, MergeKey};
pub use data::SetData;
pub use dirty::DirtySet;
pub use error::CommandError;
pub use history::{DEFAULT_BUDGET, History};
pub use insert_nodes::{InsertNodes, NodeSpec};
pub use pages::{ApplyTemplate, DuplicatePage, InsertPage, RemovePage, ReorderPage};
pub use remove_nodes::RemoveNodes;
pub use reorder::Reorder;
pub use reparent::Reparent;
pub use resize_pages::ResizePages;
pub use restore::RestoreVersion;
pub use sections::{EditSections, SectionEdit};
pub use set_property::{Property, SetProperty};
pub use tables::SetTables;
pub use themes::{AssignRoles, Relinked, SetPageThemes};
pub use transaction::Transaction;
