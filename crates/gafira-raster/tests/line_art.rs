//! S138: technical line, architecture and stippling effects for photos.

use gafira_doc::{ImageArt, ImageArtMedium, ImageCrop};
use gafira_raster::look::{ArtFrame, draw_art};
use gafira_raster::{ImageBuf, PixelBuf, PixelData};

const TECHNICAL: [ImageArtMedium; 5] = [
    ImageArtMedium::ArchitecturalInk,
    ImageArtMedium::TechnicalIllustration,
    ImageArtMedium::Blueprint,
    ImageArtMedium::TopographicLines,
    ImageArtMedium::MicroStipple,
];

fn buf(w: u32, h: u32, px: impl Fn(u32, u32) -> [u8; 4]) -> ImageBuf {
    let bytes = (0..w * h).flat_map(|i| px(i % w, i / w)).collect();
    ImageBuf::new(w, h, PixelBuf::Rgba8(bytes)).expect("an image")
}

fn grey(w: u32, h: u32, f: impl Fn(u32, u32) -> u8) -> ImageBuf {
    buf(w, h, |x, y| {
        let v = f(x, y);
        [v, v, v, 255]
    })
}

fn bytes(image: &ImageBuf) -> Vec<u8> {
    match image.view().data() {
        PixelData::Rgba8(v) => v.to_vec(),
        _ => panic!("8 bits"),
    }
}

fn at(image: &ImageBuf, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * image.width() + x) * 4) as usize;
    bytes(image)[i..i + 4].try_into().unwrap()
}

/// The mean of the three channels of a pixel.
fn light(image: &ImageBuf, x: u32, y: u32) -> f64 {
    let p = at(image, x, y);
    (f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2])) / 3.0
}

/// The mean lightness of a box.
fn mean(image: &ImageBuf, xs: std::ops::Range<u32>, ys: std::ops::Range<u32>) -> f64 {
    let mut sum = 0.0;
    let mut n = 0.0;
    for y in ys {
        for x in xs.clone() {
            sum += light(image, x, y);
            n += 1.0;
        }
    }
    sum / n
}

fn with(medium: ImageArtMedium, change: impl Fn(&mut ImageArt)) -> ImageArt {
    let mut art = ImageArt::new(medium);
    change(&mut art);
    art
}

fn draw(art: &ImageArt, image: &ImageBuf) -> ImageBuf {
    let frame = ArtFrame::whole(image.width(), image.height());
    draw_art(art, image, frame).expect("drawn")
}

/// The top left `w` × `h` of a photo 1600 × 1200: a pixel per reference
/// pixel, as in a full-size export.
fn corner(x: u32, y: u32, w: u32, h: u32) -> ArtFrame {
    let part = ImageCrop {
        x: f64::from(x) / 1600.0,
        y: f64::from(y) / 1200.0,
        w: f64::from(w) / 1600.0,
        h: f64::from(h) / 1200.0,
        ..ImageCrop::default()
    };
    ArtFrame::of_part(w, h, &part)
}

/// `image` drawn at full size.
fn full(art: &ImageArt, image: &ImageBuf) -> ImageBuf {
    let frame = corner(0, 0, image.width(), image.height());
    draw_art(art, image, frame).expect("drawn")
}

/// A building of sorts: a light sky, a dark facade with lighter windows and
/// a shadowed side.
fn facade(w: u32, h: u32) -> ImageBuf {
    grey(w, h, |x, y| {
        let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
        if v < 0.3 || !(0.15..0.85).contains(&u) {
            235
        } else if u > 0.6 {
            40
        } else {
            let (wu, wv) = ((u * 10.0).fract(), (v * 8.0).fract());
            if (0.3..0.7).contains(&wu) && (0.3..0.7).contains(&wv) {
                200
            } else {
                110
            }
        }
    })
}

/// The mean difference per channel.
fn far(a: &ImageBuf, b: &ImageBuf) -> f64 {
    let (a, b) = (bytes(a), bytes(b));
    let sum: u64 = a
        .iter()
        .zip(&b)
        .map(|(x, y)| u64::from(x.abs_diff(*y)))
        .sum();
    sum as f64 / a.len() as f64
}

