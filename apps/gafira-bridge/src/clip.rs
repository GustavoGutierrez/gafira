//! What a clip may be and where it goes (spec 140, S140-02, S140-03): the
//! formats Gafira opens, checked by their bytes; a safe file name; a
//! folder per month; a name that never overwrites another file.

use std::path::{Path, PathBuf};

/// The largest file a clip may carry: its Base64 form must fit in the
/// browser's 64 MiB message (S140-02).
pub const MAX_FILE: usize = 45 * 1024 * 1024;

/// The extensions Gafira opens and a clip may carry.
pub const ACCEPTED: [&str; 9] = [
    "png", "jpg", "jpeg", "webp", "avif", "svg", "pdf", "glb", "obj",
];

/// The Biblioteca tab a clip lands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Image,
    Design,
    Model3d,
}

impl Kind {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Design => "design",
            Self::Model3d => "model3d",
        }
    }
}

/// A clip's format: the extension it is saved with and its tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub ext: &'static str,
    pub kind: Kind,
}

/// Why a clip was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Empty,
    TooLarge,
    Unsupported,
}

/// The format of `bytes`, told by their content; `declared` (the
/// extension of the name or of the MIME type) only decides between the
/// text formats, SVG and OBJ, which have no magic number.
///
/// # Errors
/// When the bytes are empty, too large or of no format Gafira opens.
pub fn format_of(bytes: &[u8], declared: Option<&str>) -> Result<Format, Refusal> {
    if bytes.is_empty() {
        return Err(Refusal::Empty);
    }
    if bytes.len() > MAX_FILE {
        return Err(Refusal::TooLarge);
    }
    if let Some(ext) = magic(bytes) {
        return Ok(Format {
            ext,
            kind: kind_of(ext),
        });
    }
    let declared = declared.map(str::to_ascii_lowercase);
    let ext = match declared.as_deref() {
        Some("svg") if looks_like_svg(bytes) => "svg",
        Some("obj") if looks_like_obj(bytes) => "obj",
        _ => return Err(Refusal::Unsupported),
    };
    Ok(Format {
        ext,
        kind: kind_of(ext),
    })
}

fn kind_of(ext: &str) -> Kind {
    match ext {
        "svg" | "pdf" => Kind::Design,
        "glb" | "obj" => Kind::Model3d,
        _ => Kind::Image,
    }
}

/// The binary formats Gafira opens, by their first bytes.
fn magic(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"\xFF\xD8\xFF") {
        Some("jpg")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if is_avif(bytes) {
        Some("avif")
    } else if bytes.starts_with(b"glTF") {
        Some("glb")
    } else if bytes[..bytes.len().min(1024)]
        .windows(5)
        .any(|w| w == b"%PDF-")
    {
        Some("pdf")
    } else {
        None
    }
}

/// An ISO BMFF `ftyp` box whose major or compatible brands name AVIF.
fn is_avif(bytes: &[u8]) -> bool {
    if bytes.len() < 16 || &bytes[4..8] != b"ftyp" {
        return false;
    }
    let size = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    let end = size.clamp(16, 256).min(bytes.len());
    let brand = |b: &[u8]| b == b"avif" || b == b"avis";
    brand(&bytes[8..12]) || bytes[16..end].chunks_exact(4).any(brand)
}

/// The start of the file as text, when it is UTF-8 without NUL bytes.
fn text_head(bytes: &[u8]) -> Option<&str> {
    let head = &bytes[..bytes.len().min(4096)];
    if head.contains(&0) {
        return None;
    }
    let head = match std::str::from_utf8(head) {
        Ok(text) => text,
        // A cut in the middle of a character at the end is fine.
        Err(error) if error.error_len().is_none() => {
            std::str::from_utf8(&head[..error.valid_up_to()]).ok()?
        }
        Err(_) => return None,
    };
    Some(head.trim_start_matches('\u{feff}').trim_start())
}

fn looks_like_svg(bytes: &[u8]) -> bool {
    text_head(bytes).is_some_and(|head| {
        let lower = head.to_ascii_lowercase();
        lower.starts_with('<') && lower.contains("<svg") && !lower.contains("<html")
    })
}

fn looks_like_obj(bytes: &[u8]) -> bool {
    text_head(bytes).is_some_and(|head| {
        head.lines()
            .map(str::trim_start)
            .any(|line| line.starts_with("v ") || line.starts_with("f "))
    })
}

