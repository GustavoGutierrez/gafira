//! Layer-2 engine crate `gafira-raster`: pixel buffers, premultiplied alpha,
//! tiles and mip levels. Pure domain code: no I/O, no threads, no clocks.

#![forbid(unsafe_code)]

mod blend;
mod dhash;
pub mod effects;
mod error;
pub mod finish;
mod light;
pub mod look;
mod mip;
pub mod outline;
mod palette;
mod pattern;
pub mod people;
mod pixel;
mod quality;
mod soft;
mod srgb8;
mod tile;
mod transfer;
pub mod transitions;
mod view;

pub use blend::{blend_f32, blend_u8};
pub use dhash::{SIMILAR_DISTANCE, dhash, hamming_distance, is_similar};
pub use error::{BufferError, EffectError};
pub use light::{
    LightSpot, aurora, bokeh, comet, glow, lens_flare, light_leak, light_picture, moon, ring,
    spans_page, sparkle, spotlight, stardust, stars, streak, sun_rays,
};
pub use mip::{build_mips, mip_level_count, mip_size};
pub use palette::{PALETTE_SIZE, PaletteEntry, dominant_colors};
pub use pattern::{PATTERN_CELL, pattern_over, pattern_path};
pub use pixel::{premultiply, premultiply_u8, unpremultiply, unpremultiply_u8};
pub use quality::{Quality, assess, sharpness};
pub use soft::soft_shape;
pub use srgb8::{rgba_part, straight_srgb8};
pub use tile::{TILE_SIZE, TileGrid, tile_grid};
pub use view::{
    AlphaMask, EffectCx, ImageBuf, ImageView, ImageViewMut, PixelBuf, PixelData, PixelDataMut,
    PixelFormat, TileWindow,
};
