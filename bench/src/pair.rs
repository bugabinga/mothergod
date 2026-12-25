//! Base-against-head decode time, alternated in one process tree (issue
//! #1978): the one line a decode speed claim and its review each paste, so
//! neither seat pools a percentage by hand.
//!
//! `baseline_gate pair <base binary>` runs `<base binary> decode-seconds`
//! and its own build's `decode-seconds` as child processes, alternately,
//! and reads each [`seconds_line`]. `pair --level <1-4>` hands both
//! children the level, so a `-4` claim times the `Method::Cm` walk and not
//! the default level's decoder; a base whose line names another level,
//! or none, is refused rather than paired. Both children run on one machine
//! moments apart, so the clock and the load cancel in each pair's
//! [`Pair::ratio`]. Code layout and memory placement do not: each build
//! draws its own, which is why a delta reads only past [`PairReport::margin`].
//! The CPU model does not cancel across runners either, so a reviewer
//! reproduces the verdict on its own runner and cites its own line beside
//! the author's; the two figures need not match.
//!
//! This module holds the arithmetic and the line format; the binary owns
//! the processes.

use crate::field::{level_digit, level_label, level_of_digit};
use crate::speed::{median_of_sorted, spread_of_sorted};
use mothergod::Level;
use std::fmt;

/// The least margin a [`PairReport`] states: how far the whole `-3`
/// decode's [`PairReport::ratio`] moved across layout-only builds of one
/// commit, largest over smallest less one. The widest reading is 3.5% on
/// an Intel Xeon 6973P-C, 0.3% on an AMD EPYC 9V74 (`research/JOURNAL.md`
/// S2-A176, S2-A174), rounded up to the next whole percent as S2-A161's
/// 7.4% became `RATE_NOISE_FLOOR`'s 8%. It is a lower bound, six builds on
/// one model and three on the other, and a wider reading on any model
/// raises it; a narrower one lowers it only with a Xeon reading that
/// agrees (issue #2100).
pub const PAIR_NOISE_FLOOR: f64 = 0.04;

/// Text before the seconds in a [`seconds_line`].
const SECONDS_PREFIX: &str = "bench speed pair: decode seconds ";

/// Text between the seconds and the byte count in a [`seconds_line`].
const SECONDS_INFIX: &str = " over ";

/// Text after the byte count in a [`seconds_line`].
const SECONDS_SUFFIX: &str = " bytes";

/// Text between [`SECONDS_SUFFIX`] and the level's digit in a
/// [`seconds_line`].
const LEVEL_INFIX: &str = " at -";

/// One `decode-seconds` child's reading: what [`seconds_line`] prints and
/// [`parse_seconds_line`] reads back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    /// The gate cases' decode time, finite and above zero.
    pub seconds: f64,
    /// The original bytes decoded.
    pub bytes: usize,
    /// The level the cases were compressed at, so the decoder timed.
    pub level: Level,
}

/// The line `baseline_gate decode-seconds` prints: the gate cases' decode
/// time ([`crate::speed::decode_seconds`]) in `f64`'s shortest round-trip
/// form, so no digit is lost between the processes, the bytes decoded, and
/// the level they were compressed at.
#[must_use]
pub fn seconds_line(reading: Reading) -> String {
    let Reading {
        seconds,
        bytes,
        level,
    } = reading;
    format!(
        "{SECONDS_PREFIX}{seconds}{SECONDS_INFIX}{bytes}{SECONDS_SUFFIX}{LEVEL_INFIX}{}",
        level_digit(level)
    )
}

/// The first [`seconds_line`] in `output`, or `None` when it holds none.
/// Seconds that are not finite and above zero are no line, because a ratio
/// of them is no reading. A line with no level is a build from before the
/// level was printed, which timed only the default level, and reads as
/// that.
#[must_use]
pub fn parse_seconds_line(output: &str) -> Option<Reading> {
    output.lines().find_map(|line| {
        let rest = line.strip_prefix(SECONDS_PREFIX)?;
        let (seconds, rest) = rest.split_once(SECONDS_INFIX)?;
        let (bytes, level) = match rest.split_once(LEVEL_INFIX) {
            Some((bytes, digit)) => (bytes, level_of_digit(digit)?),
            None => (rest, Level::default()),
        };
        let bytes = bytes.strip_suffix(SECONDS_SUFFIX)?.parse().ok()?;
        let seconds: f64 = seconds.parse().ok()?;
        (seconds.is_finite() && seconds > 0.0).then_some(Reading {
            seconds,
            bytes,
            level,
        })
    })
}

/// Whether the head build runs first in the pair at zero-based `index`.
/// The order alternates, base first on even pairs, so a drift that slows
/// every later run (a warming core, a neighbour's load ramping) favours
/// each build in turn rather than always the one read first.
#[must_use]
pub const fn head_first(index: usize) -> bool {
    index % 2 == 1
}

