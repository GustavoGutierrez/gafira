//! Spec 173: the files made for its acceptance, and the variants CA-06 asks
//! for, written here.

use std::io::Write;
use std::num::NonZeroU32;
use std::sync::Arc;

use gafira_io_motion::{Blocker, MotionError, Picture, Player, moves};

fn file(name: &str) -> Arc<[u8]> {
    let path = format!("{}/tests/files/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("the file").into()
}

fn open(name: &str) -> Player {
    Player::open(&file(name), None).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The middle of the pixels `is` takes, in pixels of the picture.
fn middle(picture: &Picture, is: impl Fn([u8; 4]) -> bool) -> Option<(f64, f64)> {
    let (mut x, mut y, mut n) = (0.0, 0.0, 0.0);
    for (i, p) in picture.rgba.chunks_exact(4).enumerate() {
        if is([p[0], p[1], p[2], p[3]]) {
            x += f64::from(i as u32 % picture.width) + 0.5;
            y += f64::from(i as u32 / picture.width) + 0.5;
            n += 1.0;
        }
    }
    (n > 0.0).then(|| (x / n, y / n))
}

/// The coral ring of the satellite.
fn satellite(p: [u8; 4]) -> bool {
    p[3] > 200 && p[0].abs_diff(0xff) < 14 && p[1].abs_diff(0x69) < 16 && p[2].abs_diff(0x4a) < 20
}

fn near(got: Option<(f64, f64)>, want: (f64, f64), told: &str) {
    let got = got.unwrap_or_else(|| panic!("{told}: nothing there"));
    let off = (got.0 - want.0).hypot(got.1 - want.1);
    assert!(off <= 3.0, "{told}: {got:?}, not {want:?}");
}

fn still(name: &str) -> Picture {
    let image = image::load_from_memory(&file(name))
        .expect("a png")
        .into_rgba8();
    Picture {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    }
}

// §6: the orbit is at the top, right, bottom and left, in every format.
#[test]
fn s173_ca01_every_orbit_goes_round_alike() {
    for name in [
        "orbita.gif",
        "orbita.png",
        "orbita.webp",
        "orbita.json",
        "orbita.svg",
        "sistema.lottie",
    ] {
        let mut player = open(name);
        let info = player.info().clone();
        assert_eq!(info.size, (320, 320), "{name}");
        assert_eq!(info.cycle_us, 2_000_000, "{name}");
        assert_eq!(info.plays, None, "{name}");
        // Backwards too: the start again is the same.
        for ms in [0u32, 500, 1000, 1500, 500, 0] {
            let told = format!("{name} at {ms}");
            let want = middle(&still(&format!("t{ms:04}.png")), satellite).expect("a reference");
            let got = player.draw(u64::from(ms) * 1000, None).expect("drawn");
            assert_eq!((got.width, got.height), (320, 320));
            near(middle(&got, satellite), want, &told);
            assert_eq!(got.rgba[3], 0, "{told}: its corner is clear");
        }
    }
    for name in ["orbita.gif", "orbita.png", "orbita.webp"] {
        assert_eq!(open(name).starts().map(<[u64]>::len), Some(48), "{name}");
        assert!(!open(name).info().scalable);
    }
}

// Drawings are sharp at the size they are asked for; images only get smaller.
#[test]
fn s173_rf04_sizes() {
    for (name, side) in [
        ("orbita.json", 960),
        ("orbita.svg", 960),
        ("orbita.gif", 320),
    ] {
        let big = open(name).draw(500_000, Some(960)).expect("drawn");
        assert_eq!((big.width, big.height), (side, side), "{name}");
        let small = open(name).draw(500_000, Some(80)).expect("drawn");
        assert_eq!((small.width, small.height), (80, 80), "{name}");
    }
}

// §6: a package tells its animations and starts with the one it says.
#[test]
fn s173_ca03_a_package_and_its_animations() {
    let first = open("sistema.lottie");
    assert_eq!(first.info().animations, ["orbita", "inversa"]);
    assert_eq!(first.info().animation.as_deref(), Some("orbita"));
    let mut back = Player::open(&file("sistema.lottie"), Some("inversa")).expect("open");
    let left = middle(&still("t1500.png"), satellite).expect("a reference");
    let got = back.draw(500_000, None).expect("drawn");
    near(middle(&got, satellite), left, "inversa at 500");
    assert!(matches!(
        Player::open(&file("sistema.lottie"), Some("otra")),
        Err(MotionError::Corrupt(_))
    ));
}

// §6: uneven times, a finite repeat and every way of clearing.
#[test]
fn s173_pauses_and_clearing() {
    let mut player = open("pausas.apng");
    assert_eq!(player.info().size, (320, 128));
    assert_eq!(player.info().cycle_us, 1_000_000);
    assert_eq!(player.info().plays, NonZeroU32::new(2));
    assert_eq!(player.starts(), Some(&[0, 100_000, 300_000, 600_000][..]));
    let mut last = None;
    for (at, x) in [
        (0, 48.0),
        (99_999, 48.0),
        (100_000, 123.0),
        (300_000, 198.0),
        (999_999, 273.0),
    ] {
        let picture = player.draw(at, None).expect("drawn");
        // What moves is what is not in every frame.
        let moved = last.replace(picture.clone());
        if let Some(before) = moved.filter(|before: &Picture| before.rgba != picture.rgba) {
            let changed: Vec<f64> = picture
                .rgba
                .chunks_exact(4)
                .zip(before.rgba.chunks_exact(4))
                .enumerate()
                .filter(|(_, (a, b))| a != b)
                .map(|(i, _)| f64::from(i as u32 % picture.width))
                .collect();
            let right = changed.iter().copied().fold(0.0, f64::max);
            assert!(right > x - 1.0 && right < x + 45.0, "{at}: {right}");
        }
    }

    let mut player = open("restaurar.png");
    assert_eq!(player.info().cycle_us, 1_500_000);
    let mut seen = |at: u64| {
        let picture = player.draw(at, None).expect("drawn");
        [32u32, 96, 160].map(|x| {
            let i = ((32 * picture.width + x) * 4) as usize;
            let p = &picture.rgba[i..i + 4];
            match (p[3], p.iter().take(3).enumerate().max_by_key(|(_, v)| **v)) {
                (0, _) | (_, None) => '-',
                (_, Some((i, _))) => ['r', 'g', 'b'][i],
            }
        })
    };
    assert_eq!(seen(0), ['g', '-', '-']);
    assert_eq!(seen(500_000), ['g', 'r', '-']);
    assert_eq!(seen(1_000_000), ['g', '-', 'b']);
    assert_eq!(seen(1_499_999), ['g', '-', 'b']);
}

// §6: what does not move is a still image, and what is broken is refused.
#[test]
fn s173_rf06_still_and_broken_files() {
    for name in ["estatica.png", "estatica.webp", "t0000.png"] {
        assert_eq!(moves(&file(name)), Ok(false), "{name}");
    }
    assert!(Player::open(&file("datos.json"), None).is_err());
    assert!(matches!(
        moves(&file("incompleto.webp")),
        Err(MotionError::Corrupt(_))
    ));
    assert_eq!(moves(b"hello"), Err(MotionError::Unknown));
    // Cut anywhere, no file brings the app down.
    for name in [
        "orbita.gif",
        "pausas.apng",
        "restaurar.png",
        "orbita.webp",
        "sistema.lottie",
        "orbita.json",
        "orbita.svg",
    ] {
        let whole = file(name);
        for part in 1..24 {
            let cut: Arc<[u8]> = whole[..whole.len() * part / 24].into();
            if let Ok(mut player) = Player::open(&cut, None) {
                let _ = player.draw(player.info().cycle_us / 2, Some(64));
            }
        }
    }
}

/// A GIF of two frames of 2 × 2, `repeat` times more.
fn gif(repeat: Option<gif::Repeat>, delays: [u16; 2]) -> Arc<[u8]> {
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, 2, 2, &[255, 0, 0, 0, 0, 255]).expect("gif");
        if let Some(repeat) = repeat {
            encoder.set_repeat(repeat).expect("repeat");
        }
        for (i, delay) in delays.into_iter().enumerate() {
            let frame = gif::Frame {
                width: 2,
                height: 2,
                delay,
                buffer: vec![i as u8; 4].into(),
                ..gif::Frame::default()
            };
            encoder.write_frame(&frame).expect("frame");
        }
    }
    out.into()
}

