//! Layer-4 adapter `gafira-io-image` (02 §2.1): the raster exporters.
//!
//! It writes PNG (FD-55, spec 030), JPEG, WebP (spec 039), AVIF
//! (spec 087) and TIFF (spec 175), one file per page, and decodes the PNG, JPEG, WebP and AVIF
//! assets an export draws (spec 032). The exporters never see `gafira-render` (ARQ-06): they ask
//! the `PageRenderer` of their `ExportJob` for the pixels of each page.

#![forbid(unsafe_code)]

mod avif;
mod color;
mod decode;
mod jpeg_export;
mod palette;
mod png_export;
mod raster;
mod tiff_export;
mod webp_export;

pub use avif::{
    AVIF_EFFORT, AVIF_FORMAT, AVIF_LEVEL, AVIF_QUALITY, AvifExporter, avif_quality, register,
};
pub use color::COLOR_SPACE;
pub use decode::RasterDecoder;
/// Moved to `gafira-raster` (spec 033); kept here for the exporters.
pub use gafira_raster::straight_srgb8;
pub use jpeg_export::{
    JPEG_COLOR, JPEG_FORMAT, JPEG_LEVEL, JPEG_PROGRESSIVE, JpegExporter, QUALITY, jpeg_quality,
};
pub use png_export::{PNG_COLORS, PNG_DITHER, PNG_FORMAT, PNG_QUALITY, PngExporter};
pub use raster::{CUSTOM, MAX_SIDE, SCALE, TRANSPARENT, drawn_scale, page_pixels, part_pixels};
pub use tiff_export::{
    TIFF_COMPRESSION, TIFF_DPI, TIFF_DPI_CUSTOM, TIFF_FORMAT, TiffExporter, chosen_dpi,
};
pub use webp_export::{
    WEBP_FORMAT, WEBP_LEVEL, WEBP_LOSSLESS, WEBP_QUALITY, WebpExporter, webp_quality,
};