/// The extension a MIME type stands for, when Gafira opens it.
#[must_use]
pub fn ext_of_mime(mime: &str) -> Option<&'static str> {
    let essence = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    Some(match essence.as_str() {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" | "image/pjpeg" => "jpg",
        "image/webp" => "webp",
        "image/avif" => "avif",
        "image/svg+xml" => "svg",
        "application/pdf" => "pdf",
        "model/gltf-binary" => "glb",
        "model/obj" => "obj",
        _ => return None,
    })
}

/// A file name safe on every system, with `ext`: no folders, no reserved
/// characters or names, at most 80 characters before the extension.
#[must_use]
pub fn safe_name(raw: &str, ext: &str) -> String {
    const MAX_STEM: usize = 80;
    let last = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let clean: String = last
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        .collect();
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace());
    // The extension it came with goes when it is one of a known format: the
    // bytes decide it.
    let stem = match clean.rsplit_once('.') {
        Some((stem, old)) if ACCEPTED.contains(&old.to_ascii_lowercase().as_str()) => stem,
        _ => clean,
    };
    let stem = stem.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let mut stem: String = stem.chars().take(MAX_STEM).collect();
    let stem_trimmed = stem.trim_end_matches(|c: char| c == '.' || c.is_whitespace());
    stem.truncate(stem_trimmed.len());
    if stem.is_empty() {
        stem.push_str("clip");
    }
    let device = stem.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((device.starts_with("COM") || device.starts_with("LPT"))
            && device.len() == 4
            && device.as_bytes()[3].is_ascii_digit());
    if reserved {
        stem.insert(0, '_');
    }
    format!("{stem}.{ext}")
}

/// The folder of the month `seconds` (since the Unix epoch) falls in,
/// `YYYY-MM`, in UTC.
#[must_use]
pub fn month(seconds: i64) -> String {
    // Days to the civil date (Howard Hinnant's algorithm).
    let z = seconds.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}")
}

