//! Charter #1922's literal coder class (b),
//! [`mothergod::literal::bit_mix::BitMix`], priced by
//! [`crate::literal_pairing`] against the default level's literal model,
//! [`Literal::walk_logit_sse`], on the parse's literal stream
//! (`research/JOURNAL.md` S2-A159). Both sides are ideal cost.
//!
//! [`rate_vs_champion`] is the class's rate driver: it times both walks
//! over the train cases' literal streams in one process and states its own
//! margin, so a rate try is kept on a reading a review re-runs
//! (`research/JOURNAL.md` S2-A161). S2-A160's speed reading came from a
//! scratch clock that left with its session.
//!
//! The same driver reads lanes' rate, candidate (d) of the 2026-11-07
//! direction on #1922 ([`Pairing::Lanes`]): one [`BitMix::walk`] over a
//! stream against several decoded in lockstep, each over its own segment
//! of it, so the ratio says whether independent walks overlap in the core
//! where one walk is a serial chain (`research/JOURNAL.md` S2-A192 left it
//! unread).

use crate::baseline;
use crate::cm_path::cost_bits;
use crate::literal_pairing::{self, PairingReport, literal_replay};
use crate::reference::cpu_model;
use crate::speed::{self, Kernel, median_of_sorted};
use mothergod::coder::binary::{BinaryDecoder, BinaryEncoder, PROBABILITY_BITS};
use mothergod::coder::{Decoder, Encoder};
use mothergod::literal::bit_mix::BitMix;
use mothergod::literal::{Context, Literal, SurpriseLogisticMix};
use std::fmt::{self, Write as _};
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::time::Instant;

/// The champion's pricer: [`Literal::walk_logit_sse`] under a fresh
/// [`SurpriseLogisticMix`], the walk every non-transposed `Lz` frame's
/// literals take.
pub fn champion() -> impl FnMut(&mut Literal, Context, u8) -> f64 {
    let mut mixer = SurpriseLogisticMix::new();
    move |model: &mut Literal, context, byte| {
        let symbol = usize::from(byte);
        let mut bits = 0.0;
        model.walk_logit_sse(context, &mut mixer, |mid, p| {
            let bit = symbol >= mid;
            bits += cost_bits(bit, p);
            bit
        });
        bits
    }
}

/// The candidate's pricer: a fresh [`BitMix`], ignoring the [`Literal`]
/// [`literal_pairing::literal_replay`] hands it. Each node's probability
/// is priced as the walk computes it, in [`PROBABILITY_BITS`] fixed point,
/// exact in `f64`.
pub fn candidate() -> impl FnMut(&mut Literal, Context, u8) -> f64 {
    let mut model = BitMix::new();
    move |_: &mut Literal, context, byte| {
        let symbol = usize::from(byte);
        let mut bits = 0.0;
        model.walk(context, |mid, p| {
            let bit = symbol >= mid;
            bits += cost_bits(bit, f64::from(p) / f64::from(1u32 << PROBABILITY_BITS));
            bit
        });
        bits
    }
}

/// The recorded experiment: [`candidate`] against [`champion`] over the
/// eleven train cases and both sealed kinds.
#[must_use]
pub fn train_and_sealed_delta_bpb() -> PairingReport {
    literal_pairing::train_and_sealed_delta_bpb(champion, candidate)
}

/// One case's literal stream in coding order, each literal's context and
/// byte, recorded once from the parse so a timed walk pays for no parse.
#[must_use]
pub fn literal_stream(data: &[u8]) -> Vec<(Context, u8)> {
    let mut stream = Vec::new();
    literal_replay(data, |_: &mut Literal, context, byte| {
        stream.push((context, byte));
        0.0
    });
    stream
}

/// A binary range coder as a class codes its walk through it: the
/// encoding side outside the rate driver's timer, the decoding side
/// inside it.
trait BitCoder {
    /// The probability that a bit is `1`, as the coder takes it.
    type Probability: Copy;
    /// The encoding side, fresh at a stream's start.
    type Encoder: Default;
    /// The decoding side over one coded stream.
    type Decoder<'a>;

    /// Codes `bit` at `p`.
    fn encode_bit(encoder: &mut Self::Encoder, bit: bool, p: Self::Probability);

    /// The coded stream.
    fn finish(encoder: Self::Encoder) -> Vec<u8>;

    /// A decoder primed on `coded`.
    fn decoder(coded: &[u8]) -> Self::Decoder<'_>;

    /// The bit [`Self::encode_bit`] coded at `p`.
    fn decode_bit(decoder: &mut Self::Decoder<'_>, p: Self::Probability) -> bool;
}

/// The frame's coder, [`Encoder`] and [`Decoder`]: a division a bit and
/// a bit-at-a-time refill.
struct RangeCoder;

impl BitCoder for RangeCoder {
    type Probability = f64;
    type Encoder = Encoder;
    type Decoder<'a> = Decoder<'a>;

    fn encode_bit(encoder: &mut Encoder, bit: bool, p: f64) {
        encoder.encode_bit(bit, p);
    }

    fn finish(encoder: Encoder) -> Vec<u8> {
        encoder.finish()
    }

    fn decoder(coded: &[u8]) -> Decoder<'_> {
        Decoder::new(coded)
    }

    fn decode_bit(decoder: &mut Decoder<'_>, p: f64) -> bool {
        decoder.decode_bit(p)
    }
}

/// Class (b)'s coder, [`BinaryEncoder`] and [`BinaryDecoder`]: a
/// multiply a bit, a byte-at-a-time refill, and an integer probability
/// (`research/JOURNAL.md` S2-A173).
struct BinaryCoder;

impl BitCoder for BinaryCoder {
    type Probability = u32;
    type Encoder = BinaryEncoder;
    type Decoder<'a> = BinaryDecoder<'a>;

