//! The files of the connected columns of bulk create (spec 143): the folder
//! of a column is listed once, a cell becomes a file name by the column's
//! rules, and a file is read once however many rows name it. Photos go in
//! the content store, never in the open document.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use gafira_bulk::{Found, Media, NameError, SvgArt, SvgPart};
use gafira_doc::{AssetEntry, AssetRef, AssetStorage, DataSet, FileKind, FileSource, FrameContent};
use gafira_ports::store::ContentStore;

/// The largest file a column reads, in bytes.
const MAX_FILE: u64 = 256 * 1024 * 1024;

/// Where the file of a cell is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lookup {
    /// The file, in the column's folder.
    Found(PathBuf),
    /// The cell names no file: empty, outside the folder, no extension.
    NoName(NameError),
    /// The column has no folder, or it cannot be read.
    NoFolder,
    /// No file of that name in the folder.
    Missing(String),
    /// Several files that differ only in case.
    Duplicate(Vec<String>),
}

/// How the cells of a column fare, for the panel (S143-14).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    pub found: usize,
    pub missing: usize,
    pub duplicate: usize,
}

/// The files of the plain files in `folder`, by name.
pub(crate) fn list_folder(folder: &Path) -> std::io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type().is_ok_and(|t| t.is_file()) {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(names)
}

/// Reads the files of the connected columns of a table.
pub(crate) struct FileReader {
    set: Arc<DataSet>,
    store: Option<Arc<dyn ContentStore>>,
    listings: Mutex<HashMap<String, Option<Arc<Vec<String>>>>>,
    read: Mutex<HashMap<(PathBuf, bool), Media>>,
}

impl FileReader {
    /// A reader over `set` that stores the photos it reads in `store`; with
    /// none it only finds the files.
    pub(crate) fn new(set: Arc<DataSet>, store: Option<Arc<dyn ContentStore>>) -> Self {
        Self {
            set,
            store,
            listings: Mutex::new(HashMap::new()),
            read: Mutex::new(HashMap::new()),
        }
    }

    fn source(&self, key: &str) -> Option<&FileSource> {
        self.set.column_by_key(key)?.source.as_ref()
    }

    fn listing(&self, folder: &str) -> Option<Arc<Vec<String>>> {
        let mut listings = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
        listings
            .entry(folder.to_owned())
            .or_insert_with(|| {
                if folder.is_empty() {
                    return None;
                }
                list_folder(Path::new(folder)).ok().map(Arc::new)
            })
            .clone()
    }

    /// Where the file of the cell of `key` in `row` is.
    pub(crate) fn lookup(&self, key: &str, row: usize) -> Lookup {
        let Some((source, column)) = self
            .set
            .column_by_key(key)
            .and_then(|c| c.source.as_ref().map(|s| (s, c.id)))
        else {
            return Lookup::NoFolder;
        };
        let cell = self.set.value(row, column).unwrap_or_default();
        let names = match gafira_bulk::file_names(source, cell) {
            Ok(names) => names,
            Err(why) => return Lookup::NoName(why),
        };
        let Some(listing) = self.listing(&source.folder) else {
            return Lookup::NoFolder;
        };
        match gafira_bulk::find_in(&listing, &names) {
            Found::One(name) => Lookup::Found(Path::new(&source.folder).join(name)),
            Found::Missing => Lookup::Missing(names.first().cloned().unwrap_or_default()),
            Found::Duplicate(names) => Lookup::Duplicate(names),
        }
    }

    /// How the cells of `key` fare over `rows`; an empty cell is neither
    /// found nor missing.
    pub(crate) fn tally(&self, key: &str, rows: impl Iterator<Item = usize>) -> Tally {
        let mut tally = Tally::default();
        for row in rows {
            match self.lookup(key, row) {
                Lookup::Found(_) => tally.found += 1,
                Lookup::NoName(NameError::Empty) => {}
                Lookup::Duplicate(_) => tally.duplicate += 1,
                Lookup::NoName(_) | Lookup::NoFolder | Lookup::Missing(_) => tally.missing += 1,
            }
        }
        tally
    }

