//! Finding the people of a photo (spec 125) with a DETR-style instance
//! segmentation model: one set of boxes, class scores and mask logits per
//! query. The photo goes in stretched to the model's square; each mask
//! covers the whole photo, so it comes back stretched to the photo's
//! proportions, and each pixel goes to the person whose mask is surest
//! there.

use std::sync::Arc;

use gafira_doc::contract::{CancelToken, Progress};
use gafira_ports::vision::{PeopleMask, PersonDetector, Pixels, VisionError};
use image::imageops::{self, FilterType};

use crate::cutout::opaque;
use crate::runtime::Session;

/// How sure the model must be of a person.
const SURE: f32 = 0.5;

/// The most people kept.
const MOST: usize = 32;

/// A person smaller than this share of the photo is left out: a speck.
const LEAST_SHARE: f32 = 0.0005;

pub(crate) struct Detector {
    pub session: Arc<dyn Session>,
    pub side: usize,
    pub mean: [f32; 3],
    pub deviation: [f32; 3],
    pub person: usize,
}

fn cancelled(cancel: &CancelToken) -> Result<(), VisionError> {
    cancel.check().map_err(|_| VisionError::Cancelled)
}

fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// What the model gave, read by the sizes of its outputs: the boxes are
/// 4 numbers a query, the classes as many as there are, the masks a square.
#[derive(Debug)]
struct Outputs {
    queries: usize,
    classes: usize,
    side: usize,
    logits: Vec<f32>,
    masks: Vec<f32>,
}

fn sorted(outputs: Vec<Vec<f32>>) -> Result<Outputs, VisionError> {
    let wrong = || VisionError::Model("not the outputs of a detector".to_owned());
    if outputs.len() < 3 {
        return Err(wrong());
    }
    let mut by_size = outputs;
    by_size.sort_by_key(Vec::len);
    let masks = by_size.pop().ok_or_else(wrong)?;
    let logits = by_size.pop().ok_or_else(wrong)?;
    let boxes = by_size.pop().ok_or_else(wrong)?;
    let queries = boxes.len() / 4;
    if queries == 0 || boxes.len() % 4 != 0 || logits.len() % queries != 0 {
        return Err(wrong());
    }
    let classes = logits.len() / queries;
    let area = masks.len() / queries;
    // The square's side: the cast is exact for any real mask.
    let side = (area as f64).sqrt().round() as usize;
    if side * side * queries != masks.len() {
        return Err(wrong());
    }
    Ok(Outputs {
        queries,
        classes,
        side,
        logits,
        masks,
    })
}

/// The people of `out`: the queries sure enough to be a person of class
/// `person`, the surest first, with their scores.
fn people_of(out: &Outputs, person: usize) -> Vec<(usize, f32)> {
    if person >= out.classes {
        return Vec::new();
    }
    let mut found: Vec<(usize, f32)> = (0..out.queries)
        .map(|q| (q, sigmoid(out.logits[q * out.classes + person])))
        .filter(|(_, score)| *score >= SURE)
        .collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    found.truncate(MOST);
    found
}

/// The size of a mask for a `w` × `h` photo.
fn mask_size(w: u32, h: u32) -> (u32, u32) {
    let longest = w.max(h).max(1);
    if longest <= PeopleMask::LONGEST {
        return (w.max(1), h.max(1));
    }
    let k = f64::from(PeopleMask::LONGEST) / f64::from(longest);
    // Smaller than the photo: the casts are exact.
    (
        ((f64::from(w) * k).round() as u32).max(1),
        ((f64::from(h) * k).round() as u32).max(1),
    )
}

/// The labels of `people` on a `w` × `h` mask: each pixel to the person
/// whose mask logit is highest there, when it is above 0. People left with
/// almost nothing are dropped and the rest numbered again from 1.
fn labelled(out: &Outputs, people: &[(usize, f32)], (w, h): (u32, u32)) -> PeopleMask {
    let side = out.side;
    let plane = |q: usize| &out.masks[q * side * side..(q + 1) * side * side];
    let logit = |q: usize, x: f32, y: f32| -> f32 {
        // Bilinear, px centres at halves, clamped at the edges.
        let s = side as f32;
        let fx = (x * s - 0.5).clamp(0.0, s - 1.0);
        let fy = (y * s - 0.5).clamp(0.0, s - 1.0);
        let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(side - 1), (y0 + 1).min(side - 1));
        let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
        let p = plane(q);
        let top = p[y0 * side + x0] * (1.0 - tx) + p[y0 * side + x1] * tx;
        let bottom = p[y1 * side + x0] * (1.0 - tx) + p[y1 * side + x1] * tx;
        top * (1.0 - ty) + bottom * ty
    };
    let (wu, hu) = (w as usize, h as usize);
    let mut labels = vec![0u8; wu * hu];
    let mut areas = vec![0usize; people.len() + 1];
    for y in 0..hu {
        let v = (y as f32 + 0.5) / h as f32;
        for x in 0..wu {
            let u = (x as f32 + 0.5) / w as f32;
            let mut best = (0usize, 0.0f32);
            for (i, (q, _)) in people.iter().enumerate() {
                let l = logit(*q, u, v);
                if l > best.1 {
                    best = (i + 1, l);
                }
            }
            labels[y * wu + x] = u8::try_from(best.0).unwrap_or(0);
            areas[best.0] += 1;
        }
    }
    // Number the people that keep enough of the photo again, in order.
    let least = (LEAST_SHARE * (wu * hu) as f32).ceil() as usize;
    let mut renumber = vec![0u8; people.len() + 1];
    let mut scores = Vec::new();
    for (i, (_, score)) in people.iter().enumerate() {
        if areas[i + 1] >= least.max(1) {
            scores.push(*score);
            renumber[i + 1] = u8::try_from(scores.len()).unwrap_or(0);
        }
    }
    for label in &mut labels {
        *label = renumber[usize::from(*label)];
    }
    PeopleMask {
        width: w,
        height: h,
        labels,
        scores,
    }
}