    fn encode_bit(encoder: &mut BinaryEncoder, bit: bool, p: u32) {
        encoder.encode(bit, p);
    }

    fn finish(encoder: BinaryEncoder) -> Vec<u8> {
        encoder.finish()
    }

    fn decoder(coded: &[u8]) -> BinaryDecoder<'_> {
        BinaryDecoder::new(coded)
    }

    fn decode_bit(decoder: &mut BinaryDecoder<'_>, p: u32) -> bool {
        decoder.decode(p)
    }
}

/// A literal model as the rate driver times it: built fresh per case, then
/// walked once per literal, each node's bit resolved by `code_bit`, which
/// takes the node's midpoint and the probability that its bit is `1`, in
/// its coder's [`BitCoder::Probability`].
trait RateWalk {
    /// The coder the model's class decodes its bits through.
    type Coder: BitCoder;

    /// A fresh model, as a stream's first literal finds it.
    fn fresh() -> Self;

    /// One byte's walk under `context`; returns the landed byte.
    fn walk_byte(
        &mut self,
        context: Context,
        code_bit: impl FnMut(usize, <Self::Coder as BitCoder>::Probability) -> bool,
    ) -> u8;
}

/// [`champion`]'s walk without its pricing.
struct ChampionWalk {
    model: Literal,
    mixer: SurpriseLogisticMix,
}

impl RateWalk for ChampionWalk {
    type Coder = RangeCoder;

    fn fresh() -> Self {
        Self {
            model: Literal::new(),
            mixer: SurpriseLogisticMix::new(),
        }
    }

    fn walk_byte(&mut self, context: Context, code_bit: impl FnMut(usize, f64) -> bool) -> u8 {
        self.model
            .walk_logit_sse(context, &mut self.mixer, code_bit)
    }
}

impl RateWalk for BitMix {
    type Coder = BinaryCoder;

    fn fresh() -> Self {
        Self::new()
    }

    fn walk_byte(&mut self, context: Context, code_bit: impl FnMut(usize, u32) -> bool) -> u8 {
        self.walk(context, code_bit)
    }
}

/// `stream`'s bytes coded by `M`'s coder under `M`'s probabilities from a
/// fresh model, as a frame codes its literals, for [`walk_seconds`] to
/// decode.
fn encode_stream<M: RateWalk>(stream: &[(Context, u8)]) -> Vec<u8> {
    let mut model = M::fresh();
    let mut encoder = <M::Coder as BitCoder>::Encoder::default();
    for &(context, byte) in stream {
        let symbol = usize::from(byte);
        model.walk_byte(context, |mid, p| {
            let bit = symbol >= mid;
            M::Coder::encode_bit(&mut encoder, bit, p);
            bit
        });
    }
    M::Coder::finish(encoder)
}

/// `stream` cut into `lanes` contiguous segments of equal length, the last
/// shorter by the remainder; fewer when `stream` holds fewer literals than
/// `lanes`, and none when it is empty.
fn segments(stream: &[(Context, u8)], lanes: NonZeroUsize) -> Vec<&[(Context, u8)]> {
    stream
        .chunks(stream.len().div_ceil(lanes.get()).max(1))
        .collect()
}

/// Whether `models`, each walking its own segment's contexts with every
/// bit from its own decoder, land every byte of every segment: the decode
/// [`walk_seconds`] times. Lanes step in lockstep, each lane's next byte
/// in lane order, then the next byte of each; a segment that ends drops
/// out. One segment is the serial walk.
fn lands_lockstep<M: RateWalk>(
    models: &mut [M],
    decoders: &mut [<M::Coder as BitCoder>::Decoder<'_>],
    segments: &[&[(Context, u8)]],
) -> bool {
    let steps = segments.iter().map(|segment| segment.len()).max();
    let mut landed = true;
    for step in 0..steps.unwrap_or(0) {
        for ((model, decoder), segment) in models.iter_mut().zip(decoders.iter_mut()).zip(segments)
        {
            if let Some(&(context, byte)) = segment.get(step) {
                landed &= model.walk_byte(context, |_, p| M::Coder::decode_bit(decoder, p)) == byte;
            }
        }
    }
    landed
}

/// `M`'s walk time over `streams` cut into `lanes` [`segments`] each,
/// every segment coded and decoded from its own fresh model and coder,
/// each stream best of [`speed::REPEATS`], summed:
/// [`speed::decode_seconds`]'s shape. Models and decoders are built
/// outside the timer, because the champion's construction fills tables a
/// decoder builds once per frame, not per byte.
///
/// Each node's bit is [`Decoder::decode_bit`]'s over the stream
/// [`encode_stream`] coded under `M`, so the clock times the walk with the
/// range decoder's per-bit work, on a decoder's chain: the bit waits on the
/// probability through the coder's compare, and the next node's slots wait
/// on the bit. A bit read from the literal's own byte let the core overlap
/// neighbouring nodes (`research/JOURNAL.md` S2-A166), and S2-A166's `xor`
/// on the probability kept the chain without the coder's work (S2-A172).
/// Lanes keep each chain and only add chains that do not wait on each
/// other.
///
/// # Panics
///
/// Panics if a walk lands a byte other than the stream's, so no time is
/// reported for a walk that did not decode the stream.
fn walk_seconds<M: RateWalk>(streams: &[Vec<(Context, u8)>], lanes: NonZeroUsize) -> f64 {
    let mut seconds = 0.0;
    for stream in streams {
        let segments = segments(stream, lanes);
        let coded: Vec<Vec<u8>> = segments
            .iter()
            .map(|segment| encode_stream::<M>(segment))
            .collect();
        let mut best = f64::MAX;
        for _ in 0..speed::REPEATS {
            let mut models: Vec<M> = segments.iter().map(|_| M::fresh()).collect();
            let mut decoders: Vec<_> = coded
                .iter()
                .map(|coded| M::Coder::decoder(black_box(coded)))
                .collect();
            let start = Instant::now();
            let landed = lands_lockstep(&mut models, &mut decoders, black_box(&segments));
            best = best.min(start.elapsed().as_secs_f64());
            assert!(landed, "a timed walk must land every literal it decodes");
        }
        seconds += best;
    }
    seconds
}

/// One lane: the serial walk.
const SERIAL: NonZeroUsize = NonZeroUsize::MIN;

/// A [`Pairing::Lanes`] count: at least two, because one lane is the
/// serial walk the lanes are timed against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaneCount(NonZeroUsize);

impl LaneCount {
    /// `lanes` as a count, `None` below two.
    #[must_use]
    pub fn new(lanes: usize) -> Option<Self> {
        NonZeroUsize::new(lanes)
            .filter(|lanes| *lanes > SERIAL)
            .map(Self)
    }

    /// The count.
    #[must_use]
    pub fn get(self) -> usize {
        self.0.get()
    }
}

/// The two walks a [`RateReport`] times over the same literal streams,
/// its champion and its candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pairing {
    /// [`Literal::walk_logit_sse`] against [`BitMix::walk`], each over the
    /// whole stream: class (b)'s rate against the six-expert model.
    SixExpert,
    /// One [`BitMix::walk`] over the whole stream against as many as the
    /// count in lockstep, each over its own contiguous segment of the
    /// stream, equal in length but the last, from its own fresh model and
    /// coder: lanes' rate.
    Lanes(LaneCount),
}

