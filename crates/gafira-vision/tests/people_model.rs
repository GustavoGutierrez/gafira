//! Spec 125 with the real model, which is not in the repository: set
//! `GAFIRA_PEOPLE_MODEL` to the ONNX file and `GAFIRA_PEOPLE_PHOTOS` to a
//! folder of photos with people; `GAFIRA_ORT_DIR` to an installed ONNX
//! Runtime folder (`onnxruntime-<hash>`) adds that runtime. Without them the
//! test does nothing.

use std::path::PathBuf;
use std::time::Instant;

use gafira_doc::contract::{CancelToken, NoProgress};
use gafira_ports::vision::{Machine, Pixels, VisionModels};
use gafira_vision::Vision;
use gafira_vision::catalog::model;
use gafira_vision::fetch::NoNetwork;

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

// S125-13: the catalogued model finds the people of real photos, each on
// its own, on the processor.
#[test]
fn s125_13_people_in_real_photos() {
    let (Some(file), Some(photos)) = (var("GAFIRA_PEOPLE_MODEL"), var("GAFIRA_PEOPLE_PHOTOS"))
    else {
        return;
    };
    let entry = model("rf-detr-seg-nano").expect("catalogued");
    let bytes = std::fs::read(&file).expect("model");
    assert_eq!(bytes.len() as u64, entry.bytes);
    assert_eq!(blake3::hash(&bytes).to_hex().as_str(), entry.hash);
    let folder = std::env::temp_dir().join(format!("gafira-people-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("folder");
    std::fs::write(folder.join("rf-detr-seg-nano.onnx"), &bytes).expect("copy");
    if let Some(ort) = var("GAFIRA_ORT_DIR") {
        let to = folder.join(ort.file_name().expect("name"));
        std::fs::create_dir_all(&to).expect("ort folder");
        for f in std::fs::read_dir(&ort).expect("ort") {
            let f = f.expect("entry").path();
            std::fs::copy(&f, to.join(f.file_name().expect("name"))).expect("ort copy");
        }
    }
    let machine = Machine {
        threads: std::thread::available_parallelism().map_or(4, usize::from),
        ..Machine::default()
    };
    let vision = Vision::new(folder.clone(), Box::new(NoNetwork), machine);
    let start = Instant::now();
    let detector = vision.detector().expect("a runtime runs it");
    eprintln!("loaded in {:?}", start.elapsed());
    let mut names: Vec<PathBuf> = std::fs::read_dir(&photos)
        .expect("photos")
        .map(|e| e.expect("entry").path())
        .collect();
    names.sort();
    for name in names {
        let Ok(photo) = image::open(&name) else {
            continue;
        };
        let rgba = photo.to_rgba8();
        let (w, h) = rgba.dimensions();
        let pixels = Pixels::new(w, h, rgba.into_raw()).expect("pixels");
        let start = Instant::now();
        let mask = detector
            .people(&pixels, &NoProgress, &CancelToken::new())
            .expect("people");
        eprintln!(
            "{}: {} people {:?} in {:?}",
            name.display(),
            mask.count(),
            mask.scores,
            start.elapsed()
        );
        assert!(mask.count() >= 1, "{}", name.display());
        if let Some(out) = var("GAFIRA_PEOPLE_OUT") {
            let grey: Vec<u8> = mask.labels.iter().map(|l| l.saturating_mul(40)).collect();
            let img = image::GrayImage::from_raw(mask.width, mask.height, grey).expect("mask");
            let stem = name
                .file_stem()
                .expect("stem")
                .to_string_lossy()
                .to_string();
            img.save(out.join(format!("{stem}.png"))).expect("save");
        }
    }
    let _ = std::fs::remove_dir_all(folder);
}