impl Detector {
    /// What goes in: the photo stretched to the square, the channels one
    /// after the other, 0 to 1, less the mean and over the deviation.
    fn input(&self, image: &Pixels) -> Vec<f32> {
        // A model's side is small: the cast is exact.
        let side = self.side as u32;
        let small = imageops::resize(&opaque(image), side, side, FilterType::Triangle);
        (0..3)
            .flat_map(|c| {
                let (mean, deviation) = (self.mean[c], self.deviation[c]);
                small
                    .pixels()
                    .map(move |p| (f32::from(p.0[c]) / 255.0 - mean) / deviation)
                    .collect::<Vec<f32>>()
            })
            .collect()
    }
}

impl PersonDetector for Detector {
    fn people(
        &self,
        image: &Pixels,
        progress: &dyn Progress,
        cancel: &CancelToken,
    ) -> Result<PeopleMask, VisionError> {
        cancelled(cancel)?;
        progress.report(0.1);
        let input = self.input(image);
        let out = sorted(self.session.run_all(vec![input])?)?;
        cancelled(cancel)?;
        progress.report(0.7);
        let people = people_of(&out, self.person);
        let (w, h) = image.size();
        let mask = labelled(&out, &people, mask_size(w, h));
        cancelled(cancel)?;
        progress.report(1.0);
        Ok(mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Outputs of `queries` queries, 5 classes (more than the 4 numbers of
    /// a box, as in every real model), 4 × 4 masks, the boxes
    /// first or not.
    fn outputs(scores: &[[f32; 5]], masks: &[[f32; 16]]) -> Vec<Vec<f32>> {
        let boxes = vec![0.5; scores.len() * 4];
        let logits = scores.iter().flatten().copied().collect();
        let masks = masks.iter().flatten().copied().collect();
        // Not in the order of the sizes: they are read by their sizes.
        vec![masks, boxes, logits]
    }

    const NO: f32 = -9.0;
    const YES: f32 = 9.0;

    // S125-12: the outputs are told apart by their sizes; people are the
    // queries sure of the person class, the surest first.
    #[test]
    fn s125_12_the_people_of_the_outputs() {
        let left = {
            let mut m = [NO; 16];
            for y in 0..4 {
                m[y * 4] = YES;
                m[y * 4 + 1] = YES;
            }
            m
        };
        let right = {
            let mut m = [NO; 16];
            for y in 0..4 {
                m[y * 4 + 3] = YES;
            }
            m
        };
        let out = sorted(outputs(
            &[
                [NO, 1.0, NO, NO, NO],
                [NO, NO, YES, NO, NO],
                [NO, 3.0, NO, NO, NO],
            ],
            &[left, [YES; 16], right],
        ))
        .unwrap();
        assert_eq!((out.queries, out.classes, out.side), (3, 5, 4));
        let people = people_of(&out, 1);
        // Query 1 is of another class; query 2 is surer than query 0.
        assert_eq!(people.iter().map(|p| p.0).collect::<Vec<_>>(), vec![2, 0]);
        let mask = labelled(&out, &people, (8, 4));
        assert_eq!(mask.count(), 2);
        // The surest is 1: the right column; the left half is 2.
        assert_eq!(mask.labels[7], 1);
        assert_eq!(mask.labels[0], 2);
        assert_eq!(mask.labels[4], 0);
        assert!(mask.scores[0] > mask.scores[1]);
    }

    // S125-12: nothing sure, nothing found; a speck is left out.
    #[test]
    fn s125_12_nobody() {
        let out = sorted(outputs(&[[NO; 5]], &[[YES; 16]])).unwrap();
        let mask = labelled(&out, &people_of(&out, 1), (4, 4));
        assert_eq!(mask.count(), 0);
        assert!(mask.labels.iter().all(|l| *l == 0));
        let mut speck = [NO; 16];
        speck[5] = 0.2;
        let out = sorted(outputs(&[[NO, YES, NO, NO, NO]], &[speck])).unwrap();
        let mask = labelled(&out, &people_of(&out, 1), (400, 400));
        assert_eq!(mask.count(), 0);
        assert!(sorted(vec![vec![1.0; 3]]).is_err());
    }

    // S125-12: the mask keeps the photo's proportions, at most 1024 a side.
    #[test]
    fn s125_12_the_size_of_a_mask() {
        assert_eq!(mask_size(800, 600), (800, 600));
        assert_eq!(mask_size(4000, 3000), (1024, 768));
        assert_eq!(mask_size(1000, 5000), (205, 1024));
    }
}