impl Pairing {
    /// The first line of a [`RateReport::record`] of this pairing.
    fn header(self) -> String {
        match self {
            Self::SixExpert => RECORD_HEADER.to_string(),
            Self::Lanes(lanes) => format!("{RECORD_HEADER}, {} {LANES_HEADER_SUFFIX}", lanes.get()),
        }
    }

    /// The pairing whose [`Self::header`] is `line`.
    fn from_header(line: &str) -> Option<Self> {
        let rest = line.strip_prefix(RECORD_HEADER)?;
        if rest.is_empty() {
            return Some(Self::SixExpert);
        }
        let lanes = rest
            .strip_prefix(", ")?
            .strip_suffix(LANES_HEADER_SUFFIX)?
            .strip_suffix(' ')?;
        lanes.parse().ok().and_then(LaneCount::new).map(Self::Lanes)
    }

    /// One round: the champion's seconds over `streams`, then the
    /// candidate's.
    fn round(self, streams: &[Vec<(Context, u8)>]) -> RateRound {
        match self {
            Self::SixExpert => RateRound {
                champion: walk_seconds::<ChampionWalk>(streams, SERIAL),
                candidate: walk_seconds::<BitMix>(streams, SERIAL),
            },
            Self::Lanes(lanes) => RateRound {
                champion: walk_seconds::<BitMix>(streams, SERIAL),
                candidate: walk_seconds::<BitMix>(streams, lanes.0),
            },
        }
    }
}

impl fmt::Display for Pairing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SixExpert => write!(f, "six-expert walk against BitMix"),
            Self::Lanes(lanes) => write!(f, "one BitMix walk against {} in lockstep", lanes.get()),
        }
    }
}

/// Rounds [`rate_vs_champion`] alternates. Odd, so each median is a reading.
const ROUNDS: NonZeroUsize = NonZeroUsize::new(5).expect("nonzero");

/// The least margin a [`RateReport`] states: how far [`RateReport::ratio`]
/// moved across same-code readings on one CPU model, largest over smallest
/// less one, a spread one run's rounds cannot see. Its largest part, 7.4%
/// on a Xeon 6975P-C, came from a build that moved code layout and nothing
/// either walk runs, while that call's rounds agreed with each other
/// (`research/JOURNAL.md` S2-A161). A try changes layout as that build
/// did, so a fall inside this floor is no reading. It is a lower bound:
/// the largest of two layout perturbations, one per model, and a third may
/// move further.
pub const RATE_NOISE_FLOOR: f64 = 0.08;

/// The margin a reading whose own rounds disagree by `spread` states: that
/// spread, never under [`RATE_NOISE_FLOOR`], which no single run can see.
pub(crate) fn floored_margin(spread: f64) -> f64 {
    spread.max(RATE_NOISE_FLOOR)
}

/// One round of [`rate_over`]: each walk of its [`Pairing`] summed over
/// the streams, the champion's read first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RateRound {
    /// The champion walk's seconds.
    pub champion: f64,
    /// The candidate walk's seconds.
    pub candidate: f64,
}

impl RateRound {
    /// The candidate's seconds over the champion's.
    #[must_use]
    pub fn ratio(&self) -> f64 {
        self.candidate / self.champion
    }
}

/// The rate driver's reading: both walks' time over the same literal
/// streams, in alternating rounds, beside one calibration run, on the CPU
/// model it names.
///
/// The keep rule reads [`Self::ratio`], the candidate's time over the
/// champion's in the same round: both walk the same contexts on the same
/// core moments apart, so the clock and the machine's load cancel, where
/// the calibration kernel spans up to a third within one model (issue
/// #1184). The CPU model does not cancel: the two walks stress the core
/// differently, so the ratio moves with the microarchitecture, and two
/// readings compare only on one model (`research/JOURNAL.md` S2-A161).
/// Code layout and memory placement do not cancel either, fixed within a
/// process and drawn afresh by each build and run: [`RATE_NOISE_FLOOR`]
/// prices them.
#[derive(Debug, Clone, PartialEq)]
pub struct RateReport {
    /// The two walks the rounds timed.
    pub pairing: Pairing,
    /// [`cpu_model`] where the rounds ran; `None` when unreadable, and an
    /// unread model matches no other.
    pub cpu: Option<String>,
    /// Literal bytes per walk, every stream's summed.
    pub literal_bytes: usize,
    /// [`speed::calibration_seconds`], read once before the rounds.
    pub calibration_seconds: f64,
    /// At least one round, in the order they ran.
    pub rounds: Vec<RateRound>,
}