/// One pair: each build's decode seconds over the same gate cases, read
/// moments apart.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pair {
    /// The base build's seconds, from the binary `pair` names.
    pub base: f64,
    /// The head build's seconds, from the binary that runs `pair`.
    pub head: f64,
}

impl Pair {
    /// The head's seconds over the base's: below 1, the head decodes
    /// faster.
    #[must_use]
    pub fn ratio(self) -> f64 {
        self.head / self.base
    }
}

/// The pairs of one `baseline_gate pair` run, on the CPU model it names,
/// pooled as the median of [`Pair::ratio`]: one preempted pair on a shared
/// runner moves a sum of seconds, and not a median.
#[derive(Debug, Clone, PartialEq)]
pub struct PairReport {
    /// [`crate::reference::cpu_model`] where both builds ran; `None` when
    /// unreadable.
    cpu: Option<String>,
    /// The level both builds compressed the cases at, so the decoder whose
    /// time the report is.
    level: Level,
    /// At least one pair, in the order they ran.
    pairs: Vec<Pair>,
}

impl PairReport {
    /// The report of `pairs` at `level` read on `cpu`, or `None` for no
    /// pair, which has no median.
    #[must_use]
    pub fn new(cpu: Option<String>, level: Level, pairs: Vec<Pair>) -> Option<Self> {
        (!pairs.is_empty()).then_some(Self { cpu, level, pairs })
    }

    /// Every pair's [`Pair::ratio`], ascending.
    fn sorted_ratios(&self) -> Vec<f64> {
        let mut ratios: Vec<f64> = self.pairs.iter().map(|pair| pair.ratio()).collect();
        ratios.sort_by(f64::total_cmp);
        ratios
    }

    /// The median pair's head-over-base time.
    #[must_use]
    pub fn ratio(&self) -> f64 {
        median_of_sorted(&self.sorted_ratios())
    }

    /// The spread of the pairs' ratios, largest over smallest less one:
    /// how far this run's own readings disagree.
    #[must_use]
    pub fn spread(&self) -> f64 {
        spread_of_sorted(&self.sorted_ratios())
    }

    /// The margin this run states: its [`Self::spread`], never under
    /// [`PAIR_NOISE_FLOOR`], which no single run can see.
    #[must_use]
    pub fn margin(&self) -> f64 {
        self.spread().max(PAIR_NOISE_FLOOR)
    }

    /// The head's change in decode time, [`Self::ratio`] less one, when it
    /// lies past [`Self::margin`] either way; `None` inside it, which is no
    /// reading.
    #[must_use]
    pub fn change(&self) -> Option<f64> {
        let (ratio, margin) = (self.ratio(), self.margin());
        (ratio < 1.0 - margin || ratio > 1.0 + margin).then_some(ratio - 1.0)
    }
}

