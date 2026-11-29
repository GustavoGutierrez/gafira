//! «Imprimir» (spec 124): the printers of the system and a PDF sent to
//! one of them. `gafira-platform` implements it.

use std::io;
use std::path::Path;

/// A printer of the system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Printer {
    /// The name the system knows it by.
    pub name: String,
    /// Whether it is the default printer.
    pub default: bool,
}

/// Portrait, landscape or as the page comes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Auto,
    Portrait,
    Landscape,
}

/// One side, or both turning on the long or the short edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Duplex {
    #[default]
    Off,
    LongEdge,
    ShortEdge,
}

/// How a job is printed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintOptions {
    pub printer: String,
    /// The job's name in the printer's queue.
    pub title: String,
    pub copies: u32,
    /// A CUPS media name (`A4`, `Letter`…); `None` keeps the printer's.
    pub media: Option<String>,
    pub orientation: Orientation,
    /// Fit each page to the paper; otherwise print it at its size.
    pub fit: bool,
    pub gray: bool,
    pub duplex: Duplex,
}

/// The printers of the system.
pub trait Printing: Send + Sync {
    /// The printers, the default one first.
    ///
    /// # Errors
    /// The I/O error when the system cannot be asked.
    fn printers(&self) -> io::Result<Vec<Printer>>;

    /// Sends the PDF at `path` as `options` say; what the system answered.
    ///
    /// # Errors
    /// The I/O error, or what the system said when it refused the job.
    fn print_pdf(&self, path: &Path, options: &PrintOptions) -> io::Result<String>;

    /// Opens the printer settings of the system.
    ///
    /// # Errors
    /// The I/O error when they cannot be opened.
    fn open_settings(&self) -> io::Result<()>;
}