impl RateReport {
    /// Every round's [`RateRound::ratio`], ascending.
    fn sorted_ratios(&self) -> Vec<f64> {
        let mut ratios: Vec<f64> = self.rounds.iter().map(RateRound::ratio).collect();
        ratios.sort_by(f64::total_cmp);
        ratios
    }

    /// The median round's candidate-over-champion time: below 1, the
    /// candidate walks faster.
    #[must_use]
    pub fn ratio(&self) -> f64 {
        median_of_sorted(&self.sorted_ratios())
    }

    /// The spread of the rounds' ratios, largest over smallest less one,
    /// [`speed::CpuSpread::range`]'s convention: how far this run's own
    /// readings disagree.
    #[must_use]
    pub fn spread(&self) -> f64 {
        speed::spread_of_sorted(&self.sorted_ratios())
    }

    /// The margin this reading states: its [`Self::spread`], never under
    /// [`RATE_NOISE_FLOOR`], which no single run can see.
    #[must_use]
    pub fn margin(&self) -> f64 {
        floored_margin(self.spread())
    }

    /// Whether this reading's ratio falls below `before`'s by more than
    /// the larger of the two margins: a rate try's decode-cost reading,
    /// `before` read on the champion's build and `self` on the try's.
    /// `None` unless both name the same CPU model, because a ratio moves
    /// between models by more than any margin (`research/JOURNAL.md`
    /// S2-A161), so a cross-model verdict would be the CPU's, not the
    /// try's; and `None` unless both time the same [`Pairing`], whose
    /// ratios measure different things.
    #[must_use]
    pub fn falls_past_margin(&self, before: &Self) -> Option<bool> {
        let same_cpu = self.cpu.is_some() && self.cpu == before.cpu;
        let comparable = same_cpu && self.pairing == before.pairing;
        let margin = self.margin().max(before.margin());
        comparable.then(|| self.ratio() < before.ratio() * (1.0 - margin))
    }

    /// A walk's median seconds in [`Kernel::Walk`] steps per literal byte,
    /// the unit the charter prices decode cost in (`research/JOURNAL.md`
    /// S2-A141).
    fn cost(&self, walk: fn(&RateRound) -> f64) -> f64 {
        let mut seconds: Vec<f64> = self.rounds.iter().map(walk).collect();
        seconds.sort_by(f64::total_cmp);
        speed::decode_cost(
            Kernel::Walk,
            median_of_sorted(&seconds),
            self.literal_bytes,
            self.calibration_seconds,
        )
    }

    /// The champion walk's median cost, calibration steps per literal
    /// byte.
    #[must_use]
    pub fn champion_cost(&self) -> f64 {
        self.cost(|round| round.champion)
    }

    /// The candidate walk's median cost, calibration steps per literal
    /// byte.
    #[must_use]
    pub fn candidate_cost(&self) -> f64 {
        self.cost(|round| round.candidate)
    }

    /// This reading as text [`Self::from_record`] reads back to an equal
    /// report, so a champion's reading taken in one build is a file the
    /// try's build compares against: a header naming the range-decoded
    /// walks and their [`Pairing`], then one line per field in a fixed order, the CPU line absent
    /// when the model was unread. Seconds print in `f64`'s shortest
    /// round-trip form, so no digit is lost. A CPU model holds no line
    /// break, because [`cpu_model`] reads one trimmed line.
    #[must_use]
    pub fn record(&self) -> String {
        let mut text = format!("{}\n", self.pairing.header());
        let mut line = |args: fmt::Arguments<'_>| {
            writeln!(text, "{args}").expect("writing to a String never fails");
        };
        if let Some(cpu) = &self.cpu {
            line(format_args!("cpu {cpu}"));
        }
        line(format_args!("literal_bytes {}", self.literal_bytes));
        line(format_args!(
            "calibration_seconds {}",
            self.calibration_seconds
        ));
        for round in &self.rounds {
            line(format_args!("round {} {}", round.champion, round.candidate));
        }
        text
    }

    /// The report [`Self::record`] wrote as `text`.
    ///
    /// # Errors
    ///
    /// Names the first line out of the record's order or format, a time
    /// that is not finite and above zero, because a ratio of it is no
    /// reading, and a record of no round, which has no median.
    pub fn from_record(text: &str) -> Result<Self, String> {
        let lines: Vec<&str> = text.lines().collect();
        let pairing = lines
            .first()
            .and_then(|line| Pairing::from_header(line))
            .ok_or_else(|| {
                format!(
                    "line 1: expected `{RECORD_HEADER}`, or it then `, <n> {LANES_HEADER_SUFFIX}` for n of 2 or more"
                )
            })?;
        let mut at = 1;
        let cpu = lines
            .get(at)
            .and_then(|line| line.strip_prefix("cpu "))
            .map(|cpu| {
                at += 1;
                cpu.to_string()
            });
        let bytes = record_field(&lines, &mut at, "literal_bytes")?;
        let literal_bytes = bytes
            .parse()
            .map_err(|err| format!("line {at}: literal_bytes `{bytes}`: {err}"))?;
        let seconds = record_field(&lines, &mut at, "calibration_seconds")?;
        let calibration_seconds = seconds_of(at, seconds)?;
        let mut rounds = Vec::new();
        while at < lines.len() {
            let pair = record_field(&lines, &mut at, "round")?;
            let (champion, candidate) = pair
                .split_once(' ')
                .ok_or_else(|| format!("line {at}: expected `round <champion> <candidate>`"))?;
            rounds.push(RateRound {
                champion: seconds_of(at, champion)?,
                candidate: seconds_of(at, candidate)?,
            });
        }
        if rounds.is_empty() {
            return Err("holds no `round` line".to_string());
        }
        Ok(Self {
            pairing,
            cpu,
            literal_bytes,
            calibration_seconds,
            rounds,
        })
    }
}

