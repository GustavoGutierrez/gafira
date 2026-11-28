//! The cache of finish plans (spec 117): one plan per node, stack, content,
//! scale and quality, within a memory budget, the least recently used out
//! first. A counter stands in for the clock, so the cache is deterministic.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{FinishPlan, FinishQuality};
use crate::PixelBuf;

/// What a plan depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FinishKey {
    pub node: u64,
    /// A hash of everything else of the node that changes its pixels.
    pub content: u64,
    pub stack: u64,
    /// The render scale in thousandths.
    pub scale_milli: u32,
    pub quality: FinishQuality,
}

/// Plans kept for reuse.
#[derive(Debug)]
pub struct FinishCache {
    budget: usize,
    used: usize,
    tick: u64,
    entries: BTreeMap<FinishKey, (Arc<FinishPlan>, u64)>,
}

impl FinishCache {
    /// The budget of spec 117: 256 MB.
    pub const BUDGET: usize = 256 * 1024 * 1024;

    #[must_use]
    pub fn new(budget: usize) -> Self {
        Self {
            budget,
            used: 0,
            tick: 0,
            entries: BTreeMap::new(),
        }
    }

    /// The plan stored for `key`, now the most recently used.
    pub fn get(&mut self, key: &FinishKey) -> Option<Arc<FinishPlan>> {
        self.tick += 1;
        let tick = self.tick;
        let (plan, last) = self.entries.get_mut(key)?;
        *last = tick;
        Some(Arc::clone(plan))
    }

    /// Stores `plan` for `key` and drops the least recently used plans past
    /// the budget; a plan larger than the budget is not kept.
    pub fn insert(&mut self, key: FinishKey, plan: Arc<FinishPlan>) {
        if let Some((old, _)) = self.entries.remove(&key) {
            self.used -= size_of(&old);
        }
        let size = size_of(&plan);
        if size > self.budget {
            return;
        }
        while self.used + size > self.budget {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, (_, last))| *last)
                .map(|(key, _)| *key)
            else {
                break;
            };
            if let Some((old, _)) = self.entries.remove(&oldest) {
                self.used -= size_of(&old);
            }
        }
        self.tick += 1;
        self.used += size;
        self.entries.insert(key, (plan, self.tick));
    }

    /// How many plans are kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The bytes the kept plans take.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.used
    }
}

/// The bytes the images of `plan` take.
fn size_of(plan: &FinishPlan) -> usize {
    [&plan.behind, &plan.overlay, &plan.flattened]
        .into_iter()
        .flatten()
        .map(|image| match image.data() {
            PixelBuf::Rgba8(d) | PixelBuf::Alpha8(d) => d.len(),
            PixelBuf::RgbaF32(d) => d.len() * 4,
        })
        .sum()
}