    /// The file of the cell of `key` in `row`, read: a photo put in the
    /// store, or an SVG as pieces. Missing when it cannot be found or read.
    pub(crate) fn media(&self, key: &str, row: usize) -> Media {
        let Some(source) = self.source(key) else {
            return Media::Missing;
        };
        let Lookup::Found(path) = self.lookup(key, row) else {
            return Media::Missing;
        };
        let at = (path.clone(), source.svg_colors);
        if let Some(media) = self
            .read
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&at)
        {
            return media.clone();
        }
        let media = match source.kind {
            FileKind::Image => self.photo(&path),
            FileKind::Svg => svg(&path, source.svg_colors),
        }
        .unwrap_or(Media::Missing);
        self.read
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(at, media.clone());
        media
    }

    fn photo(&self, path: &Path) -> Option<Media> {
        let store = self.store.as_ref()?;
        let bytes = read(path)?;
        let natural = image::ImageReader::new(std::io::Cursor::new(&bytes))
            .with_guessed_format()
            .ok()?
            .into_dimensions()
            .ok()?;
        let hash = store.put(&mut std::io::Cursor::new(&bytes)).ok()?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Some(Media::Image(
            FrameContent {
                asset: AssetRef::new(hash),
                natural,
            },
            AssetEntry {
                name,
                storage: AssetStorage::Embedded,
            },
        ))
    }
}

/// The bytes of `path`, if it is a file of a sane size.
fn read(path: &Path) -> Option<Vec<u8>> {
    let size = std::fs::metadata(path).ok()?.len();
    if size > MAX_FILE {
        return None;
    }
    std::fs::read(path).ok()
}

/// The SVG at `path` as pieces: its strokes turned into outlines when it
/// takes the style of the shape, so it scales as one drawing.
fn svg(path: &Path, own_colours: bool) -> Option<Media> {
    let bytes = read(path)?;
    let drawing = if own_colours {
        gafira_io_vector::svg_drawing(&bytes)
    } else {
        gafira_io_vector::svg_drawing_outlined(&bytes)
    }
    .ok()?;
    let parts: Vec<SvgPart> = drawing
        .shapes
        .into_iter()
        .map(|shape| {
            let (fill, gradient) = match shape.fill {
                Some(gafira_io_vector::Fill::Solid(color)) => (Some(color), None),
                Some(gafira_io_vector::Fill::Gradient(gradient)) => (None, Some(gradient)),
                None => (None, None),
            };
            SvgPart {
                bounds: shape.bounds,
                path: shape.path,
                fill,
                gradient,
                stroke: shape.stroke,
            }
        })
        .collect();
    (!parts.is_empty()).then(|| Media::Svg(Arc::new(SvgArt { parts })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gafira_doc::{DataColumn, DataRow, FileExtension};

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gafira-s143-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    // S143-07: the listing of a folder holds its files, not its folders.
    #[test]
    fn s143_07_list_folder() {
        let dir = scratch("list");
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("ana.png"), b"x").unwrap();
        std::fs::write(dir.join("b.jpg"), b"x").unwrap();
        let mut listing = list_folder(&dir).unwrap();
        listing.sort();
        assert_eq!(listing, ["ana.png", "b.jpg"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // S143-14: the cells of a column, found, missing and duplicate.
    #[test]
    fn s143_14_tally() {
        let dir = scratch("tally");
        for name in ["ana_maria.png", "luis.png", "PEPE.png", "pepe.png"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let mut source = FileSource::new(FileKind::Image);
        source.folder = dir.to_string_lossy().into_owned();
        source.extension = FileExtension::Add("png".into());
        source.spaces = gafira_doc::FileSpaces::Underscore;
        source.case = gafira_doc::FileCase::Lower;
        source.plain = true;
        let mut column = DataColumn::new(1, "Foto", "foto");
        column.source = Some(source);
        let rows = ["Ana María", "Luis", "Eva", "", "Pepe"];
        let set = DataSet {
            columns: vec![column],
            rows: rows
                .iter()
                .enumerate()
                .map(|(i, v)| Arc::new(DataRow::new(i as u64 + 2, vec![(*v).to_owned()])))
                .collect(),
            next_id: 10,
            ..DataSet::default()
        };
        let reader = FileReader::new(Arc::new(set), None);
        assert_eq!(
            reader.lookup("foto", 0),
            Lookup::Found(dir.join("ana_maria.png"))
        );
        assert_eq!(reader.lookup("foto", 2), Lookup::Missing("eva.png".into()));
        assert_eq!(reader.lookup("foto", 3), Lookup::NoName(NameError::Empty));
        assert_eq!(
            reader.tally("foto", 0..rows.len()),
            Tally {
                found: 3,
                missing: 1,
                duplicate: 0
            }
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