/// [`RateReport::record`]'s first line, which names the file a reading
/// and the walks it timed: each node's bit decoded by a range coder, the
/// one its class codes through ([`RateWalk::Coder`]). A reading whose bits
/// came another way times other work, so its file is refused rather than
/// compared (`research/JOURNAL.md` S2-A172). Which coder a class takes is
/// the candidate's side of a try, like its walk, so a change of it keeps
/// the header.
const RECORD_HEADER: &str = "bit_mix rate record, range-decoded walks";

/// The end of a [`Pairing::Lanes`] record's first line, after
/// [`RECORD_HEADER`] and the lane count: the class and pairing are part of
/// the file's name, so a lanes reading is never compared with a
/// six-expert one.
const LANES_HEADER_SUFFIX: &str = "lanes in lockstep against one walk";

/// The value of `lines[*at]`, which must read `<key> <value>`, advancing
/// `at` past it, so an error's `line {at}` is the line it names.
fn record_field<'a>(lines: &[&'a str], at: &mut usize, key: &str) -> Result<&'a str, String> {
    let line = lines
        .get(*at)
        .ok_or_else(|| format!("ends before its `{key}` line"))?;
    *at += 1;
    line.strip_prefix(key)
        .and_then(|rest| rest.strip_prefix(' '))
        .ok_or_else(|| format!("line {at}: expected `{key} <value>`, found `{line}`"))
}

/// `value`, from record line `line`, as seconds a ratio can divide by.
fn seconds_of(line: usize, value: &str) -> Result<f64, String> {
    match value.parse::<f64>() {
        Ok(seconds) if seconds.is_finite() && seconds > 0.0 => Ok(seconds),
        _ => Err(format!(
            "line {line}: `{value}` is no finite time above zero"
        )),
    }
}

impl fmt::Display for RateReport {
    #[allow(
        clippy::cast_precision_loss,
        reason = "a literal byte count stays far below 2^53"
    )]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let bytes = self.literal_bytes as f64;
        writeln!(
            f,
            "bit_mix rate, {}, on {}: {} literal bytes, ns per literal byte",
            self.pairing,
            self.cpu.as_deref().unwrap_or("unknown CPU"),
            self.literal_bytes
        )?;
        for round in &self.rounds {
            writeln!(
                f,
                "  champion {:.1}  candidate {:.1}  ratio {:.4}",
                round.champion / bytes * 1e9,
                round.candidate / bytes * 1e9,
                round.ratio()
            )?;
        }
        write!(
            f,
            "ratio {:.4}, spread {:.1}%, margin {:.1}%; calibration steps per literal byte: champion {:.2}, candidate {:.2}",
            self.ratio(),
            self.spread() * 100.0,
            self.margin() * 100.0,
            self.champion_cost(),
            self.candidate_cost()
        )
    }
}

/// [`RateReport`] of `pairing` over `streams`: one calibration, then
/// `rounds` rounds, each timing the champion's walk and then the
/// candidate's.
#[must_use]
pub fn rate_over(
    streams: &[Vec<(Context, u8)>],
    pairing: Pairing,
    rounds: NonZeroUsize,
) -> RateReport {
    let calibration_seconds = speed::calibration_seconds();
    let rounds = (0..rounds.get()).map(|_| pairing.round(streams)).collect();
    RateReport {
        pairing,
        cpu: cpu_model(),
        literal_bytes: streams.iter().map(Vec::len).sum(),
        calibration_seconds,
        rounds,
    }
}

