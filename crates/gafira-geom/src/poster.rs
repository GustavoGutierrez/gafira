//! A design printed as a poster over several sheets (spec 145). The whole
//! design is scaled once to its final size; each sheet shows one window of
//! it, so the joins match. Lengths are integer micrometres, counted once;
//! the shown figures are never fed back.

/// A size in micrometres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeUm {
    pub w: i64,
    pub h: i64,
}

impl SizeUm {
    /// The same paper turned: width and height swapped (the art is not
    /// turned).
    #[must_use]
    pub const fn landscape(self) -> Self {
        Self {
            w: self.h,
            h: self.w,
        }
    }
}

/// A rectangle in micrometres, from the top left, Y down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RectUm {
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
}

/// US Letter, 215.9 × 279.4 mm.
pub const LETTER: SizeUm = SizeUm {
    w: 215_900,
    h: 279_400,
};

/// ISO A4, 210 × 297 mm.
pub const A4: SizeUm = SizeUm {
    w: 210_000,
    h: 297_000,
};

/// The most sheets of a poster.
pub const MAX_SHEETS: u32 = 400;

/// The four margins the printer cannot print on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Margins {
    pub left: i64,
    pub right: i64,
    pub top: i64,
    pub bottom: i64,
}

impl Margins {
    /// The same margin on every side.
    #[must_use]
    pub const fn all(side: i64) -> Self {
        Self {
            left: side,
            right: side,
            top: side,
            bottom: side,
        }
    }
}

/// What sets the size of the poster.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeMode {
    /// So many sheets wide, their printable width filled.
    Columns(u32),
    /// This final width.
    Width(i64),
    /// This final height.
    Height(i64),
}

/// The settings of a poster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PosterOptions {
    /// The sheet, already turned for its orientation.
    pub paper: SizeUm,
    pub margins: Margins,
    /// The band each side keeps for the cut marks, inside the margins.
    pub guides: i64,
    /// The strip of the design repeated on neighbouring sheets.
    pub overlap: i64,
    pub size: SizeMode,
}

/// A wrong setting, by the field to fix (S145-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PosterError {
    /// The design has no area.
    Source,
    /// A margin below zero.
    Margins,
    /// A mark band below zero.
    Guides,
    /// Margins and marks leave nothing of the sheet.
    NoRoom,
    /// An overlap below zero or as wide as the printable part.
    Overlap,
    /// No size, or no sheets.
    Size,
    /// More than [`MAX_SHEETS`].
    TooManySheets,
}

/// One sheet: where it is in the grid, its number, the window of the
/// poster it prints and where that window goes on the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    /// From 0, top to bottom.
    pub row: u32,
    /// From 0, left to right.
    pub col: u32,
    /// From 1: a row after another, left to right.
    pub page: u32,
    /// The window, in the poster.
    pub poster: RectUm,
    /// The same window on the sheet, at its real size.
    pub paper: RectUm,
}

/// The sheets of a poster.
#[derive(Clone, Debug, PartialEq)]
pub struct PosterPlan {
    pub paper: SizeUm,
    /// The final size of the design.
    pub poster: SizeUm,
    pub columns: u32,
    pub rows: u32,
    pub tiles: Vec<Tile>,
}

/// `1 + ceil(max(0, length - first) / step)`: the sheets along one side.
fn sheets(length: i64, first: i64, step: i64) -> Option<i64> {
    let beyond = (length - first).max(0);
    Some(1 + beyond.checked_add(step - 1)? / step)
}

/// `length × num / den` to the nearest micrometre.
fn scaled(length: i64, num: f64, den: f64) -> Option<i64> {
    let value = (length as f64 * num / den).round();
    (value.is_finite() && value >= 1.0 && value < i64::MAX as f64 / 4.0).then_some(value as i64)
}

/// The sheets of a design of proportions `source` (its width and height in
/// any one unit) printed as `options` say: scaled once, anchored at the top
/// left, a row after another (§5).
///
/// # Errors
/// The first setting that is wrong, by [`PosterError`].
pub fn plan(source: (f64, f64), options: &PosterOptions) -> Result<PosterPlan, PosterError> {
    let (a, b) = source;
    if !(a.is_finite() && b.is_finite() && a > 0.0 && b > 0.0) {
        return Err(PosterError::Source);
    }
    let m = options.margins;
    if [m.left, m.right, m.top, m.bottom].iter().any(|v| *v < 0) {
        return Err(PosterError::Margins);
    }
    if options.guides < 0 {
        return Err(PosterError::Guides);
    }
    let paper = options.paper;
    let w = paper.w - m.left - m.right - 2 * options.guides;
    let h = paper.h - m.top - m.bottom - 2 * options.guides;
    if paper.w <= 0 || paper.h <= 0 || w <= 0 || h <= 0 {
        return Err(PosterError::NoRoom);
    }
    let s = options.overlap;
    if s < 0 || s >= w.min(h) {
        return Err(PosterError::Overlap);
    }
    let (dx, dy) = (w - s, h - s);
    let (width, height) = match options.size {
        SizeMode::Columns(0) => return Err(PosterError::Size),
        SizeMode::Columns(c) => {
            let width = i64::from(c - 1)
                .checked_mul(dx)
                .and_then(|v| v.checked_add(w))
                .ok_or(PosterError::TooManySheets)?;
            (
                width,
                scaled(width, b, a).ok_or(PosterError::TooManySheets)?,
            )
        }
        SizeMode::Width(v) | SizeMode::Height(v) if v <= 0 => return Err(PosterError::Size),
        SizeMode::Width(width) => (
            width,
            scaled(width, b, a).ok_or(PosterError::TooManySheets)?,
        ),
        SizeMode::Height(height) => (
            scaled(height, a, b).ok_or(PosterError::TooManySheets)?,
            height,
        ),
    };
    let too_many = PosterError::TooManySheets;
    let columns = sheets(width, w, dx).ok_or(too_many)?;
    let rows = sheets(height, h, dy).ok_or(too_many)?;
    let total = columns.checked_mul(rows).ok_or(too_many)?;
    if total > i64::from(MAX_SHEETS) {
        return Err(too_many);
    }
    let (columns, rows) = (columns as u32, rows as u32);
    let mut tiles = Vec::with_capacity(total as usize);
    for row in 0..rows {
        for col in 0..columns {
            let x = i64::from(col) * dx;
            let y = i64::from(row) * dy;
            let tw = (x + w).min(width) - x;
            let th = (y + h).min(height) - y;
            tiles.push(Tile {
                row,
                col,
                page: row * columns + col + 1,
                poster: RectUm { x, y, w: tw, h: th },
                paper: RectUm {
                    x: m.left + options.guides,
                    y: m.top + options.guides,
                    w: tw,
                    h: th,
                },
            });
        }
    }
    Ok(PosterPlan {
        paper,
        poster: SizeUm {
            w: width,
            h: height,
        },
        columns,
        rows,
        tiles,
    })
}

/// Micrometres in PDF points (1/72 in).
#[must_use]
pub fn um_to_points(um: i64) -> f64 {
    um as f64 * 72.0 / 25_400.0
}

/// The resolution a photo of `pixels` gets printed at `poster` size: the
/// lower of its two sides, in pixels per inch.
#[must_use]
pub fn effective_ppi(pixels: (u32, u32), poster: SizeUm) -> f64 {
    let along = |px: u32, um: i64| f64::from(px) * 25_400.0 / um as f64;
    along(pixels.0, poster.w).min(along(pixels.1, poster.h))
}
