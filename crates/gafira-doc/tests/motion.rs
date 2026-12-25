//! Spec 173: the time of an image that moves, and where it lives in the
//! document.

use std::num::NonZeroU32;

use gafira_doc::{
    AssetRef, ContentHash, FrameContent, FrameNode, ImageLook, ImageNode, Motion, Plays,
    ShapeGeometry,
};

fn asset(byte: u8) -> AssetRef {
    AssetRef::new(ContentHash([byte; 32]))
}

fn times(n: u32) -> Option<NonZeroU32> {
    NonZeroU32::new(n)
}

/// Two seconds, without end.
fn orbit() -> Motion {
    Motion::new(asset(9), 2_000_000, None)
}

/// The instant shown when the clock has run for `ms`.
fn at(motion: &Motion, ms: u64) -> u64 {
    motion.instant(motion.advanced(ms * 1000)) / 1000
}

// CA-01: after ten laps the instant is still exact.
#[test]
fn s173_ca01_ten_laps_do_not_drift() {
    let motion = orbit();
    assert_eq!(at(&motion, 500), 500);
    assert_eq!(at(&motion, 2000), 0);
    assert_eq!(at(&motion, 20_500), 500);
    let year = 31_536_000_000;
    assert_eq!(at(&motion, year + 1500), 1500);
}

// CA-02: from 500 to 1500 ms at 2x each lap lasts 500 ms and starts at 500.
#[test]
fn s173_ca02_the_part_and_the_speed_go_together() {
    let motion = Motion {
        trim: Some((500_000, 1_500_000)),
        speed: 2000,
        ..orbit()
    };
    assert_eq!(at(&motion, 0), 500);
    assert_eq!(at(&motion, 250), 1000);
    assert_eq!(at(&motion, 500), 500);
    assert_eq!(motion.takes(1_000_000), 500_000);
}

// §4 step 3: past its laps it holds the last instant, never the first one.
#[test]
fn s173_a_finite_one_stays_at_its_end() {
    let motion = Motion {
        file_plays: times(2),
        cycle_us: 1_000_000,
        ..orbit()
    };
    assert_eq!(motion.instant(1_999_999), 999_999);
    for run in [2_000_000, 2_000_001, u64::MAX] {
        assert_eq!(motion.instant(run), 999_999, "{run}");
        assert!(motion.is_over(run));
    }
    assert!(!motion.is_over(1_999_999));
    // The person's choice wins over the file's.
    let forever = Motion {
        plays: Plays::Forever,
        ..motion.clone()
    };
    assert_eq!(forever.instant(2_000_000), 0);
    let once = Motion {
        plays: Plays::Times(NonZeroU32::MIN),
        ..motion
    };
    assert_eq!(once.instant(1_000_000), 999_999);
}

// RF-03: frozen, no clock moves it, and it rests there.
#[test]
fn s173_a_frozen_one_does_not_move() {
    let motion = Motion {
        still: Some(700_000),
        ..orbit()
    };
    assert_eq!(motion.instant(0), 700_000);
    assert_eq!(motion.instant(u64::MAX), 700_000);
    assert_eq!(motion.resting(), 700_000);
    let trimmed = Motion {
        trim: Some((300_000, 400_000)),
        ..orbit()
    };
    assert_eq!(trimmed.resting(), 300_000);
}

// §4 step 2: every speed keeps time in whole numbers, near the limits too.
#[test]
fn s173_speeds_are_exact() {
    for speed in [250, 333, 1000, 1500, 4000] {
        let motion = Motion { speed, ..orbit() };
        assert!(motion.is_valid());
        assert_eq!(motion.advanced(3_000_000), 3_000 * u64::from(speed));
        assert!(motion.advanced(motion.takes(1_234_567)) >= 1_234_567);
        assert!(motion.advanced(motion.takes(1_234_567) - 1) < 1_234_567);
    }
    let fast = Motion {
        speed: 4000,
        ..orbit()
    };
    assert_eq!(fast.advanced(u64::MAX), u64::MAX);
}