/// The class's rate driver: [`rate_over`] the eleven train cases' literal
/// streams in five rounds, `pairing`'s two walks. Read it in a release
/// build, once on the champion's build and once on the try's, on one CPU
/// model, and keep the try when [`RateReport::falls_past_margin`] answers
/// `Some(true)`. The `bit_mix_rate` binary is that procedure: `measure >
/// <file>` on the champion's build, `verdict <file>` on the try's.
#[must_use]
pub fn rate_vs_champion(pairing: Pairing) -> RateReport {
    let streams: Vec<_> = baseline::cases()
        .iter()
        .map(|case| literal_stream(&case.data))
        .collect();
    rate_over(&streams, pairing, ROUNDS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::literal_pairing::case_delta_bpb;

    /// A text whose parse leaves literals: words recombined, so the
    /// parse copies some and codes the rest.
    fn text() -> Vec<u8> {
        let words = ["mother", "god", "literal", "coder", "class", "bit", "mix"];
        (0..2_000)
            .flat_map(|i: usize| {
                let word = words[(i * 7 + i / 3) % words.len()];
                word.bytes().chain(std::iter::once(b' '))
            })
            .collect()
    }

    #[test]
    fn each_pricer_charges_every_literal_a_positive_cost_under_twelve_bits_a_node() {
        let data = text();
        for (name, bits) in [
            ("champion", literal_replay(&data, champion())),
            ("candidate", literal_replay(&data, candidate())),
        ] {
            let (literals, total) = bits;
            assert!(!literals.is_empty(), "{name}: the parse left no literal");
            #[allow(clippy::cast_precision_loss, reason = "a test buffer's literal count")]
            let ceiling = 8.0 * 12.0 * literals.len() as f64;
            assert!(
                total > 0.0 && total < ceiling,
                "{name}: {total} bits for {} literals",
                literals.len()
            );
        }
    }

    #[test]
    fn the_candidate_prices_differently_from_the_champion() {
        let delta = case_delta_bpb(&text(), champion(), candidate());
        assert!(delta.is_finite() && delta != 0.0, "delta {delta}");
    }

    /// The recorded stream is the replay's: its bytes are the parse's
    /// literals, and the champion priced over its contexts from a fresh
    /// model charges exactly what [`literal_replay`] charges.
    #[test]
    #[allow(
        clippy::float_cmp,
        reason = "the same pricer over the same contexts from the same fresh state sums the same floats in the same order"
    )]
    fn a_literal_stream_is_the_replay_s_contexts_and_bytes_in_coding_order() {
        let data = text();
        let (literals, replay_bits) = literal_replay(&data, champion());

        let stream = literal_stream(&data);

        let bytes: Vec<u8> = stream.iter().map(|&(_, byte)| byte).collect();
        assert_eq!(bytes, literals);
        let mut model = Literal::new();
        let mut price = champion();
        let stream_bits: f64 = stream
            .iter()
            .map(|&(context, byte)| price(&mut model, context, byte))
            .sum();
        assert_eq!(stream_bits, replay_bits);
    }

    /// A model that codes every node at even odds and lands one above the
    /// byte its bits name.
    struct OffByOne;

    impl RateWalk for OffByOne {
        type Coder = RangeCoder;

        fn fresh() -> Self {
            Self
        }

        fn walk_byte(&mut self, _: Context, mut code_bit: impl FnMut(usize, f64) -> bool) -> u8 {
            let mut lo = 0;
            for width in [128, 64, 32, 16, 8, 4, 2, 1] {
                if code_bit(lo + width, 0.5) {
                    lo += width;
                }
            }
            u8::try_from(lo)
                .expect("eight halvings of 256 stay under it")
                .wrapping_add(1)
        }
    }

    /// Each walk decodes the stream coded under its own probabilities and
    /// lands other bytes from the other walk's, so its bits are the
    /// decoder's and not the literal's own.
    #[test]
    fn a_walk_lands_the_stream_its_own_model_coded_and_not_the_other_s() {
        let stream = literal_stream(&text());
        let champion = encode_stream::<ChampionWalk>(&stream);
        let candidate = encode_stream::<BitMix>(&stream);

        let by_champion = |coded| {
            lands_lockstep(
                &mut [ChampionWalk::fresh()],
                &mut [RangeCoder::decoder(coded)],
                &[&stream],
            )
        };
        let by_candidate = |coded| {
            lands_lockstep(
                &mut [BitMix::fresh()],
                &mut [BinaryCoder::decoder(coded)],
                &[&stream],
            )
        };

        assert!(by_champion(&champion));
        assert!(by_candidate(&candidate));
        assert!(!by_champion(&candidate));
        assert!(!by_candidate(&champion));
    }

    /// The pricer is ideal cost and never sees a coder, so a coder that
    /// wasted range would hide from every train delta: class (b)'s coder
    /// codes the walk's stream within a tenth of a percent of the frame's
    /// coder at the same probabilities, plus four bytes for its longer
    /// flush. The stream is 20,000 literals of 64 printable values drawn
    /// unevenly, about 15 KB coded, so the tenth is some 15 bytes: a parse
    /// of [`text`] leaves too few literals for a fraction to read.
    #[test]
    fn the_class_coder_codes_the_walk_within_a_tenth_of_a_percent_of_the_frame_coder() {
        let mut state = 0x9E37_79B9_u32;
        let mut context = Context::default();
        let stream: Vec<(Context, u8)> = (0..20_000)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                let byte =
                    b' ' + u8::try_from((state % 64) * (state >> 26) / 64).expect("under 64");
                let literal = (context, byte);
                context = context.after_literal(byte);
                literal
            })
            .collect();
        let class = encode_stream::<BitMix>(&stream).len();
        let mut model = BitMix::new();
        let mut encoder = Encoder::new();
        for &(context, byte) in &stream {
            let symbol = usize::from(byte);
            model.walk(context, |mid, p| {
                let bit = symbol >= mid;
                encoder.encode_bit(bit, f64::from(p) / f64::from(1u32 << PROBABILITY_BITS));
                bit
            });
        }
        let frame = encoder.finish().len();
        assert!(
            class * 1_000 <= frame * 1_001 + 4_000,
            "class coder {class} bytes, frame coder {frame}"
        );
    }

    #[test]
    #[should_panic(expected = "a timed walk must land every literal it decodes")]
    fn a_walk_that_lands_another_byte_reports_no_time() {
        let _ = walk_seconds::<OffByOne>(&[literal_stream(&text())], SERIAL);
    }

    #[test]
    fn segments_cut_a_stream_in_order_into_at_most_the_lane_count() {
        let stream = literal_stream(&text());
        for lanes in [1, 2, 3, 4, 8] {
            let lanes = NonZeroUsize::new(lanes).expect("nonzero");
            let cut = segments(&stream, lanes);
            assert_eq!(cut.len(), lanes.get().min(stream.len()));
            assert_eq!(cut.concat(), stream);
            let first = cut[0].len();
            assert!(cut.iter().all(|segment| segment.len() <= first));
            assert!(
                cut[..cut.len() - 1]
                    .iter()
                    .all(|segment| segment.len() == first)
            );
        }
        let short = &stream[..3];
        assert_eq!(
            segments(short, NonZeroUsize::new(8).expect("nonzero")).len(),
            3
        );
        assert_eq!(
            segments(&[], NonZeroUsize::new(4).expect("nonzero")).len(),
            0
        );
    }

    /// Each lane decodes its own segment's coding from its own fresh
    /// model: lanes in lockstep land every literal, and the same codings
    /// handed to the lanes in another order land other bytes.
    #[test]
    fn lanes_in_lockstep_land_each_segment_from_its_own_coding() {
        let stream = literal_stream(&text());
        let cut = segments(&stream, NonZeroUsize::new(3).expect("nonzero"));
        let coded: Vec<Vec<u8>> = cut
            .iter()
            .map(|segment| encode_stream::<BitMix>(segment))
            .collect();
        let lands = |order: [usize; 3]| {
            let mut models = [BitMix::fresh(), BitMix::fresh(), BitMix::fresh()];
            let mut decoders = order.map(|lane| BinaryCoder::decoder(&coded[lane]));
            lands_lockstep(&mut models, &mut decoders, &cut)
        };

        assert!(lands([0, 1, 2]));
        assert!(!lands([1, 2, 0]));
    }

    #[test]
    fn a_lane_count_is_two_or_more() {
        assert_eq!(LaneCount::new(0), None);
        assert_eq!(LaneCount::new(1), None);
        assert_eq!(LaneCount::new(2).map(LaneCount::get), Some(2));
        assert_eq!(LaneCount::new(64).map(LaneCount::get), Some(64));
    }

    #[test]
    fn both_walks_land_every_literal_and_a_report_holds_every_round() {
        let streams = [literal_stream(&text()), literal_stream(b"mother god")];
        let rounds = NonZeroUsize::new(2).expect("nonzero");

        let lanes = Pairing::Lanes(LaneCount::new(4).expect("two or more"));

        for pairing in [Pairing::SixExpert, lanes] {
            let report = rate_over(&streams, pairing, rounds);

            assert_eq!(report.pairing, pairing);
            assert_eq!(report.literal_bytes, streams[0].len() + streams[1].len());
            assert_eq!(report.rounds.len(), 2);
            assert!(report.calibration_seconds > 0.0);
            for round in &report.rounds {
                assert!(round.champion > 0.0 && round.candidate > 0.0, "{round:?}");
            }
            assert!(report.ratio().is_finite() && report.ratio() > 0.0);
        }
    }

    /// A report on one named CPU model, of 1,000 literal bytes, a
    /// calibration of one microsecond a step, and rounds of a champion at
    /// one second against `candidates`.
    fn report(candidates: &[f64]) -> RateReport {
        RateReport {
            pairing: Pairing::SixExpert,
            cpu: Some("Xeon 6975P-C".to_string()),
            literal_bytes: 1_000,
            calibration_seconds: 4.0,
            rounds: candidates
                .iter()
                .map(|&candidate| RateRound {
                    champion: 1.0,
                    candidate,
                })
                .collect(),
        }
    }

    #[test]
    fn the_ratio_is_the_median_round_and_the_margin_its_spread_above_the_floor() {
        let reading = report(&[0.31, 0.29, 0.30]);
        assert!((reading.ratio() - 0.30).abs() < 1e-12);
        let spread = 0.31 / 0.29 - 1.0;
        assert!((reading.spread() - spread).abs() < 1e-12);
        assert!(spread < RATE_NOISE_FLOOR);
        assert!((reading.margin() - RATE_NOISE_FLOOR).abs() < 1e-12);
        let even = report(&[0.2, 0.4]);
        assert!((even.ratio() - 0.3).abs() < 1e-12, "{}", even.ratio());
        assert!((even.spread() - 1.0).abs() < 1e-12, "{}", even.spread());
        assert!((even.margin() - 1.0).abs() < 1e-12, "{}", even.margin());
    }

    #[test]
    fn a_try_is_faster_only_past_the_wider_of_both_margins() {
        let before = report(&[0.31, 0.29, 0.30]);
        assert_eq!(
            report(&[0.25, 0.26, 0.255]).falls_past_margin(&before),
            Some(true)
        );
        assert_eq!(
            report(&[0.29, 0.29, 0.29]).falls_past_margin(&before),
            Some(false),
            "faster, but inside before's margin"
        );
        assert_eq!(
            report(&[0.35, 0.35, 0.35]).falls_past_margin(&before),
            Some(false)
        );
        let steady = report(&[0.30, 0.30, 0.30]);
        assert_eq!(
            report(&[0.25, 0.25, 0.25]).falls_past_margin(&steady),
            Some(true)
        );
        assert_eq!(
            report(&[0.20, 0.25, 0.28]).falls_past_margin(&steady),
            Some(false),
            "faster, but inside the try's own margin"
        );
    }

    #[test]
    fn a_fall_inside_the_noise_floor_is_kept_by_neither_spread() {
        let steady = report(&[0.30, 0.30, 0.30]);
        assert_eq!(
            report(&[0.28, 0.28, 0.28]).falls_past_margin(&steady),
            Some(false),
            "6.7% faster with no spread on either side"
        );
        assert_eq!(
            report(&[0.27, 0.27, 0.27]).falls_past_margin(&steady),
            Some(true)
        );
    }

    /// The reviewer's EPYC 7763 read about 21% above the Xeon 6975P-C on
    /// the same code (`research/JOURNAL.md` S2-A161), so a fall that
    /// clears every margin is still no verdict across models.
    #[test]
    fn readings_on_two_cpu_models_or_an_unread_one_give_no_verdict() {
        let before = report(&[0.30, 0.30, 0.30]);
        let mut other_model = report(&[0.20, 0.20, 0.20]);
        other_model.cpu = Some("AMD EPYC 7763 64-Core Processor".to_string());
        assert_eq!(other_model.falls_past_margin(&before), None);
        assert_eq!(before.falls_past_margin(&other_model), None);

        let mut unread = report(&[0.20, 0.20, 0.20]);
        unread.cpu = None;
        let mut unread_before = before.clone();
        unread_before.cpu = None;
        assert_eq!(unread.falls_past_margin(&unread_before), None);
        assert_eq!(unread.falls_past_margin(&before), None);
    }

    #[test]
    fn readings_of_two_pairings_give_no_verdict() {
        let before = report(&[0.30, 0.30, 0.30]);
        let mut lanes = report(&[0.20, 0.20, 0.20]);
        lanes.pairing = Pairing::Lanes(LaneCount::new(2).expect("two or more"));
        let mut more_lanes = lanes.clone();
        more_lanes.pairing = Pairing::Lanes(LaneCount::new(4).expect("two or more"));

        assert_eq!(lanes.falls_past_margin(&before), None);
        assert_eq!(more_lanes.falls_past_margin(&lanes), None);
        assert_eq!(lanes.falls_past_margin(&lanes.clone()), Some(false));
    }

    #[test]
    fn a_cost_is_calibration_steps_per_literal_byte_at_the_median_round() {
        // One second over 1,000 bytes is 1 ms a byte; a step is 1 us.
        let reading = report(&[0.5, 0.25, 0.75]);
        assert!((reading.champion_cost() - 1_000.0).abs() < 1e-9);
        assert!((reading.candidate_cost() - 500.0).abs() < 1e-9);
    }

    #[test]
    fn a_record_reads_back_to_the_report_it_was_written_from() {
        // Seconds with no short decimal form, so a lossy print would show.
        let mut reading = report(&[0.1 + 0.2, 1.0 / 3.0, 2e-9]);
        reading.calibration_seconds = std::f64::consts::PI;
        assert_eq!(
            RateReport::from_record(&reading.record()),
            Ok(reading.clone())
        );

        reading.cpu = None;
        let record = reading.record();
        assert!(!record.contains("cpu"), "{record}");
        assert_eq!(RateReport::from_record(&record), Ok(reading.clone()));

        reading.pairing = Pairing::Lanes(LaneCount::new(4).expect("two or more"));
        assert_eq!(RateReport::from_record(&reading.record()), Ok(reading));
    }

    #[test]
    fn a_record_prints_one_line_per_field_in_order() {
        assert_eq!(
            report(&[0.5, 0.25]).record(),
            "bit_mix rate record, range-decoded walks\ncpu Xeon 6975P-C\nliteral_bytes 1000\n\
             calibration_seconds 4\nround 1 0.5\nround 1 0.25\n"
        );
        let mut lanes = report(&[0.5]);
        lanes.pairing = Pairing::Lanes(LaneCount::new(4).expect("two or more"));
        assert!(
            lanes.record().starts_with(
                "bit_mix rate record, range-decoded walks, 4 lanes in lockstep against one walk\n\
                 cpu "
            ),
            "{}",
            lanes.record()
        );
    }

    /// Every way a record can fail names the line, so a hand-edited or
    /// truncated champion file is refused rather than read as a reading.
    #[test]
    fn a_record_out_of_order_or_format_or_without_a_round_is_refused() {
        const HEADER_ERROR: &str = "line 1: expected `bit_mix rate record, range-decoded walks`, \
             or it then `, <n> lanes in lockstep against one walk` for n of 2 or more";
        let good = report(&[0.5, 0.25]).record();
        let lanes_header = |lanes: &str| {
            good.replace(
                RECORD_HEADER,
                &format!("{RECORD_HEADER}, {lanes} lanes in lockstep against one walk"),
            )
        };
        for (text, error) in [
            (lanes_header("1"), HEADER_ERROR),
            (lanes_header("0"), HEADER_ERROR),
            (lanes_header("two"), HEADER_ERROR),
            (
                good.replace(RECORD_HEADER, &format!("{RECORD_HEADER}, 4 lanes")),
                HEADER_ERROR,
            ),
            (String::new(), HEADER_ERROR),
            (
                good.replace(RECORD_HEADER, "bit_mix rate record"),
                HEADER_ERROR,
            ),
            (good.replace(RECORD_HEADER, "{\"cases\": {}}"), HEADER_ERROR),
            (
                "bit_mix rate record, range-decoded walks\ncpu Xeon 6975P-C\n".to_string(),
                "ends before its `literal_bytes` line",
            ),
            (
                good.replace("literal_bytes 1000", "literal_bytes -1"),
                "line 3: literal_bytes `-1`: invalid digit found in string",
            ),
            (
                good.replace("round 1 0.5\nround 1 0.25\n", ""),
                "holds no `round` line",
            ),
            (
                good.replace("round 1 0.25", "round 1"),
                "line 6: expected `round <champion> <candidate>`",
            ),
            (
                format!("{good}ratio 0.5\n"),
                "line 7: expected `round <value>`, found `ratio 0.5`",
            ),
            (
                good.replace("calibration_seconds 4", "calibration_seconds 0"),
                "line 4: `0` is no finite time above zero",
            ),
            (
                good.replace("round 1 0.5", "round NaN 0.5"),
                "line 5: `NaN` is no finite time above zero",
            ),
            (
                good.replace("round 1 0.25", "round 1 inf"),
                "line 6: `inf` is no finite time above zero",
            ),
        ] {
            assert_eq!(
                RateReport::from_record(&text),
                Err(error.to_string()),
                "{text}"
            );
        }
    }

    #[test]
    fn a_report_prints_every_round_then_the_reading() {
        assert_eq!(
            report(&[0.5, 0.25]).to_string(),
            "bit_mix rate, six-expert walk against BitMix, on Xeon 6975P-C: 1000 literal bytes, ns per literal byte\n  \
             champion 1000000.0  candidate 500000.0  ratio 0.5000\n  \
             champion 1000000.0  candidate 250000.0  ratio 0.2500\n\
             ratio 0.3750, spread 100.0%, margin 100.0%; calibration steps per literal byte: \
             champion 1000.00, candidate 375.00"
        );
    }
}
