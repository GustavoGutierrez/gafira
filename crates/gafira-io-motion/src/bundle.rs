//! dotLottie packages (spec 173): a ZIP with a manifest, one or more
//! animations and their pictures, versions 1 and 2.

use std::io::{Cursor, Read};

use serde_json::Value;

use crate::{MAX_UNPACKED, MotionError, corrupt, lottie};

/// The most files of a package.
const MOST_FILES: usize = 1000;

pub(crate) struct Opened {
    pub(crate) names: Vec<String>,
    pub(crate) name: String,
    pub(crate) animation: lottie::Animation,
}

/// Opens the package `bytes` and its animation `wanted`, or the one it says
/// it starts with, or its first one.
pub(crate) fn open(bytes: &[u8], wanted: Option<&str>) -> Result<Opened, MotionError> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(corrupt)?;
    if zip.len() > MOST_FILES {
        return Err(MotionError::TooLarge);
    }
    for i in 0..zip.len() {
        let file = zip.by_index_raw(i).map_err(corrupt)?;
        // No path out of it, no links and no secrets.
        if file.enclosed_name().is_none() || file.is_symlink() || file.encrypted() {
            return Err(corrupt("the package has a file that is not allowed"));
        }
    }
    let mut left = MAX_UNPACKED;
    let mut read = |name: &str| -> Result<Option<Vec<u8>>, MotionError> {
        let mut file = match zip.by_name(name) {
            Ok(file) => file,
            Err(zip::result::ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(corrupt(error)),
        };
        let mut out = Vec::new();
        // What is read counts, not what the package says it holds.
        let got = file.by_ref().take(left + 1).read_to_end(&mut out);
        let got = got.map_err(corrupt)? as u64;
        left = left.checked_sub(got).ok_or(MotionError::TooLarge)?;
        Ok(Some(out))
    };
    // Another kind of ZIP is not taken for one.
    let manifest = read("manifest.json")?.ok_or(MotionError::Unknown)?;
    let manifest: Value = serde_json::from_slice(&manifest).map_err(corrupt)?;
    let names: Vec<String> = manifest
        .get("animations")
        .and_then(Value::as_array)
        .ok_or(MotionError::Unknown)?
        .iter()
        .filter_map(|a| a.get("id")?.as_str().map(str::to_owned))
        .collect();
    let version = manifest.get("version").map(|v| match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    });
    let second = version.as_deref().is_some_and(|v| v.starts_with('2'));
    let start = if second {
        manifest.get("initial").and_then(|i| i.get("animation"))
    } else {
        manifest.get("activeAnimationId")
    };
    let known = |name: &str| names.iter().any(|n| n == name);
    let name = match wanted {
        Some(name) if known(name) => name.to_owned(),
        Some(_) => return Err(corrupt("the package has no such animation")),
        None => start
            .and_then(Value::as_str)
            .filter(|name| known(name))
            .map(str::to_owned)
            .or_else(|| names.first().cloned())
            .ok_or_else(|| corrupt("the package has no animations"))?,
    };
    let (folder, images) = if second {
        ("a", "i")
    } else {
        ("animations", "images")
    };
    let json = read(&format!("{folder}/{name}.json"))?
        .ok_or_else(|| corrupt("an animation of the package is missing"))?;
    // The pictures it asks for, read once each.
    let read = std::cell::RefCell::new(read);
    let beside = |picture: &str| {
        let picture = picture.rsplit('/').next().unwrap_or(picture);
        (read.borrow_mut())(&format!("{images}/{picture}"))
            .ok()
            .flatten()
    };
    let animation = lottie::Animation::read(&json, &beside)?;
    Ok(Opened {
        names,
        name,
        animation,
    })
}