// S138-02: intensity 0 is the photo, the opacity is kept, a seed gives the
// same drawing, tiny pictures do not fail and a flat light field stays
// blank.
#[test]
fn s138_02_contract() {
    let image = buf(120, 90, |x, y| {
        if x < 12 && y < 12 {
            [0, 0, 0, 0]
        } else {
            let v = if (30..80).contains(&x) && (20..70).contains(&y) {
                50
            } else {
                220
            };
            [v, v, v, if x > 100 { 128 } else { 255 }]
        }
    });
    let flat = grey(80, 60, |_, _| 240);
    for medium in TECHNICAL {
        let none = with(medium, |a| a.intensity = 0.0);
        assert_eq!(bytes(&draw(&none, &image)), bytes(&image), "{medium:?}");
        let art = ImageArt::new(medium);
        let once = draw(&art, &image);
        assert_eq!(bytes(&once), bytes(&draw(&art, &image)), "{medium:?}");
        for (a, b) in bytes(&once)
            .chunks_exact(4)
            .zip(bytes(&image).chunks_exact(4))
        {
            assert_eq!(a[3], b[3], "{medium:?}");
            if a[3] == 0 {
                assert_eq!(&a[..3], &[0, 0, 0], "{medium:?}");
            }
        }
        for (w, h) in [(1, 1), (3, 2), (2, 7)] {
            draw(&art, &grey(w, h, |x, _| (x * 90) as u8));
        }
        let quiet = with(medium, |a| a.primary = 0.0);
        let art = if medium == ImageArtMedium::Blueprint {
            quiet
        } else {
            art
        };
        let blank = bytes(&draw(&art, &flat));
        for c in 0..3 {
            let (lo, hi) = blank
                .chunks_exact(4)
                .fold((255, 0), |(lo, hi), p| (lo.min(p[c]), hi.max(p[c])));
            assert!(hi - lo <= 2, "{medium:?} {c}: {lo}..{hi}");
        }
    }
}

