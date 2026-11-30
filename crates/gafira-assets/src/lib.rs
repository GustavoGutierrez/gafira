//! Layer-4 adapter `gafira-assets` (02 §2.1, §5.3; spec 026): the
//! content-addressed store on disk that implements `ports::ContentStore`.

#![forbid(unsafe_code)]

mod materials;
mod store;

pub use materials::{MATERIALS, STROKES, YARN, seed_materials};
pub use store::FsStore;