// RF-03: an empty part, a speed out of range or an instant past the end is
// refused.
#[test]
fn s173_what_cannot_be_played_is_not_valid() {
    let wrong = [
        Motion {
            cycle_us: 0,
            ..orbit()
        },
        Motion {
            cycle_us: Motion::MAX_CYCLE_US + 1,
            ..orbit()
        },
        Motion {
            speed: 249,
            ..orbit()
        },
        Motion {
            speed: 4001,
            ..orbit()
        },
        Motion {
            trim: Some((5, 5)),
            ..orbit()
        },
        Motion {
            trim: Some((9, 5)),
            ..orbit()
        },
        Motion {
            trim: Some((0, 2_000_001)),
            ..orbit()
        },
        Motion {
            still: Some(2_000_000),
            ..orbit()
        },
        Motion {
            animation: Some(String::new()),
            ..orbit()
        },
    ];
    for motion in wrong {
        assert!(!motion.is_valid(), "{motion:?}");
    }
    assert!(orbit().is_valid());
}

// §5: what is saved is small, comes back the same, and an image without
// motion is written as before.
#[test]
fn s173_the_wire_form_comes_back() {
    let still = ImageNode::new(asset(1));
    let written = serde_json::to_string(&still).expect("writes");
    assert!(!written.contains("motion"));

    let json = serde_json::to_value(orbit()).expect("writes");
    let keys: Vec<&String> = json.as_object().expect("an object").keys().collect();
    assert_eq!(keys, ["cycleUs", "source"]);

    let full = Motion {
        file_plays: times(3),
        animation: Some("inversa".to_owned()),
        speed: 500,
        plays: Plays::Times(NonZeroU32::MIN),
        trim: Some((1, 9)),
        still: Some(4),
        ..orbit()
    };
    let image = still.moving(asset(2), Some(full));
    let written = serde_json::to_string(&image).expect("writes");
    let back: ImageNode = serde_json::from_str(&written).expect("reads");
    assert_eq!(back, image);
}

// P7: the file that moves is an asset the image needs.
#[test]
fn s173_the_file_is_kept_with_the_image() {
    let image = ImageNode::new(asset(1)).moving(asset(2), Some(orbit()));
    let assets: Vec<AssetRef> = image.assets().collect();
    assert_eq!(assets, [asset(2), asset(9)]);
    // Its look and its crop keep it moving; new pixels do not (RF-04).
    assert!(image.looking(ImageLook::default()).motion.is_some());
    assert!(image.edited(asset(3), asset(2)).motion.is_none());
}

// RF-04: in and out of a frame it keeps moving; another photo does not take
// the motion of the old one.
#[test]
fn s173_a_frame_carries_the_motion() {
    let content = |byte| {
        Some(FrameContent {
            asset: asset(byte),
            natural: (10, 10),
        })
    };
    let moving = ImageNode::new(asset(2)).moving(asset(2), Some(orbit()));
    let frame = FrameNode::new(ShapeGeometry::Ellipse)
        .holding(content(2))
        .with_photo(&moving);
    assert!(frame.is_valid());
    assert_eq!(frame.photo(), Some(moving));
    assert!(frame.photo_assets().contains(&asset(9)));
    assert!(frame.holding(content(3)).photo_motion.is_none());
    let mut empty = frame;
    empty.content = None;
    assert!(!empty.is_valid());
}

// The picture of each instant and of each inner animation has its own name.
#[test]
fn s173_each_frame_has_its_own_name() {
    let one = orbit();
    let other = Motion {
        animation: Some("inversa".to_owned()),
        ..orbit()
    };
    assert_eq!(one.frame(5), orbit().frame(5));
    assert_ne!(one.frame(5), one.frame(6));
    assert_ne!(one.frame(5), other.frame(5));
}
