//! Photo mockups for Gafira (spec 151): the descriptor `gafira.mockup` v2,
//! its maps read as data and the surface compositor that prints a design on
//! a product photo with the photo's curvature, folds, light and highlights.
//!
//! Pure engine code: no I/O, no network, no `unsafe`. The same photo, maps
//! and design always give the same pixels.

#![forbid(unsafe_code)]

mod compose;
mod descriptor;
mod maps;
mod render;

pub use compose::{Art, SurfaceMaps, art_px, compose, cylinder_u, shade_channel, surface_uv};
pub use descriptor::{
    DESCRIPTOR_FORMAT, DESCRIPTOR_SLEEVE_VERSION, DESCRIPTOR_VERSION, Descriptor, DescriptorError,
    SurfaceDescriptor, parse,
};
pub use maps::{MapError, surface_maps};
pub use render::{Composed, render};