// CA-06, §4: how many times a GIF is played, and frames with no delay.
#[test]
fn s173_ca06_the_repeats_of_a_gif() {
    let plays = |repeat| {
        let player = Player::open(&gif(repeat, [5, 5]), None).expect("open");
        player.info().plays.map(NonZeroU32::get)
    };
    assert_eq!(plays(None), Some(1));
    assert_eq!(plays(Some(gif::Repeat::Finite(3))), Some(4));
    assert_eq!(plays(Some(gif::Repeat::Infinite)), None);
    let quick = Player::open(&gif(None, [0, 7]), None).expect("open");
    assert_eq!(quick.starts(), Some(&[0, 10_000][..]));
    assert_eq!(quick.info().cycle_us, 80_000);
}

/// An APNG of two frames, the second one half clear over the first.
fn apng(blend: png::BlendOp) -> Arc<[u8]> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_animated(2, 0).expect("animated");
        encoder.set_frame_delay(1, 0).expect("delay");
        let mut writer = encoder.write_header().expect("header");
        writer.write_image_data(&[255, 0, 0, 255]).expect("first");
        writer.set_blend_op(blend).expect("blend");
        writer.write_image_data(&[0, 0, 255, 128]).expect("second");
        writer.finish().expect("end");
    }
    out.into()
}

