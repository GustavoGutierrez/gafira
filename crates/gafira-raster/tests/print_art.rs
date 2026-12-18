//! S139: engraving, scratchboard, woodcut, halftone and noir ink for photos.

use gafira_doc::{ImageArt, ImageArtMedium, ImageCrop};
use gafira_raster::look::{ArtFrame, draw_art};
use gafira_raster::{ImageBuf, PixelBuf, PixelData};

const PRINT: [ImageArtMedium; 5] = [
    ImageArtMedium::Engraving,
    ImageArtMedium::Scratchboard,
    ImageArtMedium::Woodcut,
    ImageArtMedium::EditorialHalftone,
    ImageArtMedium::NoirInk,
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

/// sRGB to linear light.
fn linear(v: f64) -> f64 {
    let v = v / 255.0;
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// The ink of a box between white paper (1) and black ink (0) in linear
/// light: `C = mix(P, T, a)` read back as `a`.
fn ink(image: &ImageBuf, xs: std::ops::Range<u32>, ys: std::ops::Range<u32>) -> f64 {
    let (paper, black) = (0.955, 0.012);
    let mut sum = 0.0;
    let mut n = 0.0;
    for y in ys {
        for x in xs.clone() {
            let c = linear(light(image, x, y));
            sum += ((paper - c) / (paper - black)).clamp(0.0, 1.0);
            n += 1.0;
        }
    }
    sum / n
}

fn sat(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

fn smooth(lo: f64, hi: f64, x: f64) -> f64 {
    let t = sat((x - lo) / (hi - lo));
    t * t * (3.0 - 2.0 * t)
}

/// The darkness `D = 1 − L` of a flat grey, with `L` its Oklab lightness.
fn darkness(v: u8) -> f64 {
    1.0 - linear(f64::from(v)).cbrt()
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

/// The part at `(x, y)`, `w` × `h`, of a photo 1600 × 1200: a pixel per
/// reference pixel, as in a full-size export.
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

/// The lowest and highest lightness along a row.
fn range(image: &ImageBuf, xs: std::ops::Range<u32>, y: u32) -> (f64, f64) {
    xs.map(|x| light(image, x, y))
        .fold((f64::MAX, 0.0_f64), |(lo, hi), v| (lo.min(v), hi.max(v)))
}

// S139-02: intensity 0 is the photo, the opacity is kept, a seed gives the
// same drawing and tiny pictures do not fail; a flat white field stays
// paper, and for the scratchboard a flat black one stays black.
#[test]
fn s139_02_contract() {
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
    for medium in PRINT {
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
        let tone = if medium == ImageArtMedium::Scratchboard {
            0
        } else {
            255
        };
        let flat = full(&art, &grey(160, 120, |_, _| tone));
        let blank = bytes(&flat);
        for c in 0..3 {
            let (lo, hi) = blank
                .chunks_exact(4)
                .fold((255, 0), |(lo, hi), p| (lo.min(p[c]), hi.max(p[c])));
            assert!(hi - lo <= 2, "{medium:?} {c}: {lo}..{hi}");
        }
        let flat_light = mean(&flat, 0..160, 0..120);
        if tone == 0 {
            // The ink is 0.012 in linear light, 31 in sRGB.
            assert!(flat_light < 33.0, "black stays black: {flat_light}");
        } else {
            assert!(
                flat_light > 240.0,
                "{medium:?} white stays paper: {flat_light}"
            );
        }
    }
}

/// Eight flat steps from light to dark, `w` pixels each.
fn steps(w: u32) -> (ImageBuf, [u8; 8]) {
    let tones = [250, 225, 195, 165, 135, 105, 70, 35];
    (grey(8 * w, 120, |x, _| tones[(x / w) as usize]), tones)
}

// S139-03: the engraving puts down as much ink as the tone asks for, more
// the darker it is, none in the lights; «Cruce» adds the crossing
// families, and the lines follow the direction of the picture.
#[test]
fn s139_03_engraving() {
    let (image, tones) = steps(100);
    let art = ImageArt::new(ImageArtMedium::Engraving);
    let out = full(&art, &image);
    let mut last = -1.0;
    for (i, tone) in tones.into_iter().enumerate() {
        let x = i as u32 * 100;
        let got = ink(&out, x + 15..x + 85, 15..105);
        let d = darkness(tone);
        let want = 0.76 * smooth(0.09, 0.92, d).powf(1.15);
        assert!(
            (got - want).abs() <= 0.08,
            "tone {tone}: ink {got:.3}, wanted {want:.3}"
        );
        assert!(got > last - 0.005, "tone {tone}: {got:.3} after {last:.3}");
        last = got;
        if want < 0.005 {
            assert!(got < 0.02, "the lights stay paper: {got}");
        }
    }
    let row = range(&out, 615..685, 60);
    assert!(row.1 - row.0 > 80.0, "lines with paper between: {row:?}");
    let plain = full(&with(ImageArtMedium::Engraving, |a| a.grain = 0.0), &image);
    assert!(
        ink(&plain, 715..785, 15..105) < ink(&out, 715..785, 15..105) - 0.05,
        "Cruce 0 takes the crossing away"
    );
    // Narrow upright bands, clear enough to show a direction: the lines
    // run up and down them.
    let bands = grey(240, 240, |x, _| if (x / 4) % 2 == 0 { 90 } else { 150 });
    let drawn = full(&art, &bands);
    let mut across = 0.0;
    let mut down = 0.0;
    for k in 40..200 {
        across += (light(&drawn, k + 1, 120) - light(&drawn, k, 120)).abs();
        down += (light(&drawn, 120, k + 1) - light(&drawn, 120, k)).abs();
    }
    assert!(across > 2.0 * down, "upright lines: {across} {down}");
}

// S139-04: the scratchboard is black where the photo is dark, white where
// it is light, and scratched with white lines between; «Luz» lightens it.
#[test]
fn s139_04_scratchboard() {
    let image = grey(480, 160, |x, _| match x {
        0..160 => 12,
        160..320 => 150,
        _ => 245,
    });
    let art = ImageArt::new(ImageArtMedium::Scratchboard);
    let out = full(&art, &image);
    let (dark, mid, lit) = (
        mean(&out, 20..140, 20..140),
        mean(&out, 180..300, 20..140),
        mean(&out, 340..460, 20..140),
    );
    assert!(dark < 33.0, "dark stays black: {dark}");
    assert!(lit > 200.0, "light is scraped white: {lit}");
    assert!(
        (35.0..200.0).contains(&mid),
        "the middle is scratched: {mid}"
    );
    let row = range(&out, 180..300, 80);
    assert!(row.1 - row.0 > 80.0, "white scratches on black: {row:?}");
    let more = full(
        &with(ImageArtMedium::Scratchboard, |a| a.primary = 100.0),
        &image,
    );
    let less = full(
        &with(ImageArtMedium::Scratchboard, |a| a.primary = 0.0),
        &image,
    );
    assert!(
        mean(&more, 140..340, 20..140) > mean(&less, 140..340, 20..140) + 5.0,
        "Luz lightens it"
    );
}

// S139-05: the woodcut is mostly black or paper, the deep black stays
// solid, and «Talla» opens the middle shadows with cuts.
#[test]
fn s139_05_woodcut() {
    let image = grey(480, 200, |x, y| {
        let u = f64::from(x) / 479.0;
        let v = f64::from(y) / 199.0;
        (255.0 * (0.15 + 0.7 * u) * (1.0 - 0.3 * v)) as u8
    });
    let art = ImageArt::new(ImageArtMedium::Woodcut);
    let out = full(&art, &image);
    let all = bytes(&out);
    let binary = all
        .chunks_exact(4)
        .filter(|p| {
            let l = (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3;
            !(40..=215).contains(&l)
        })
        .count() as f64
        / (all.len() / 4) as f64;
    assert!(binary > 0.8, "mostly black or paper: {binary}");
    let blocks = grey(360, 160, |x, _| match x {
        0..180 => 0,
        _ => 80,
    });
    let open = full(
        &with(ImageArtMedium::Woodcut, |a| a.secondary = 100.0),
        &blocks,
    );
    let shut = full(
        &with(ImageArtMedium::Woodcut, |a| a.secondary = 0.0),
        &blocks,
    );
    // Talla opens the middle shadows and only a little of the deep black.
    let deep = ink(&shut, 20..160, 20..140) - ink(&open, 20..160, 20..140);
    let middle = ink(&shut, 200..340, 20..140) - ink(&open, 200..340, 20..140);
    assert!(middle > 0.15, "Talla opens the middle: {middle}");
    assert!(
        deep < 0.3 * middle,
        "the deep black keeps its mass: {deep} {middle}"
    );
    assert!(
        ink(&open, 20..160, 20..140) > 0.85,
        "the deep black stays black"
    );
}

// S139-06: the halftone keeps the tone of each flat grey within 0.03, its
// grid is regular and stays in place when the photo is cropped.
#[test]
fn s139_06_halftone() {
    let art = ImageArt::new(ImageArtMedium::EditorialHalftone);
    for tone in [255, 230, 180, 128, 80, 40, 0] {
        let out = full(&art, &grey(240, 240, |_, _| tone));
        let got = ink(&out, 20..220, 20..220);
        let want = smooth(0.03, 0.97, darkness(tone));
        assert!(
            (got - want).abs() <= 0.03,
            "tone {tone}: ink {got:.3}, wanted {want:.3}"
        );
    }
    // At 0° the dots sit on rows and columns: as many dark runs on a row as
    // cells across it.
    let square = with(ImageArtMedium::EditorialHalftone, |a| a.secondary = 0.0);
    let out = full(&square, &grey(400, 100, |_, _| 128));
    let y = (0..100)
        .max_by(|a, b| ink(&out, 0..400, *a..a + 1).total_cmp(&ink(&out, 0..400, *b..b + 1)))
        .expect("a row");
    let mut runs = 0;
    let mut inside = false;
    for x in 0..400 {
        let dark = light(&out, x, y) < 128.0;
        if dark && !inside {
            runs += 1;
        }
        inside = dark;
    }
    let cells = 400.0 / 11.5;
    assert!(
        (f64::from(runs) - cells).abs() <= 2.0,
        "{runs} runs for {cells} cells"
    );
    let image = grey(320, 240, |x, y| (40 + (x + y) / 3) as u8);
    let whole = full(&art, &image);
    let small = buf(160, 120, |x, y| at(&image, x + 80, y + 60));
    let cut = draw_art(&art, &small, corner(80, 60, 160, 120)).expect("drawn");
    let inner = |img: &ImageBuf, dx: u32, dy: u32| buf(120, 80, |x, y| at(img, x + dx, y + dy));
    let (a, b) = (inner(&cut, 20, 20), inner(&whole, 100, 80));
    assert!(far(&a, &b) < 2.0, "the grid stays: {}", far(&a, &b));
}

// S139-07: noir ink fills a soft shadow joined to a deep one and leaves an
// isolated soft shadow out; a small light inside the black is kept.
#[test]
fn s139_07_noir() {
    let inside = |x: u32, y: u32, x0: u32, y0: u32, side: u32| {
        (x0..x0 + side).contains(&x) && (y0..y0 + side).contains(&y)
    };
    let image = grey(420, 200, |x, y| {
        let spot = (f64::from(x) - 70.0).hypot(f64::from(y) - 100.0) < 9.0;
        if spot {
            250
        } else if inside(x, y, 20, 40, 100) {
            30
        } else if inside(x, y, 120, 40, 120) || inside(x, y, 290, 40, 110) {
            // A soft shadow joined to the deep one, and one alone.
            60
        } else {
            240
        }
    });
    let out = full(&ImageArt::new(ImageArtMedium::NoirInk), &image);
    let joined = mean(&out, 150..210, 70..110);
    let alone = mean(&out, 315..375, 70..110);
    assert!(
        joined < 60.0,
        "a soft shadow joined to a deep one: {joined}"
    );
    assert!(alone > 180.0, "an isolated soft shadow stays out: {alone}");
    assert!(
        mean(&out, 30..60, 50..80) < 40.0,
        "the deep shadow is black"
    );
    assert!(light(&out, 70, 100) > 200.0, "the light is kept");
    assert!(mean(&out, 0..420, 0..20) > 230.0, "the paper stays");
}