/// The candidate paths for `name` in `folder`: `name`, then `stem (2).ext`,
/// `stem (3).ext`... The caller takes the first it can create.
pub fn candidates(folder: &Path, name: &str) -> impl Iterator<Item = PathBuf> {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let (stem, ext) = (stem.to_owned(), ext.to_owned());
    let folder = folder.to_path_buf();
    (1..=1000).map(move |n| {
        let file = match (n, ext.is_empty()) {
            (1, true) => stem.clone(),
            (1, false) => format!("{stem}.{ext}"),
            (_, true) => format!("{stem} ({n})"),
            (_, false) => format!("{stem} ({n}).{ext}"),
        };
        folder.join(file)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
    const JPG: &[u8] = b"\xFF\xD8\xFF\xE0\0\x10JFIF";
    const WEBP: &[u8] = b"RIFF\x24\0\0\0WEBPVP8 ";
    const AVIF: &[u8] = b"\0\0\0\x1cftypavif\0\0\0\0avifmif1";
    const PDF: &[u8] = b"%PDF-1.7\n%\xE2\xE3";
    const GLB: &[u8] = b"glTF\x02\0\0\0";

    fn ok(bytes: &[u8], declared: Option<&str>) -> (&'static str, Kind) {
        let format = format_of(bytes, declared).expect("accepted");
        (format.ext, format.kind)
    }

    // S140-02: the binary formats are told by their magic numbers, whatever
    // name they came with; SVG and PDF are designs, GLB a 3D model.
    #[test]
    fn s140_02_binary_formats_by_magic() {
        assert_eq!(ok(PNG, Some("png")), ("png", Kind::Image));
        assert_eq!(ok(JPG, Some("jpeg")), ("jpg", Kind::Image));
        assert_eq!(ok(WEBP, Some("jpg")), ("webp", Kind::Image), "bytes win");
        assert_eq!(ok(AVIF, None), ("avif", Kind::Image));
        assert_eq!(ok(PDF, Some("pdf")), ("pdf", Kind::Design));
        assert_eq!(ok(GLB, Some("bin")), ("glb", Kind::Model3d));
    }

    // S140-02: SVG and OBJ are text; they need their name and content that
    // looks like them.
    #[test]
    fn s140_02_text_formats_need_name_and_content() {
        let svg = "\u{feff}<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
        assert_eq!(ok(svg.as_bytes(), Some("svg")), ("svg", Kind::Design));
        assert_eq!(
            format_of(b"<html><body>hi</body></html>", Some("svg")),
            Err(Refusal::Unsupported)
        );
        assert_eq!(format_of(svg.as_bytes(), None), Err(Refusal::Unsupported));
        let obj = b"# cube\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
        assert_eq!(ok(obj, Some("obj")), ("obj", Kind::Model3d));
        assert_eq!(
            format_of(b"v 0 0 0\0\0binary", Some("obj")),
            Err(Refusal::Unsupported)
        );
        assert_eq!(
            format_of(b"hello world", Some("obj")),
            Err(Refusal::Unsupported)
        );
    }

    // S140-02: nothing, too much, or a format Gafira does not open (GIF,
    // video, an executable named .png) is refused.
    #[test]
    fn s140_02_refusals() {
        assert_eq!(format_of(b"", Some("png")), Err(Refusal::Empty));
        let mut big = PNG.to_vec();
        big.resize(MAX_FILE + 1, 0);
        assert_eq!(format_of(&big, Some("png")), Err(Refusal::TooLarge));
        assert_eq!(
            format_of(b"GIF89a\x01\0\x01\0", Some("gif")),
            Err(Refusal::Unsupported)
        );
        assert_eq!(
            format_of(b"\0\0\0\x18ftypmp42", Some("mp4")),
            Err(Refusal::Unsupported)
        );
        assert_eq!(
            format_of(b"MZ\x90\0\x03", Some("png")),
            Err(Refusal::Unsupported)
        );
    }

    // S140-02: the MIME types the extension may send.
    #[test]
    fn s140_02_mime_types() {
        assert_eq!(ext_of_mime("image/png"), Some("png"));
        assert_eq!(ext_of_mime("IMAGE/JPEG; charset=x"), Some("jpg"));
        assert_eq!(ext_of_mime("image/svg+xml"), Some("svg"));
        assert_eq!(ext_of_mime("application/pdf"), Some("pdf"));
        assert_eq!(ext_of_mime("model/gltf-binary"), Some("glb"));
        assert_eq!(ext_of_mime("image/gif"), None);
    }

    // S140-03: the name keeps only its last part, loses what a system
    // forbids, never is a reserved device name, and gets the real extension.
    #[test]
    fn s140_03_safe_names() {
        assert_eq!(safe_name("../../etc/passwd", "png"), "passwd.png");
        assert_eq!(safe_name("C:\\Users\\x\\foto.JPG", "jpg"), "foto.jpg");
        assert_eq!(safe_name("a<b>c:d\"e|f?g*h.webp", "webp"), "abcdefgh.webp");
        assert_eq!(safe_name("  .hidden. ", "png"), "hidden.png");
        assert_eq!(safe_name("CON.png", "png"), "_CON.png");
        assert_eq!(safe_name("lpt1", "svg"), "_lpt1.svg");
        assert_eq!(safe_name("", "png"), "clip.png");
        assert_eq!(safe_name("....", "pdf"), "clip.pdf");
        assert_eq!(safe_name("tab\there\nnew", "png"), "tabherenew.png");
        assert_eq!(
            safe_name("foto.jpg", "webp"),
            "foto.webp",
            "the bytes' type"
        );
        assert_eq!(safe_name("archive.tar", "png"), "archive.tar.png");
        let long = "ñ".repeat(200);
        let name = safe_name(&long, "png");
        assert_eq!(name.chars().count(), 84);
        assert!(name.ends_with(".png"));
    }

    // S140-03: clips go in a folder per month, in UTC.
    #[test]
    fn s140_03_month_folders() {
        assert_eq!(month(0), "1970-01");
        assert_eq!(month(951_782_400), "2000-02-29".get(..7).expect("ascii"));
        assert_eq!(month(1_798_761_599), "2026-12");
        assert_eq!(month(1_798_761_600), "2027-01");
    }

    // S140-03: a taken name gets a number, so nothing is overwritten.
    #[test]
    fn s140_03_numbered_candidates() {
        let folder = Path::new("/c");
        let names: Vec<PathBuf> = candidates(folder, "foto.png").take(3).collect();
        assert_eq!(
            names,
            [
                PathBuf::from("/c/foto.png"),
                PathBuf::from("/c/foto (2).png"),
                PathBuf::from("/c/foto (3).png")
            ]
        );
        assert_eq!(candidates(folder, "foto.png").count(), 1000, "bounded");
    }
}