// S138-03: a box is drawn as its outline, dark on the edge and paper
// outside; a light one is left open, a dark one is hatched with pen lines
// that leave paper between them.
#[test]
fn s138_03_outline() {
    let boxed = |tone: u8| {
        let image = grey(200, 150, |x, y| {
            if (50..150).contains(&x) && (40..110).contains(&y) {
                tone
            } else {
                225
            }
        });
        full(
            &ImageArt::new(ImageArtMedium::TechnicalIllustration),
            &image,
        )
    };
    let open = boxed(150);
    for x in [60, 100, 140] {
        let edge = (37..43)
            .map(|y| light(&open, x, y))
            .fold(f64::MAX, f64::min);
        assert!(edge < 110.0, "top edge at {x}: {edge}");
    }
    for y in [55, 75, 95] {
        let edge = (47..53)
            .map(|x| light(&open, x, y))
            .fold(f64::MAX, f64::min);
        assert!(edge < 110.0, "left edge at {y}: {edge}");
    }
    assert!(mean(&open, 70..130, 55..95) > 235.0, "a light box is open");
    assert!(mean(&open, 5..40, 5..30) > 235.0, "outside");
    let hatched = boxed(60);
    let inside = mean(&hatched, 70..130, 55..95);
    assert!(
        (60.0..215.0).contains(&inside),
        "a dark box is hatched: {inside}"
    );
    let row: Vec<f64> = (70..130).map(|x| light(&hatched, x, 75)).collect();
    let (lo, hi) = row
        .iter()
        .fold((f64::MAX, 0.0_f64), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    assert!(hi - lo > 120.0, "lines with paper between: {lo}..{hi}");
    assert!(mean(&hatched, 5..40, 5..30) > 235.0, "outside");
}

// S138-04: architectural ink hatches the shadows only: the sky is paper,
// the shadowed side has lines across it.
#[test]
fn s138_04_ink() {
    let image = facade(320, 240);
    let art = ImageArt::new(ImageArtMedium::ArchitecturalInk);
    let out = full(&art, &image);
    assert!(mean(&out, 20..300, 4..60) > 238.0, "the sky is paper");
    let row: Vec<f64> = (205..255).map(|x| light(&out, x, 150)).collect();
    let (lo, hi) = row
        .iter()
        .fold((f64::MAX, 0.0_f64), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    assert!(hi - lo > 40.0, "hatching shows in the shadow: {lo}..{hi}");
    let none = full(
        &with(ImageArtMedium::ArchitecturalInk, |a| a.grain = 0.0),
        &image,
    );
    assert!(
        mean(&none, 205..255, 120..200) > mean(&out, 205..255, 120..200) + 3.0,
        "Hatching 0 leaves the shadow open"
    );
}

// S138-05: a blueprint is light on blue, or dark on white, with a grid that
// keeps its place when the photo is cropped and goes at Grid 0.
#[test]
fn s138_05_blueprint() {
    let image = grey(320, 240, |_, _| 230);
    let blue = full(&ImageArt::new(ImageArtMedium::Blueprint), &image);
    let p = at(&blue, 5, 7);
    assert!(p[2] > p[0] + 30, "blue: {p:?}");
    let white = full(&with(ImageArtMedium::Blueprint, |a| a.palette = 1), &image);
    assert!(light(&white, 5, 7) > 200.0);
    // Every palette has a sheet of its own: dark ones and light ones.
    let sheets: Vec<[u8; 4]> = (0..=ImageArt::LAST_PALETTE)
        .map(|palette| {
            let sheet = full(
                &with(ImageArtMedium::Blueprint, |a| a.palette = palette),
                &image,
            );
            at(&sheet, 5, 7)
        })
        .collect();
    for (i, a) in sheets.iter().enumerate() {
        for b in &sheets[i + 1..] {
            let apart: i32 = (0..3)
                .map(|c| (i32::from(a[c]) - i32::from(b[c])).abs())
                .sum();
            assert!(apart > 12, "{a:?} and {b:?}");
        }
    }
    let luma = |p: [u8; 4]| (f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2])) / 3.0;
    for dark in [0, 2, 3, 4] {
        assert!(luma(sheets[dark]) < 90.0, "{dark}: {:?}", sheets[dark]);
    }
    for clear in [1, 5, 6] {
        assert!(luma(sheets[clear]) > 190.0, "{clear}: {:?}", sheets[clear]);
    }
    let rows: Vec<f64> = (0..240).map(|y| mean(&blue, 0..320, y..y + 1)).collect();
    let (lo, hi) = rows
        .iter()
        .fold((f64::MAX, 0.0_f64), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    assert!(hi - lo > 4.0, "a grid: {lo}..{hi}");
    let bare = full(
        &with(ImageArtMedium::Blueprint, |a| a.primary = 0.0),
        &image,
    );
    let rows: Vec<f64> = (0..240).map(|y| mean(&bare, 0..320, y..y + 1)).collect();
    let (lo, hi) = rows
        .iter()
        .fold((f64::MAX, 0.0_f64), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    assert!(hi - lo < 1.0, "no grid: {lo}..{hi}");
    let small = grey(160, 120, |_, _| 230);
    let cut = draw_art(
        &ImageArt::new(ImageArtMedium::Blueprint),
        &small,
        corner(80, 60, 160, 120),
    )
    .expect("drawn");
    let same = buf(160, 120, |x, y| at(&blue, x + 80, y + 60));
    assert!(
        far(&cut, &same) < 1.0,
        "the grid stays: {}",
        far(&cut, &same)
    );
}

/// Dark runs along row `y`.
fn runs(image: &ImageBuf, y: u32, below: f64) -> usize {
    let mut count = 0;
    let mut inside = false;
    for x in 0..image.width() {
        let dark = light(image, x, y) < below;
        if dark && !inside {
            count += 1;
        }
        inside = dark;
    }
    count
}

// S138-06: a ramp from black to white gives one line per level, more with
// more levels; a cone gives rings, as many on each side.
#[test]
fn s138_06_topographic() {
    let ramp = grey(480, 60, |x, _| (x * 255 / 479) as u8);
    let at_levels = |share: f64| {
        let out = full(
            &with(ImageArtMedium::TopographicLines, |a| a.primary = share),
            &ramp,
        );
        runs(&out, 30, 225.0)
    };
    let (few, many) = (at_levels(0.0), at_levels(100.0));
    assert!(few >= 4 && many > few + 8, "{few} {many}");
    let middle = at_levels(50.0);
    assert!((few..=many).contains(&middle), "{middle}");
    let cone = grey(240, 240, |x, y| {
        let d = (f64::from(x) - 120.0).hypot(f64::from(y) - 120.0);
        (255.0 - d.min(120.0) * 2.0) as u8
    });
    let out = full(&ImageArt::new(ImageArtMedium::TopographicLines), &cone);
    let left = (0..120)
        .filter(|x| light(&out, *x, 120) < 225.0 && light(&out, x + 1, 120) >= 225.0)
        .count();
    let right = (120..239)
        .filter(|x| light(&out, *x, 120) >= 225.0 && light(&out, x + 1, 120) < 225.0)
        .count();
    assert!(left >= 4 && left.abs_diff(right) <= 1, "{left} {right}");
}

// S138-07: dots build the shadows: more ink where it is darker and with
// more density, none in the lights, and in the same place in a crop.
#[test]
fn s138_07_stipple() {
    let image = grey(240, 120, |x, _| match x {
        0..80 => 250,
        80..160 => 150,
        _ => 60,
    });
    let art = ImageArt::new(ImageArtMedium::MicroStipple);
    let out = full(&art, &image);
    let (lights, mid, dark) = (
        mean(&out, 10..70, 10..110),
        mean(&out, 90..150, 10..110),
        mean(&out, 170..230, 10..110),
    );
    assert!(
        lights > 240.0 && mid < lights - 8.0 && dark < mid - 15.0,
        "{lights} {mid} {dark}"
    );
    let thin = full(
        &with(ImageArtMedium::MicroStipple, |a| a.secondary = 0.0),
        &image,
    );
    let thick = full(
        &with(ImageArtMedium::MicroStipple, |a| a.secondary = 100.0),
        &image,
    );
    assert!(mean(&thick, 170..230, 10..110) < mean(&thin, 170..230, 10..110) - 10.0);
    let small = buf(120, 60, |x, y| at(&image, x + 60, y + 30));
    let cut = draw_art(&art, &small, corner(60, 30, 120, 60)).expect("drawn");
    let inner = |img: &ImageBuf, dx: u32, dy: u32| buf(100, 40, |x, y| at(img, x + dx, y + dy));
    let (a, b) = (inner(&cut, 10, 10), inner(&out, 70, 40));
    assert!(far(&a, &b) < 2.0, "the dots stay: {}", far(&a, &b));
}