// CA-06: OVER mixes, SOURCE puts in its place; no denominator is hundredths.
#[test]
fn s173_ca06_the_frames_of_an_apng_mix() {
    let mut over = Player::open(&apng(png::BlendOp::Over), None).expect("open");
    assert_eq!(over.info().cycle_us, 20_000);
    assert_eq!(
        over.draw(10_000, None).expect("drawn").rgba,
        [127, 0, 128, 255]
    );
    let mut source = Player::open(&apng(png::BlendOp::Source), None).expect("open");
    assert_eq!(
        source.draw(10_000, None).expect("drawn").rgba,
        [0, 0, 128, 128]
    );
}

fn package(files: &[(&str, &[u8])]) -> Arc<[u8]> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in files {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(*name, options).expect("file");
        zip.write_all(bytes).expect("bytes");
    }
    zip.finish().expect("zip").into_inner().into()
}

// CA-06: the first version of the packages.
#[test]
fn s173_ca06_a_package_of_the_first_version() {
    let manifest =
        br#"{"version":"1.0","activeAnimationId":"b","animations":[{"id":"a"},{"id":"b"}]}"#;
    let orbit = file("orbita.json");
    let old = package(&[
        ("manifest.json", manifest),
        ("animations/a.json", b"{}"),
        ("animations/b.json", &orbit),
    ]);
    let player = Player::open(&old, None).expect("open");
    assert_eq!(player.info().animation.as_deref(), Some("b"));
    // Any other ZIP is not taken for one, and none gets out of itself.
    assert_eq!(
        Player::open(&package(&[("a.txt", b"hi")]), None).err(),
        Some(MotionError::Unknown)
    );
    assert!(matches!(
        Player::open(
            &package(&[("manifest.json", manifest), ("../b.json", b"")]),
            None
        ),
        Err(MotionError::Corrupt(_))
    ));
}