/// The run's one line, the line a claim and its review paste: the level
/// timed, the pooled ratio, the pair count and range, the margin and where
/// it came from, the verdict, and the CPU model.
impl fmt::Display for PairReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ratios = self.sorted_ratios();
        let source = if self.spread() > PAIR_NOISE_FLOOR {
            "this run's spread"
        } else {
            "PAIR_NOISE_FLOOR"
        };
        write!(
            f,
            "bench speed pair: {} head/base decode time {:.4}, median of {} pairs, \
             range {:.4} to {:.4}, margin {:.1}% ({source}): ",
            level_label(self.level),
            self.ratio(),
            self.pairs.len(),
            ratios[0],
            ratios[ratios.len() - 1],
            self.margin() * 100.0,
        )?;
        match self.change() {
            Some(change) => write!(f, "head decode time {:+.1}%", change * 100.0)?,
            None => write!(f, "no reading (inside the margin)")?,
        }
        write!(f, " on {}", self.cpu.as_deref().unwrap_or("unknown CPU"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A report on CPU `A` of one pair per ratio, base 1 second each.
    fn report(ratios: &[f64]) -> PairReport {
        let pairs = ratios
            .iter()
            .map(|&ratio| Pair {
                base: 1.0,
                head: ratio,
            })
            .collect();
        PairReport::new(Some("A".to_string()), Level::default(), pairs).expect("at least one pair")
    }

    #[test]
    fn a_seconds_line_parses_back_to_every_digit_at_every_level() {
        for level in crate::field::LEVELS {
            let reading = Reading {
                seconds: 1.234_567_890_123_456_7,
                bytes: 550_000,
                level,
            };
            let line = seconds_line(reading);
            assert_eq!(parse_seconds_line(&line), Some(reading), "{line}");
            let output = format!("a warning first\n{line}\ntrailing\n");
            assert_eq!(parse_seconds_line(&output), Some(reading), "{line}");
        }
    }

    #[test]
    fn a_seconds_line_names_its_level() {
        let line = seconds_line(Reading {
            seconds: 1.5,
            bytes: 10,
            level: Level::Extreme,
        });
        assert_eq!(
            line,
            "bench speed pair: decode seconds 1.5 over 10 bytes at -4"
        );
    }

    #[test]
    fn a_seconds_line_with_no_level_is_a_default_level_reading() {
        // The line every build printed before the level was added, so an
        // older base pairs at the default level and is refused at another.
        assert_eq!(
            parse_seconds_line("bench speed pair: decode seconds 1.5 over 10 bytes"),
            Some(Reading {
                seconds: 1.5,
                bytes: 10,
                level: Level::default(),
            })
        );
    }

    #[test]
    fn a_seconds_line_of_no_usable_time_count_or_level_is_no_line() {
        for line in [
            "bench speed pair: decode seconds 0 over 10 bytes",
            "bench speed pair: decode seconds -1 over 10 bytes",
            "bench speed pair: decode seconds NaN over 10 bytes",
            "bench speed pair: decode seconds inf over 10 bytes",
            "bench speed pair: decode seconds 1.5 over ten bytes",
            "bench speed pair: decode seconds 1.5 over 10",
            "bench speed pair: decode seconds 1.5 over 10 bytes at -",
            "bench speed pair: decode seconds 1.5 over 10 bytes at -5",
            "bench speed pair: decode seconds 1.5 over 10 bytes at -44",
            "bench speed pair: decode seconds 1.5 over 10 at -4",
            "bench speed gate: decode cost 459.05 instructions/byte, 252477751 over 550000 bytes",
            "unknown mode \"decode-seconds\"",
        ] {
            assert_eq!(parse_seconds_line(line), None, "{line}");
        }
    }

    #[test]
    fn the_order_alternates_base_first() {
        let order: Vec<bool> = (0..4).map(head_first).collect();
        assert_eq!(order, [false, true, false, true]);
    }

    #[test]
    fn no_pair_is_no_report() {
        assert_eq!(PairReport::new(None, Level::default(), Vec::new()), None);
    }

    #[test]
    fn the_pool_is_the_median_ratio_and_one_outlier_does_not_move_it() {
        let steady = report(&[0.90, 0.88, 0.89]);
        assert!((steady.ratio() - 0.89).abs() < 1e-12);
        let preempted = report(&[0.90, 0.88, 3.0]);
        assert!((preempted.ratio() - 0.90).abs() < 1e-12);
    }

    #[test]
    fn a_change_inside_the_floor_is_no_reading_either_way() {
        for ratios in [[0.97, 0.97, 0.97], [1.03, 1.03, 1.03], [1.0, 1.0, 1.0]] {
            let inside = report(&ratios);
            assert!(inside.spread() < PAIR_NOISE_FLOOR);
            assert!((inside.margin() - PAIR_NOISE_FLOOR).abs() < 1e-12);
            assert_eq!(inside.change(), None, "{ratios:?}");
        }
    }

    #[test]
    fn a_change_past_the_floor_reads_with_its_sign() {
        let faster = report(&[0.80, 0.80, 0.81]).change().expect("past 4%");
        assert!((faster + 0.20).abs() < 1e-12, "{faster}");
        let slower = report(&[1.20, 1.20, 1.21]).change().expect("past 4%");
        assert!((slower - 0.20).abs() < 1e-12, "{slower}");
    }

    #[test]
    fn a_five_percent_change_reads_past_the_floor() {
        let slower = report(&[1.05, 1.05, 1.05]).change().expect("past 4%");
        assert!((slower - 0.05).abs() < 1e-12, "{slower}");
    }

    #[test]
    fn a_run_wider_than_the_floor_states_its_own_spread() {
        // A 20% fall whose pairs span 30% is no reading.
        let wide = report(&[0.70, 0.80, 0.91]);
        assert!((wide.margin() - 0.30).abs() < 1e-12, "{}", wide.margin());
        assert_eq!(wide.change(), None);
    }

    #[test]
    fn the_line_names_level_count_range_margin_source_verdict_and_cpu() {
        assert_eq!(
            report(&[0.80, 0.81, 0.80]).to_string(),
            "bench speed pair: mothergod -3 head/base decode time 0.8000, median of 3 pairs, \
             range 0.8000 to 0.8100, margin 4.0% (PAIR_NOISE_FLOOR): \
             head decode time -20.0% on A"
        );
        let wide = PairReport::new(
            None,
            Level::Extreme,
            vec![
                Pair {
                    base: 2.0,
                    head: 2.0,
                },
                Pair {
                    base: 1.0,
                    head: 1.5,
                },
            ],
        )
        .expect("two pairs");
        assert_eq!(
            wide.to_string(),
            "bench speed pair: mothergod -4 head/base decode time 1.2500, median of 2 pairs, \
             range 1.0000 to 1.5000, margin 50.0% (this run's spread): \
             no reading (inside the margin) on unknown CPU"
        );
    }
}
