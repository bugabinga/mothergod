//! The size of `-4`'s context-mixing model over sorted blocks: the
//! ceiling read `research/JOURNAL.md` S1-P10 opens with, before any format
//! change (charter #2131).
//!
//! Each block `mothergod::compress` would cut goes behind every filter
//! [`select::pick`] shortlists, then [`bwt::forward`], then
//! [`cm_path::encode`], the real range coder; the smallest trial is the
//! block's size. No screen drops a filter: `-4`'s ranks them by what they do
//! for unsorted bytes. Every sort is inverted and compared before its size
//! counts, because a transform that loses bytes prices well
//! (`research/JOURNAL.md` S1-L5).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use mothergod::filters::select::{self, Candidate};
use mothergod::{cm_path, codec};

use crate::bwt;

/// The block `mothergod::compress` cuts at, which
/// [`cm_path::MAX_OUTPUT_LEN`] equals.
pub const BLOCK_LEN: usize = cm_path::MAX_OUTPUT_LEN as usize;

/// Bytes a frame adds to a trial's stream: what a `Method::Cm` frame adds
/// to its own (magic, version, method, selector, both lengths, check
/// value), and a `u32` for the primary index.
const FRAME_BYTES: usize = 24 + size_of::<u32>();

/// One block behind one filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trial {
    /// The filter ahead of the sort.
    pub filter: Candidate,
    /// The frame's size: the coded stream and what a frame adds to it.
    pub bytes: usize,
}

/// Prices `block` behind `filter`.
///
/// # Panics
///
/// If the sort does not invert to the filtered bytes.
fn price(block: &[u8], filter: Candidate) -> Trial {
    let filtered = codec::apply_filter(filter, block);
    let sorted = bwt::forward(&filtered);
    assert!(
        bwt::inverse(&sorted) == filtered,
        "a priced sort must invert"
    );
    Trial {
        filter,
        bytes: cm_path::encode(&sorted.bytes).len() + FRAME_BYTES,
    }
}

/// Every trial of every block of `data`, `block_len` bytes each and the
/// last what remains, by block, in [`select::pick`]'s order. One trial runs
/// per logical CPU; each holds its filtered block and, one after the other,
/// the arrays [`bwt::forward`] states the peak of and the model's constant
/// tables.
///
/// # Panics
///
/// If `block_len` is zero, or a sort does not invert.
#[must_use]
pub fn trials(data: &[u8], block_len: usize) -> Vec<Vec<Trial>> {
    let blocks: Vec<(&[u8], Vec<Candidate>)> = data
        .chunks(block_len)
        .map(|block| (block, select::pick(block)))
        .collect();
    let jobs: Vec<(&[u8], Candidate)> = blocks
        .iter()
        .flat_map(|(block, filters)| filters.iter().map(|&filter| (*block, filter)))
        .collect();

    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            // Relaxed: the counter hands out each job once and orders
            // nothing else.
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(&(block, filter)) = jobs.get(at) else {
                return done;
            };
            done.push((at, price(block, filter)));
        }
    };
    let workers = thread::available_parallelism().map_or(1, |cpus| cpus.get().min(jobs.len()));
    let mut priced: Vec<(usize, Trial)> = thread::scope(|scope| {
        let handles: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("a trial's sort must invert"))
            .collect()
    });
    priced.sort_unstable_by_key(|&(at, _)| at);

    let mut priced = priced.into_iter().map(|(_, trial)| trial);
    blocks
        .iter()
        .map(|(_, filters)| priced.by_ref().take(filters.len()).collect())
        .collect()
}

/// The trial a block keeps: the smallest, a tie to the earlier.
///
/// # Panics
///
/// If `trials` is empty, which no block of [`trials`] is.
#[must_use]
pub fn kept(trials: &[Trial]) -> Trial {
    *trials
        .iter()
        .min_by_key(|trial| trial.bytes)
        .expect("pick always shortlists the identity")
}

#[cfg(test)]
mod tests {
    use super::*;
    use mothergod::Level;

    /// The method byte's place, after the magic and the version.
    const METHOD_OFFSET: usize = mothergod::MAGIC.len() + 1;

    /// Words drawn by a fixed recurrence: text enough that `-4` writes a
    /// `Method::Cm` frame for it.
    fn words(len: usize) -> Vec<u8> {
        let vocabulary = ["sort ", "block ", "suffix ", "the ", "model ", "of ", "a "];
        let mut state = 1u32;
        let mut text = Vec::new();
        while text.len() < len {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            text.extend_from_slice(vocabulary[(state >> 16) as usize % 7].as_bytes());
        }
        text.truncate(len);
        text
    }

    /// [`FRAME_BYTES`] is what a real frame carries beside its stream, plus
    /// the index only a sorted block has.
    #[test]
    fn a_trial_pays_what_a_cm_frame_pays_and_an_index() {
        let data = words(4000);
        let frame = mothergod::compress_level(&data, Level::Extreme);
        assert_eq!(frame[METHOD_OFFSET], mothergod::Method::Cm as u8);
        let stream = select::pick(&data)
            .into_iter()
            .map(|filter| cm_path::encode(&codec::apply_filter(filter, &data)).len())
            .min()
            .unwrap();
        assert_eq!(FRAME_BYTES, frame.len() - stream + size_of::<u32>());
    }

    /// [`BLOCK_LEN`] is where `compress` cuts, whose own constant is private:
    /// one byte more opens a second frame, and the first is not two of half
    /// the length. Any shorter cut that passes the first assertion divides
    /// the half too and fails the second.
    #[test]
    fn the_priced_block_is_the_one_compress_cuts() {
        let frames = |len| mothergod::compress_level(&vec![0; len], Level::Fastest);
        let block = frames(BLOCK_LEN);
        assert_eq!(frames(BLOCK_LEN + 1), [block.clone(), frames(1)].concat());
        assert_ne!(block, frames(BLOCK_LEN / 2).repeat(2));
    }

    /// Two blocks, the second short: each priced behind its own shortlist,
    /// in order, as pricing it alone does.
    #[test]
    fn trials_are_each_blocks_own_shortlist_in_order() {
        let data = words(1500);
        let alone = |block: &[u8]| -> Vec<Trial> {
            let filters = select::pick(block).into_iter();
            filters.map(|filter| price(block, filter)).collect()
        };
        let (first, second) = data.split_at(1000);
        assert_eq!(trials(&data, 1000), [alone(first), alone(second)]);
        assert_eq!(trials(&[], 1000), Vec::<Vec<Trial>>::new());
    }

    #[test]
    fn a_block_keeps_its_smallest_trial_and_a_tie_keeps_the_earlier() {
        let trial = |filter, bytes| Trial { filter, bytes };
        let trials = [
            trial(Candidate::Identity, 9),
            trial(Candidate::Bcj, 7),
            trial(Candidate::Reverse, 7),
        ];
        assert_eq!(kept(&trials), trials[1]);
    }
}
