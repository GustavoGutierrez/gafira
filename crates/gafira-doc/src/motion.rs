//! An image that moves (spec 173): the animated file it comes from and how
//! this element plays it. The element keeps showing a still picture as its
//! asset, so whatever does not know about motion draws that one.
//!
//! Instants are whole microseconds of the original cycle. The domain owns no
//! clock: the caller says how much time has gone by.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::timeline::AssetRef;

/// How many times the segment is played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Plays {
    /// As the file says.
    #[default]
    Original,
    /// This many whole laps.
    Times(NonZeroU32),
    Forever,
}

/// The animation of an image element.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Motion {
    /// The animated file, byte for byte as it was brought in (P7).
    pub source: AssetRef,
    /// How long one lap of the file lasts, in microseconds.
    pub cycle_us: u64,
    /// The laps the file asks for; none plays it without end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_plays: Option<NonZeroU32>,
    /// Which of the animations of the file, when it holds several.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<String>,
    /// The speed in thousandths, [`Self::MIN_SPEED`] to [`Self::MAX_SPEED`].
    #[serde(default = "normal", skip_serializing_if = "is_normal")]
    pub speed: u32,
    #[serde(default, skip_serializing_if = "is_original")]
    pub plays: Plays,
    /// The part of the cycle that is played: its start, and its end left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trim: Option<(u64, u64)>,
    /// The instant it is frozen at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub still: Option<u64>,
}

const fn normal() -> u32 {
    Motion::NORMAL_SPEED
}

fn is_normal(speed: &u32) -> bool {
    *speed == Motion::NORMAL_SPEED
}

fn is_original(plays: &Plays) -> bool {
    *plays == Plays::Original
}

impl Motion {
    pub const NORMAL_SPEED: u32 = 1000;
    pub const MIN_SPEED: u32 = 250;
    pub const MAX_SPEED: u32 = 4000;
    /// The longest cycle, a day: far past any real file.
    pub const MAX_CYCLE_US: u64 = 86_400_000_000;
    /// The longest name of an inner animation, in bytes.
    pub const MAX_NAME: usize = 256;

    /// `source`, as it plays by itself.
    #[must_use]
    pub const fn new(source: AssetRef, cycle_us: u64, file_plays: Option<NonZeroU32>) -> Self {
        Self {
            source,
            cycle_us,
            file_plays,
            animation: None,
            speed: Self::NORMAL_SPEED,
            plays: Plays::Original,
            trim: None,
            still: None,
        }
    }

    /// Whether it can be played.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        (1..=Self::MAX_CYCLE_US).contains(&self.cycle_us)
            && (Self::MIN_SPEED..=Self::MAX_SPEED).contains(&self.speed)
            && self
                .trim
                .is_none_or(|(start, end)| start < end && end <= self.cycle_us)
            && self.still.is_none_or(|at| at < self.cycle_us)
            && self
                .animation
                .as_ref()
                .is_none_or(|name| !name.is_empty() && name.len() <= Self::MAX_NAME)
    }

    /// The part of the cycle that is played, its end left out.
    #[must_use]
    pub fn segment(&self) -> (u64, u64) {
        self.trim.unwrap_or((0, self.cycle_us))
    }

    /// The laps it plays; none is without end.
    #[must_use]
    pub const fn laps(&self) -> Option<NonZeroU32> {
        match self.plays {
            Plays::Original => self.file_plays,
            Plays::Times(times) => Some(times),
            Plays::Forever => None,
        }
    }

    /// How far it advances in `elapsed_us` of the clock.
    #[must_use]
    pub fn advanced(&self, elapsed_us: u64) -> u64 {
        let far = u128::from(elapsed_us) * u128::from(self.speed) / u128::from(Self::NORMAL_SPEED);
        u64::try_from(far).unwrap_or(u64::MAX)
    }

    /// The clock time it takes to advance `run_us`, rounded up.
    #[must_use]
    pub fn takes(&self, run_us: u64) -> u64 {
        let speed = u128::from(self.speed.max(1));
        let time = (u128::from(run_us) * u128::from(Self::NORMAL_SPEED)).div_ceil(speed);
        u64::try_from(time).unwrap_or(u64::MAX)
    }

    /// The instant of the cycle it shows after advancing `run_us` from its
    /// start. Once its laps are over it stays at its last instant; frozen, at
    /// the one it was frozen at.
    #[must_use]
    pub fn instant(&self, run_us: u64) -> u64 {
        if let Some(at) = self.still {
            return at;
        }
        let (start, end) = self.segment();
        let length = end.saturating_sub(start).max(1);
        if self.is_over(run_us) {
            return start + (length - 1);
        }
        start + run_us % length
    }

    /// Whether its laps are over after advancing `run_us`.
    #[must_use]
    pub fn is_over(&self, run_us: u64) -> bool {
        let (start, end) = self.segment();
        let length = end.saturating_sub(start).max(1);
        self.laps()
            .is_some_and(|laps| u128::from(run_us) >= u128::from(length) * u128::from(laps.get()))
    }

    /// The instant it rests at when nobody plays it: the frozen one, or the
    /// start of what is played.
    #[must_use]
    pub fn resting(&self) -> u64 {
        self.still.unwrap_or(self.segment().0)
    }

    /// What the picture of the instant `at` is kept under in memory.
    #[must_use]
    pub fn frame(&self, at: u64) -> AssetRef {
        let mut told = at.to_le_bytes().to_vec();
        told.extend(self.animation.iter().flat_map(|name| name.bytes()));
        crate::image_look::name_of(self.source, &told)
    }
}

impl crate::Document {
    /// The document with its moving pictures stopped (spec 173): each one
    /// shows the asset `at` names for it, or its picture at rest when it
    /// names none. `None` when `at` names none at all.
    #[must_use]
    pub fn posed(
        &self,
        mut at: impl FnMut(&crate::Node, &Motion) -> Option<AssetRef>,
    ) -> Option<Self> {
        use crate::NodeKind;
        let mut posed = self.clone();
        let mut any = false;
        for page in &self.pages {
            for (id, node) in &page.nodes {
                let (poster, motion) = match &node.kind {
                    NodeKind::Image(image) => (Some(image.asset), &image.motion),
                    NodeKind::Frame(frame) => (frame.content.map(|c| c.asset), &frame.photo_motion),
                    _ => continue,
                };
                let (Some(poster), Some(motion)) = (poster, motion) else {
                    continue;
                };
                let Some(shown) = at(node, motion) else {
                    continue;
                };
                any = true;
                let mut still = (**node).clone();
                match &mut still.kind {
                    NodeKind::Image(image) => {
                        image.asset = shown;
                        image.motion = None;
                    }
                    NodeKind::Frame(frame) => {
                        if let Some(content) = &mut frame.content {
                            content.asset = shown;
                        }
                        frame.photo_motion = None;
                    }
                    _ => {}
                }
                if let Some(entry) = self.assets.get(&poster).cloned() {
                    posed.assets.entry(shown).or_insert(entry);
                }
                if let Some(page) = posed.pages.iter_mut().find(|p| p.id == page.id) {
                    std::sync::Arc::make_mut(page)
                        .nodes
                        .insert(*id, std::sync::Arc::new(still));
                }
            }
        }
        any.then_some(posed)
    }
}
