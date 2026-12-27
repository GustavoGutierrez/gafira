//! Layer-1 document model for Gafira: `Document -> Page -> Node`.
//!
//! Pure domain code: no I/O, no `unsafe`. Depends only on `gafira-geom`,
//! `gafira-color` and `gafira-time`, the timeline edge of ADR 0007 whose
//! trigger is `Page.duration`; geometry types are always imported through
//! `gafira_geom`.

#![forbid(unsafe_code)]

mod arena;
mod background;
mod blend;
mod chart;
mod content_hash;
pub mod contract;
mod data;
mod document;
mod dpi;
mod edit;
mod effect;
mod element;
mod error;
mod finish;
pub mod flow;
mod formula;
mod frame;
mod frame_pop;
mod fusion;
mod gauge;
mod gradient;
mod ids;
mod image;
mod image_look;
mod indicator;
mod json;
mod layout;
mod line;
mod mockup;
mod model3d;
mod motion;
pub mod msg;
mod node;
mod page;
mod page_size;
mod people;
mod pixelate;
mod placement;
mod project_id;
mod qr;
mod recolor;
mod reflection;
mod route;
mod show_when;
mod table;
mod tables;
mod text;
mod text_effect;
mod text_path;
mod theme;
pub mod timeline;
mod transition;
mod validate;
pub mod visit;

pub use background::{BackgroundFit, PageBackground, PatternKind, ShapePattern};
pub use blend::BlendMode;
pub use chart::{
    ChartCombine, ChartKind, ChartLabels, ChartNode, ChartScale, ChartText, LabelFit,
    MAX_CHART_COLORS, Shades,
};
pub use content_hash::ContentHash;
pub use data::{
    BulkProfile, DataColumn, DataProblem, DataRow, DataSet, DataSource, FileCase, FileExtension,
    FileKind, FileSource, FileSpaces, MissingFile,
};
pub use document::Document;
pub use dpi::Dpi;
pub use edit::{DocMut, EditToken};
pub use effect::{EffectProblem, Light, ShapeEffect};
pub use element::ElementBase;
pub use error::{NodeField, PathProblem, ValidationError};
pub use finish::{
    ArtisticFinish, ArtisticMedium, BlurEdge, BlurFinish, BlurKind, BrushSource, BuiltinBrush,
    BuiltinPaper, BuiltinTexture, DEFAULT_LIGHT_AZIMUTH_DEG, DEFAULT_LIGHT_ELEVATION_DEG,
    FinishProblem, FinishShadowKind, FinishStack, GlassFinish, MaterialTexture, OutlineColor,
    OutlineFinish, OutlineKind, OutlinePosition, OutlineShape, PaintKind, PaperSource,
    ReliefFinish, ReliefKind, ReliefProfile, ShadowFinish, ShadowLayer, ShadowStyle, TextureCorner,
    TextureFinish, TextureMode, TextureSource, TextureWrap,
};
pub use formula::{Formula, FormulaStyle};
pub use frame::{Fit, FrameContent, FrameNode};
pub use frame_pop::{FramePop, PopEdit, PopSide};
pub use fusion::{FusionFinish, FusionKind, FusionStroke};
pub use gauge::{GaugePart, GaugeRole};
pub use gradient::{Gradient, GradientKind, GradientProblem, GradientStop};
pub use ids::{ClipId, IdSpaceExhausted, MarkerId, NodeId, PageId, SequenceId, TrackId};
pub use image::{ImageEdit, ImageNode};
pub use image_look::{
    ColorShift, CropShape, ImageAdjust, ImageArt, ImageArtMedium, ImageCrop, ImageFilter,
    ImageLook, ImageShadow, ImageZone, ShadowKind, ZoneKind,
};
pub use indicator::{Indicator, IndicatorWords, Symbol, proportion};
pub use json::LoadError;
pub use layout::{
    GridSettings, GridStyle, Guide, GuideAxis, GuideSet, Margins, PageField, PageLayoutError,
    check_bleed,
};
pub use line::{Anchor, Attachment, LineCap, LineDash, LineEnd, LineNode, line_pieces};
pub use mockup::{
    MAX_MOCKUP_SURFACES, MOCKUP_RENDER_VERSION, MOCKUP_SLEEVE_RENDER_VERSION, MockupCategory,
    MockupDisplacement, MockupFit, MockupLightMode, MockupLighting, MockupNode, MockupProjection,
    MockupSettings, MockupSurface,
};
pub use model3d::{Model3dCamera, Model3dFormat, Model3dLighting, Model3dNode, Model3dProjection};
pub use motion::{Motion, Plays};
pub use node::{
    ExtensionNode, GroupNode, MAX_EXTENSION_DEPTH, Node, NodeKind, PathCommand, ShapeGeometry,
    ShapeNode, ShapePath, ShapeStroke, ShapeText, StrokeCap, StrokeDash, StrokeJoin, VerticalAlign,
};
pub use page::Page;
pub use page_size::{Axis, PageSize, PageSizeError};
pub use people::{PeopleOutline, PeopleStroke, PeopleStyle, StrokeLook, StrokeMaterial};
pub use pixelate::{ImagePixelate, PixelShape};
pub use placement::{Flip, Placement};
pub use project_id::{ProjectId, ProjectIdError};
pub use qr::{
    QrBody, QrCoin, QrContact, QrContactFormat, QrContent, QrEcc, QrEyeBall, QrEyeFrame, QrFill,
    QrLogo, QrNode, QrStyle, QrWifiSecurity,
};
pub use recolor::ImageRecolor;
pub use reflection::{ReflectionFinish, ReflectionSide};
pub use route::{
    ELBOW_RADIUS, ELBOW_STUB, LinePath, LineRoute, RoutePiece, SegmentShift, bend_of, bend_point,
    elbow_route, outside,
};
pub use show_when::{Compare, Condition, ShowWhen};
pub use table::{CellBorders, CellMerge, CellStyle, TableCell, TableNode};
pub use tables::{
    DataLink, DataTable, FieldType, FigureLink, LinkedMeasure, LinkedRecords, SeriesLink,
    TableField, TableRecord,
};
pub use text::{
    NO_LANGUAGE, Paragraph, RichText, Span, SpanStyle, TextAlign, TextNode, TextSizing, face_key,
    nearest_face,
};
pub use text_effect::{TextEffect, TextEffectKind, TextEffectNumber};
pub use text_path::TextPath;
pub use theme::{
    ColorLink, ColorRole, FontLink, PAPER, PageTheme, PaintSlot, TextRole, ThemeLinks,
    set_text_family, text_family,
};
pub use timeline::{
    AssetEntry, AssetRef, AssetStorage, AssetTable, Clip, ClipSource, Marker, PixelSize, Sequence,
    Speed, TimelineError, Track, TrackKind,
};
pub use transition::{PageTransition, TransitionCorner, TransitionDirection, TransitionKind};