// §4: what a Lottie asks for and is not drawn is named before drawing.
#[test]
fn s173_rf06_a_lottie_out_of_the_profile() {
    let lottie = |layer: &str| -> Arc<[u8]> {
        format!(r#"{{"v":"5","w":10,"h":10,"fr":24,"ip":0,"op":24,"layers":[{layer}]}}"#)
            .into_bytes()
            .into()
    };
    let refused = |layer: &str| match Player::open(&lottie(layer), None) {
        Err(MotionError::Unsupported(why)) => why,
        other => panic!("{layer}: {other:?}"),
    };
    assert_eq!(refused(r#"{"ty":5,"ks":{}}"#), Blocker::Text);
    assert_eq!(
        refused(r#"{"ty":4,"ddd":1,"ks":{},"shapes":[]}"#),
        Blocker::ThreeD
    );
    assert_eq!(
        refused(r#"{"ty":3,"ks":{},"ef":[{"ty":29,"en":1}]}"#),
        Blocker::Effects
    );
    assert_eq!(
        refused(r#"{"ty":3,"ks":{"r":{"k":0,"x":"time*9"}}}"#),
        Blocker::Expressions
    );
    let own = r#"{"ty":3,"ind":1,"parent":1,"ks":{}}"#;
    assert!(matches!(
        Player::open(&lottie(own), None),
        Err(MotionError::Corrupt(_))
    ));
}

fn dab(json: &str, at: u64) -> Picture {
    let text = format!(r#"{{"v":"5","w":20,"h":20,"fr":10,"ip":0,"op":10,{json}}}"#);
    let bytes: Arc<[u8]> = text.into_bytes().into();
    let mut player = Player::open(&bytes, None).unwrap_or_else(|e| panic!("{json}: {e}"));
    player.draw(at, None).expect("drawn")
}

fn pixel(picture: &Picture, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * picture.width + x) * 4) as usize;
    [0, 1, 2, 3].map(|c| picture.rgba[i + c])
}

const RED: [u8; 4] = [255, 0, 0, 255];
const CLEAR: [u8; 4] = [0; 4];

// P1: solids, masks, mattes, parents, nested compositions and time.
#[test]
fn s173_p1_layers_are_put_together() {
    let half = r#"{"k":{"c":true,"v":[[0,0],[10,0],[10,20],[0,20]],"i":[[0,0],[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0],[0,0]]}}"#;
    let solid = r##""ty":1,"sw":20,"sh":20,"sc":"#ff0000","ip":0,"op":10"##;
    let masked = dab(
        &format!(
            r#""layers":[{{{solid},"ks":{{}},"masksProperties":[{{"mode":"a","pt":{half}}}]}}]"#
        ),
        0,
    );
    assert_eq!(
        (pixel(&masked, 5, 10), pixel(&masked, 15, 10)),
        (RED, CLEAR)
    );
    let taken = dab(
        &format!(
            r#""layers":[{{{solid},"ks":{{}},"masksProperties":[{{"mode":"s","pt":{half}}}]}}]"#
        ),
        0,
    );
    assert_eq!((pixel(&taken, 5, 10), pixel(&taken, 15, 10)), (CLEAR, RED));
    // The one over it cuts it, and is not seen.
    for (kind, seen) in [(1, (RED, CLEAR)), (2, (CLEAR, RED))] {
        let small = solid.replace("\"sw\":20", "\"sw\":10");
        let cut = dab(
            &format!(
                r#""layers":[{{{small},"td":1,"ks":{{}}}},{{{solid},"tt":{kind},"ks":{{}}}}]"#
            ),
            0,
        );
        assert_eq!((pixel(&cut, 5, 10), pixel(&cut, 15, 10)), seen, "{kind}");
    }
    // Hanging from an empty one that is ten further, and gone at its end.
    let hung = format!(
        r#""layers":[{{"ty":3,"ind":7,"ks":{{"p":{{"k":[10,0]}}}}}},{{{},"parent":7,"ks":{{}}}}]"#,
        solid.replace("\"op\":10", "\"op\":5")
    );
    assert_eq!(pixel(&dab(&hung, 0), 5, 5), CLEAR);
    assert_eq!(pixel(&dab(&hung, 499_000), 15, 5), RED);
    assert_eq!(pixel(&dab(&hung, 500_000), 15, 5), CLEAR);
    // A composition inside, started later and cut by its box.
    let inner = format!(
        r#""assets":[{{"id":"c","layers":[{{{solid},"ks":{{}}}}]}}],"layers":[{{"ty":0,"refId":"c","w":10,"h":20,"st":3,"ip":0,"op":10,"ks":{{}}}}]"#
    );
    assert_eq!(pixel(&dab(&inner, 0), 5, 5), CLEAR);
    let started = dab(&inner, 300_000);
    assert_eq!(
        (pixel(&started, 5, 5), pixel(&started, 15, 5)),
        (RED, CLEAR)
    );
    // Half clear as a whole.
    let faded = dab(
        &format!(r#""layers":[{{{solid},"ks":{{"o":{{"k":50}}}}}}]"#),
        0,
    );
    assert!(pixel(&faded, 5, 5)[3].abs_diff(128) <= 1);
}

// P1: a fill paints the paths before it, in groups, repeated and trimmed.
#[test]
fn s173_p1_shapes_are_painted() {
    let layer = |shapes: &str| {
        dab(
            &format!(r#""layers":[{{"ty":4,"ip":0,"op":10,"ks":{{}},"shapes":[{shapes}]}}]"#),
            0,
        )
    };
    let rect = r#"{"ty":"rc","p":{"k":[3,10]},"s":{"k":[4,20]},"r":{"k":0}}"#;
    let red = r#"{"ty":"fl","c":{"k":[1,0,0,1]},"o":{"k":100}}"#;
    let blue = red.replace("[1,0,0,1]", "[0,0,1,1]");
    // The first one written is on top.
    assert_eq!(pixel(&layer(&format!("{rect},{red},{blue}")), 3, 10), RED);
    // A fill paints nothing that comes after it.
    assert_eq!(pixel(&layer(&format!("{red},{rect}")), 3, 10), CLEAR);
    let group = format!(r#"{{"ty":"gr","it":[{rect},{{"ty":"tr","p":{{"k":[10,0]}}}}]}},{red}"#);
    let moved = layer(&group);
    assert_eq!((pixel(&moved, 3, 10), pixel(&moved, 13, 10)), (CLEAR, RED));
    let again = layer(&format!(
        r#"{rect},{red},{{"ty":"rp","c":{{"k":2}},"o":{{"k":0}},"m":1,"tr":{{"p":{{"k":[10,0]}}}}}}"#
    ));
    assert_eq!(
        (
            pixel(&again, 3, 10),
            pixel(&again, 8, 10),
            pixel(&again, 13, 10)
        ),
        (RED, CLEAR, RED)
    );
    let line = r#"{"ty":"sh","ks":{"k":{"c":false,"v":[[0,10],[20,10]],"i":[[0,0],[0,0]],"o":[[0,0],[0,0]]}}},{"ty":"st","c":{"k":[1,0,0]},"o":{"k":100},"w":{"k":4},"lc":1,"lj":1}"#;
    let trimmed = layer(&format!(
        r#"{line},{{"ty":"tm","s":{{"k":50}},"e":{{"k":100}},"o":{{"k":0}},"m":1}}"#
    ));
    assert_eq!(
        (pixel(&trimmed, 5, 10), pixel(&trimmed, 15, 10)),
        (CLEAR, RED)
    );
    let shade = layer(
        r#"{"ty":"rc","p":{"k":[10,10]},"s":{"k":[20,20]},"r":{"k":0}},{"ty":"gf","t":1,"o":{"k":100},"s":{"k":[0,0]},"e":{"k":[20,0]},"g":{"p":2,"k":{"k":[0,1,0,0,1,0,0,1]}}}"#,
    );
    let (left, right) = (pixel(&shade, 1, 10), pixel(&shade, 18, 10));
    assert!(
        left[0] > 230 && left[2] < 25 && right[2] > 230 && right[0] < 25,
        "{left:?} {right:?}"
    );
}

// RF-01: the bytes of a GIF alone give its first picture; others are refused.
#[test]
fn s173_rf01_the_first_picture_of_a_gif() {
    let bytes = file("orbita.gif");
    let first = gafira_io_motion::still_gif(&bytes).expect("a still");
    let want = open("orbita.gif").draw(0, None).expect("the first frame");
    assert_eq!(first.rgba, want.rgba);
    assert!(gafira_io_motion::still_gif(&file("incompleto.webp")).is_err());
}

// CA-07: how long the pictures of ten of 320 × 320 take, one lap at 30 a
// second. Run it by hand: `cargo test --release -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, in a release build"]
fn s173_ca07_ten_at_once() {
    for name in [
        "orbita.gif",
        "orbita.png",
        "orbita.webp",
        "orbita.json",
        "orbita.svg",
    ] {
        let start = std::time::Instant::now();
        let mut ten: Vec<Player> = (0..10).map(|_| open(name)).collect();
        for player in &mut ten {
            player.draw(0, Some(320)).expect("the first");
        }
        let first = start.elapsed() / 10;
        let mut took: Vec<_> = (0..60_u64)
            .map(|frame| {
                let start = std::time::Instant::now();
                for player in &mut ten {
                    player.draw(frame * 33_333, Some(320)).expect("a picture");
                }
                start.elapsed()
            })
            .collect();
        took.sort();
        println!(
            "{name}: first {first:?}, ten p50 {:?}, p95 {:?}",
            took[30], took[56]
        );
    }
}

// RF-02: a file is told by its content, not by its extension.
#[test]
fn s173_rf02_the_format_of_a_file() {
    for (name, format) in [
        ("orbita.gif", Some("GIF")),
        ("orbita.png", Some("APNG")),
        ("pausas.apng", Some("APNG")),
        ("orbita.webp", Some("WebP")),
        ("orbita.json", Some("Lottie")),
        ("sistema.lottie", Some(".lottie")),
        ("orbita.svg", Some("SVG")),
        ("estatica.png", None),
        ("estatica.webp", None),
        ("incompleto.webp", None),
    ] {
        let got = gafira_io_motion::format_of(&file(name));
        assert_eq!(got.map(gafira_io_motion::Format::name), format, "{name}");
    }
}
