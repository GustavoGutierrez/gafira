//! S137: photos drawn as graphite, coloured pencil, watercolour and charcoal.

use gafira_doc::{CropShape, ImageArt, ImageArtMedium, ImageCrop, ImageLook};
use gafira_raster::look::{ArtFrame, apply_look, apply_look_in, draw_art, reduced};
use gafira_raster::{ImageBuf, PixelBuf, PixelData, premultiply_u8};

/// The media of spec 137; those of spec 138 have tests of their own.
const MEDIA: [ImageArtMedium; 5] = [
    ImageArtMedium::GraphiteSketch,
    ImageArtMedium::GraphiteShaded,
    ImageArtMedium::ColoredPencil,
    ImageArtMedium::Watercolor,
    ImageArtMedium::Charcoal,
];

fn buf(w: u32, h: u32, px: impl Fn(u32, u32) -> [u8; 4]) -> ImageBuf {
    let bytes = (0..w * h).flat_map(|i| px(i % w, i / w)).collect();
    ImageBuf::new(w, h, PixelBuf::Rgba8(bytes)).expect("an image")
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

/// A portrait of sorts: a soft sky, a dark disc with a red one inside it, a
/// step and a ramp.
fn scene(w: u32, h: u32) -> ImageBuf {
    buf(w, h, |x, y| {
        let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
        let d = ((u - 0.4).powi(2) + (v - 0.5).powi(2)).sqrt();
        let px = if d < 0.12 {
            [220, 40, 40]
        } else if d < 0.25 {
            [50, 60, 70]
        } else if u > 0.75 {
            [(255.0 * v) as u8, 180, 90]
        } else {
            [200, 215, 235]
        };
        [px[0], px[1], px[2], 255]
    })
}

fn draw(medium: ImageArtMedium, image: &ImageBuf) -> ImageBuf {
    let frame = ArtFrame::whole(image.width(), image.height());
    draw_art(&ImageArt::new(medium), image, frame).expect("drawn")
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

// S137-02: at intensity 0 the photo is as it was, byte for byte.
#[test]
fn s137_02_none_at_zero() {
    let image = scene(64, 48);
    for medium in MEDIA {
        let art = ImageArt {
            intensity: 0.0,
            ..ImageArt::new(medium)
        };
        let frame = ArtFrame::whole(64, 48);
        assert_eq!(draw_art(&art, &image, frame).expect("drawn"), image);
    }
}

// S137-02: the opacity is kept, nothing is coloured where nothing shows, and
// the same seed draws the same; another seed draws otherwise.
#[test]
fn s137_02_alpha_and_seed() {
    let image = buf(240, 160, |x, y| {
        let a = if x < 40 {
            0
        } else if x < 80 {
            128
        } else {
            255
        };
        let c = ((x * 4 + y * 3) % 256) as u8;
        [
            premultiply_u8(c, a),
            premultiply_u8(255 - c, a),
            premultiply_u8(90, a),
            a,
        ]
    });
    for medium in MEDIA {
        let made = draw(medium, &image);
        assert_eq!((made.width(), made.height()), (240, 160));
        for (px, was) in bytes(&made)
            .chunks_exact(4)
            .zip(bytes(&image).chunks_exact(4))
        {
            assert_eq!(px[3], was[3], "{medium:?}");
            assert!(
                px[..3].iter().all(|c| *c <= px[3]),
                "{medium:?} premultiplied"
            );
            if was[3] == 0 {
                assert_eq!(px, [0, 0, 0, 0], "{medium:?}");
            }
        }
        assert_eq!(draw(medium, &image), made, "{medium:?}");
        let other = ImageArt {
            seed: 9,
            ..ImageArt::new(medium)
        };
        let reseeded = draw_art(&other, &image, ArtFrame::whole(240, 160)).expect("drawn");
        assert_ne!(reseeded, made, "{medium:?}");
    }
}

// S137-02: tiny and flat pictures draw without failing; a flat light one
// is mostly paper, with no lines.
#[test]
fn s137_02_small_and_flat() {
    for medium in MEDIA {
        let one = buf(1, 1, |_, _| [120, 130, 140, 255]);
        assert_eq!(draw(medium, &one).width(), 1);
        let row = buf(7, 1, |x, _| [(x * 30) as u8, 0, 0, 255]);
        assert_eq!(draw(medium, &row).width(), 7);
        let flat = draw(medium, &buf(48, 48, |_, _| [245, 245, 245, 255]));
        let darkest = bytes(&flat).chunks_exact(4).map(|px| px[1]).min().unwrap();
        assert!(darkest > 150, "{medium:?} {darkest}");
    }
}

// S137-03: the five media look each their own way.
#[test]
fn s137_03_media_differ() {
    let image = scene(120, 90);
    let made: Vec<_> = MEDIA.iter().map(|m| draw(*m, &image)).collect();
    for (i, a) in made.iter().enumerate() {
        assert!(far(a, &image) > 4.0, "{:?} changes it", MEDIA[i]);
        for (j, b) in made.iter().enumerate().skip(i + 1) {
            let d = far(a, b);
            assert!(d > 3.0, "{:?} {:?} {d}", MEDIA[i], MEDIA[j]);
        }
    }
}

// S137-03: graphite and charcoal are grey; coloured pencil and watercolour
// keep the colour of the red disc.
#[test]
fn s137_03_colour() {
    let image = scene(120, 90);
    for medium in [
        ImageArtMedium::GraphiteSketch,
        ImageArtMedium::GraphiteShaded,
        ImageArtMedium::Charcoal,
    ] {
        for px in bytes(&draw(medium, &image)).chunks_exact(4) {
            let spread = px[0].max(px[1]).max(px[2]) - px[0].min(px[1]).min(px[2]);
            assert!(spread <= 12, "{medium:?} {px:?}");
        }
    }
    for medium in [ImageArtMedium::ColoredPencil, ImageArtMedium::Watercolor] {
        let made = draw(medium, &image);
        let mut sum = [0u32; 3];
        for y in 42..49 {
            for x in 45..52 {
                for (s, c) in sum.iter_mut().zip(at(&made, x, y)) {
                    *s += u32::from(c);
                }
            }
        }
        let [r, g, b] = sum.map(|s| s / 49);
        assert!(r > g + 25 && r > b + 25, "{medium:?} {r} {g} {b}");
    }
}

// S137-03: each control changes the drawing, and more shading is darker.
#[test]
fn s137_03_controls() {
    // The scene with a patch of fine texture, as photos have.
    let plain = scene(240, 180);
    let image = buf(240, 180, |x, y| {
        if x < 100 && y > 110 {
            let v = 120 + ((x * 37 + y * 91) % 7) as u8 * 18;
            [v, v / 2, 255 - v, 255]
        } else {
            at(&plain, x, y)
        }
    });
    let frame = ArtFrame::whole(240, 180);
    for medium in MEDIA {
        let base = ImageArt::new(medium);
        let made = draw_art(&base, &image, frame).expect("drawn");
        for change in [
            |a: &mut ImageArt| a.primary = 100.0,
            |a: &mut ImageArt| a.secondary = 100.0,
            |a: &mut ImageArt| a.grain = 100.0,
            |a: &mut ImageArt| a.intensity = 50.0,
        ] {
            let mut art = base;
            change(&mut art);
            let other = draw_art(&art, &image, frame).expect("drawn");
            assert!(
                far(&other, &made) > 0.1,
                "{medium:?} {art:?} {}",
                far(&other, &made)
            );
        }
    }
    let shade = |v: f64| {
        let art = ImageArt {
            secondary: v,
            ..ImageArt::new(ImageArtMedium::GraphiteShaded)
        };
        let made = draw_art(&art, &image, frame).expect("drawn");
        bytes(&made).iter().map(|c| u64::from(*c)).sum::<u64>()
    };
    assert!(shade(100.0) < shade(10.0));
}

// S137-04: a photo drawn small looks like the whole drawing made small.
#[test]
fn s137_04_scale() {
    let image = scene(480, 360);
    let (small, scale) = reduced(&image, 120).expect("smaller");
    for medium in MEDIA {
        let art = ImageArt::new(medium);
        let whole = draw_art(&art, &image, ArtFrame::whole(480, 360)).expect("drawn");
        let (whole_small, _) = reduced(&whole, 120).expect("smaller");
        let quick = draw_art(&art, &small, ArtFrame::whole(120, 90)).expect("drawn");
        let d = far(&whole_small, &quick);
        assert!(d < 16.0, "{medium:?} {d} at {scale}");
    }
}

// S137-04: the paper stays on the photo when it is cropped: the part drawn
// on its own matches the same part of the whole drawing.
#[test]
fn s137_04_crop_anchor() {
    let image = buf(200, 160, |_, _| [150, 150, 150, 255]);
    let part = ImageCrop {
        x: 0.25,
        y: 0.25,
        w: 0.5,
        h: 0.5,
        shape: CropShape::Rect,
    };
    for medium in MEDIA {
        let art = ImageArt::new(medium);
        let whole = draw_art(&art, &image, ArtFrame::whole(200, 160)).expect("drawn");
        let cut = buf(100, 80, |x, y| at(&image, x + 50, y + 40));
        let drawn = draw_art(&art, &cut, ArtFrame::of_part(100, 80, &part)).expect("drawn");
        let mut sum = 0u64;
        for y in 10..70 {
            for x in 10..90 {
                let (a, b) = (at(&drawn, x, y), at(&whole, x + 50, y + 40));
                sum += a
                    .iter()
                    .zip(b)
                    .map(|(a, b)| u64::from(a.abs_diff(b)))
                    .sum::<u64>();
            }
        }
        let mean = sum as f64 / (60.0 * 80.0 * 4.0);
        assert!(mean < 2.0, "{medium:?} {mean}");
    }
}

// S137-05: a step makes a stroke on its dark side, in the same place each
// time.
#[test]
fn s137_05_step() {
    let image = buf(160, 120, |x, _| {
        if x < 80 {
            [70, 70, 70, 255]
        } else {
            [235, 235, 235, 255]
        }
    });
    let made = draw(ImageArtMedium::GraphiteSketch, &image);
    for y in [30, 60, 90] {
        let row: Vec<u8> = (60..100).map(|x| at(&made, x, y)[0]).collect();
        let darkest = row.iter().enumerate().min_by_key(|(_, v)| **v).unwrap().0 + 60;
        assert!((74..=81).contains(&darkest), "{y}: {darkest}");
        let light = (100..140)
            .map(|x| u32::from(at(&made, x, y)[0]))
            .sum::<u32>()
            / 40;
        assert!(u32::from(row[darkest - 60]) + 40 < light, "{y}");
    }
    assert_eq!(made, draw(ImageArtMedium::GraphiteSketch, &image));
}

// S137-05: what is see-through around a shape leaves no dark rim inside it.
#[test]
fn s137_05_no_halo() {
    let image = buf(80, 80, |x, y| {
        if (20..60).contains(&x) && (20..60).contains(&y) {
            [235, 235, 235, 255]
        } else {
            [0, 0, 0, 0]
        }
    });
    // Every medium, a blueprint on its white palette.
    for medium in ImageArtMedium::ALL {
        let art = ImageArt {
            palette: u32::from(medium == ImageArtMedium::Blueprint),
            ..ImageArt::new(medium)
        };
        let made = draw_art(&art, &image, ArtFrame::whole(80, 80)).expect("drawn");
        let rim = (22..58)
            .map(|x| u32::from(at(&made, x, 21)[1]))
            .min()
            .unwrap();
        assert!(rim > 140, "{medium:?} {rim}");
    }
}

// S137-02: the look draws the effect after the filter, and a look framed as
// the whole photo is the plain one.
#[test]
fn s137_02_in_the_look() {
    let image = scene(64, 48);
    let look = ImageLook {
        art: Some(ImageArt::new(ImageArtMedium::Charcoal)),
        ..ImageLook::default()
    };
    let plain = apply_look(&look, &image, &|_| None, 1.0).expect("drawn");
    assert_ne!(plain, image);
    let framed =
        apply_look_in(&look, &image, &|_| None, 1.0, ArtFrame::whole(64, 48)).expect("drawn");
    assert_eq!(plain, framed);
    assert_eq!(plain, draw(ImageArtMedium::Charcoal, &image));
}

// S137-09: a filter goes over the drawing: a sketch with «Sepia» is warm.
#[test]
fn s137_09_filter_over_the_drawing() {
    let image = scene(160, 120);
    let art = Some(ImageArt::new(ImageArtMedium::GraphiteSketch));
    let alone = ImageLook {
        art,
        ..ImageLook::default()
    };
    let filtered = ImageLook {
        art,
        filter: Some(gafira_doc::ImageFilter {
            id: "sepia".into(),
            intensity: 100.0,
        }),
        ..ImageLook::default()
    };
    let a = apply_look(&alone, &image, &|_| None, 1.0).expect("drawn");
    let b = apply_look(&filtered, &image, &|_| None, 1.0).expect("drawn");
    let warm = |img: &ImageBuf| {
        let v = bytes(img);
        let (r, b): (u64, u64) = v.chunks_exact(4).fold((0, 0), |(r, b), px| {
            (r + u64::from(px[0]), b + u64::from(px[2]))
        });
        (r as f64 - b as f64) / (v.len() / 4) as f64
    };
    assert!(
        warm(&a).abs() < 3.0,
        "the sketch alone is grey: {}",
        warm(&a)
    );
    assert!(warm(&b) > 8.0, "the sepia shows over it: {}", warm(&b));
}
