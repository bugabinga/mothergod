//! The decode stage table of issue #1930: where the default level's decode
//! second goes, per stage, from `perf` samples of a release build with line
//! tables (journal S2-R43, charter #1922 question 1), and per token class,
//! over the tokens `mothergod::codec::byte_classes` counts in the frames.
//!
//! Pure over the text `perf script -F ip,sym,dso,period --inline` prints
//! for a `perf record -g` run: no process, no file, so the parser and the
//! classifier build and test under the default features. The
//! `decode_profile` binary runs the processes and prints [`format_table`].
//!
//! A sample is attributed by its leaf's inline chain, the frames `perf`
//! expands at the sampled instruction, innermost first: the first frame a
//! [`RULES`] entry matches decides the stage, but for the binary coder's
//! `decode`, which both the literal walk and the token decisions call
//! (ADR-0088): a [`TOKEN_DECISION`] frame later in the same chain moves
//! its sample to [`Stage::TokenModel`]. Inlining is why the chain and
//! not the symbol: `upper_half_masses` and the walk both compile into
//! `decode_logit_sse`, and `ln` runs inside both `logistic_mix_node` and
//! `Logit::position`, so the symbol alone cannot tell them apart. Callers
//! beyond the leaf are not read: a release build omits frame pointers, so
//! `-g`'s chain past the leaf is unreliable, and a libm function an SSE
//! function calls out of line counts as [`Stage::Libm`], not as SSE
//! (S2-R43 split those by hand).
//!
//! [`Vectorized`] reads the same [`RULES`] over another input: the
//! optimized LLVM IR of the build, where each loop the compiler vectorized
//! is attributed by its latch's inline chain, the per-stage proof of a
//! layout that charter #1922 asks for (ADR-0053).

use mothergod::codec::ByteClasses;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

/// One row of the stage table, in the order the table prints; `Ord`
/// follows the declaration, which is [`Stage::ALL`]'s order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// The literal model's SSE per node: locating the bin pair, reading it,
    /// nudging it.
    Sse,
    /// The literal model's six-expert logistic mix per node.
    Mix,
    /// Each expert's bank mass over a bit-tree node's upper half.
    UpperMasses,
    /// The bit-tree walk: squash, gradients, and the loop around the SSE
    /// call.
    Walk,
    /// The literal bit of either range decoder: the dividing one
    /// (`-4`'s path) and the binary one (`-3`'s literals since version 23).
    BitDecode,
    /// The literal model's remaining work: `exp`, `pow2`, bank update.
    LiteralRest,
    /// The float functions of `compiler_builtins`, inline or called.
    Libm,
    /// Token flags, lengths, slots and buckets, the binary decisions they
    /// code through, and the token loop.
    TokenModel,
    /// `decode_offset`, and every raw bit: a distance's below its bucket
    /// and a length's below its tree (ADR-0087).
    OffsetBits,
    /// The match copy and the literal context's catch-up after it.
    Copy,
    /// The C library: `memcpy` and the output writes.
    Libc,
    /// Kernel time: syscalls and page faults.
    Kernel,
    /// Everything no rule names: inverse filter, frames, checksum.
    Rest,
}

impl Stage {
    /// Every stage, in the order the table prints.
    pub const ALL: [Stage; 13] = [
        Stage::Sse,
        Stage::Mix,
        Stage::UpperMasses,
        Stage::Walk,
        Stage::BitDecode,
        Stage::LiteralRest,
        Stage::Libm,
        Stage::TokenModel,
        Stage::OffsetBits,
        Stage::Copy,
        Stage::Libc,
        Stage::Kernel,
        Stage::Rest,
    ];

    /// The part of the decoder the stage belongs to, the label's prefix.
    #[must_use]
    pub const fn area(self) -> &'static str {
        match self {
            Stage::Sse
            | Stage::Mix
            | Stage::UpperMasses
            | Stage::Walk
            | Stage::BitDecode
            | Stage::LiteralRest => "literal",
            Stage::Libm => "libm",
            Stage::TokenModel | Stage::OffsetBits => "token",
            Stage::Copy => "copy",
            Stage::Libc => "libc",
            Stage::Kernel => "kernel",
            Stage::Rest => "rest",
        }
    }

    /// The table's row label: the area and the functions [`RULES`] maps to
    /// the stage, so a label never names a function the rules do not.
    #[must_use]
    pub fn label(self) -> String {
        let functions: Vec<String> = RULES
            .iter()
            .filter(|(_, stage)| *stage == self)
            .map(|(path, _)| format!("`{}`", path.join("::")))
            .collect();
        if functions.is_empty() {
            self.area().to_string()
        } else {
            format!("{}: {}", self.area(), functions.join(", "))
        }
    }

    /// The token class [`format_classes`] charges the stage's time to, or
    /// `None` for a stage that serves both. S2-R43's split, which the
    /// charter's figures compare against: the literal stages and
    /// [`Stage::Libm`], whose only callers in a `-3` decode are the literal
    /// walk's `round` and `fma`, are literal time; the token stages and the
    /// copy are copy time, the flag every literal also decodes included.
    /// Unlike S2-R43, [`Stage::Libc`] is in neither: since #1972 it is the
    /// output writes of both classes, where S2-R43's also held the literal
    /// walk's table `memset` (S2-A157).
    #[must_use]
    pub const fn class(self) -> Option<TokenClass> {
        match self {
            Stage::Sse
            | Stage::Mix
            | Stage::UpperMasses
            | Stage::Walk
            | Stage::BitDecode
            | Stage::LiteralRest
            | Stage::Libm => Some(TokenClass::Literal),
            Stage::TokenModel | Stage::OffsetBits | Stage::Copy => Some(TokenClass::Copy),
            Stage::Libc | Stage::Kernel | Stage::Rest => None,
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// The two kinds of token a `Method::Lz` frame codes, one row each of
/// [`format_classes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenClass {
    /// A literal token, one byte.
    Literal,
    /// A match or rep token, the bytes it copies.
    Copy,
}

/// Function paths and the stage each one decides, matched against a
/// frame's path suffix (see [`segments`]). Every path but a
/// [`Stage::Libm`] one names a function in `src/`, one segment where the
/// name is defined once, two where it is not (`Decisions::decode`); a test
/// holds that, so a renamed function fails CI instead of moving its time
/// to [`Stage::Rest`].
///
/// The SSE rules name each function the literal path enters `src/sse.rs`
/// through, because inlining decides which one a chain shows: after #1970
/// `Logit::position` is out of line and `locate` is in no chain (#1973).
/// Functions only those call (`interpolate`, `learn`, `split_position`)
/// need no rule: a chain prints every inlined level, so a ruled caller
/// sits between them and any frame of another stage.
pub const RULES: &[(&[&str], Stage)] = &[
    (&["locate"], Stage::Sse),
    (&["Logit", "position"], Stage::Sse),
    (&["refine_then_update"], Stage::Sse),
    (&["logistic_mix_node"], Stage::Mix),
    (&["upper_half_masses"], Stage::UpperMasses),
    (&["walk_nodes"], Stage::Walk),
    (&["walk_logit_sse"], Stage::Walk),
    // The default level's literal path since version 23 (ADR-0085): the
    // class (b) walk and the division-free coder it reads its bits from.
    (&["BitMix", "walk"], Stage::Walk),
    (&["BinaryDecoder", "decode"], Stage::BitDecode),
    (&["decode_bit"], Stage::BitDecode),
    (&["exp"], Stage::LiteralRest),
    (&["pow2"], Stage::LiteralRest),
    (&["expert_estimates"], Stage::LiteralRest),
    (&["Literal", "update"], Stage::LiteralRest),
    (&["decode_logit_sse"], Stage::LiteralRest),
    (&["floor"], Stage::Libm),
    (&["round"], Stage::Libm),
    (&["fma"], Stage::Libm),
    (&["Decisions", "decode"], Stage::TokenModel),
    (&["decode_unary"], Stage::TokenModel),
    (&["decode_tree"], Stage::TokenModel),
    (&["decode_length"], Stage::TokenModel),
    (&["decode_tokens"], Stage::TokenModel),
    (&["BitReader", "read"], Stage::OffsetBits),
    (&["decode_offset"], Stage::OffsetBits),
    (&["StreamingSink", "copy"], Stage::Copy),
    (&["copy_back"], Stage::Copy),
    (&["after_copy"], Stage::Copy),
];

/// The frame that marks a [`Stage::BitDecode`] sample as a token decision's:
/// `Decisions::decode` is the only caller of the binary coder's `decode`
/// outside the literal walk, so a chain that reaches it is a token bit, and
/// every other [`Stage::BitDecode`] chain is a literal's.
const TOKEN_DECISION: &[&str] = &["Decisions", "decode"];

/// Lowest address of the x86-64 kernel half: a leaf at or above it is
/// kernel code, which `perf` cannot name under `kptr_restrict`.
const KERNEL_START: u64 = 0xffff_8000_0000_0000;

/// `name` with generic arguments removed and qualified paths unwrapped,
/// split into its path segments: `<a::Table<a::Logit>>::locate` is
/// `[a, Table, locate]`, `<a::Sink<T> as a::DecodeSink>::copy` is
/// `[a, Sink, copy]`, and `update<a::Logit>` is `[update]`.
///
/// A `<` after an identifier, `}` or `::` opens generic arguments, skipped
/// to their matching `>`; any other `<` opens a qualified path, whose
/// `as <trait>` part is skipped.
#[must_use]
pub fn segments(name: &str) -> Vec<String> {
    let mut path = String::with_capacity(name.len());
    // Depth inside skipped generic arguments.
    let mut generic = 0usize;
    // Open qualified-path brackets, and whether their `as <trait>` part is
    // being skipped.
    let mut qualified = 0usize;
    let mut trait_part = false;
    let mut prev = None;
    for c in name.chars() {
        if generic > 0 {
            match c {
                '<' => generic += 1,
                // `->` inside a fn-pointer argument closes nothing.
                '>' if prev != Some('-') => generic -= 1,
                _ => {}
            }
        } else if c == '<' {
            if prev.is_some_and(|p: char| p.is_alphanumeric() || matches!(p, '_' | '}' | ':')) {
                generic = 1;
            } else {
                qualified += 1;
            }
        } else if c == '>' && qualified > 0 {
            qualified -= 1;
            trait_part = false;
        } else if !trait_part {
            path.push(c);
            if let Some(stripped) = path.strip_suffix(" as ") {
                path.truncate(stripped.len());
                trait_part = true;
            }
        }
        prev = Some(c);
    }
    path.split("::")
        .filter(|segment| !segment.is_empty())
        .map(str::to_string)
        .collect()
}

/// The stage the first [`RULES`] path decides for a frame named `name`,
/// or `None` where no rule matches it.
#[must_use]
pub fn rule_stage(name: &str) -> Option<Stage> {
    let path = segments(name);
    RULES
        .iter()
        .find(|(rule, _)| ends_with_rule(&path, rule))
        .map(|(_, stage)| *stage)
}

/// Whether `path` ends in every segment of `rule`.
fn ends_with_rule(path: &[String], rule: &[&str]) -> bool {
    path.len() >= rule.len()
        && path
            .iter()
            .rev()
            .zip(rule.iter().rev())
            .all(|(a, b)| a == b)
}

/// One frame line of `perf script` output.
#[derive(Debug, PartialEq, Eq)]
struct Frame<'a> {
    ip: u64,
    name: &'a str,
    /// The object the frame's code lives in; `None` on an inlined frame,
    /// whose object is the next non-inlined frame's.
    dso: Option<&'a str>,
}

/// Parses `<ip> <name> (inlined)` or `<ip> <name> (<dso>)`.
fn parse_frame(line: &str) -> Option<Frame<'_>> {
    let (ip, rest) = line.trim().split_once(' ')?;
    let ip = u64::from_str_radix(ip, 16).ok()?;
    if let Some(name) = rest.strip_suffix(" (inlined)") {
        return Some(Frame {
            ip,
            name,
            dso: None,
        });
    }
    let (name, dso) = rest.strip_suffix(')')?.rsplit_once(" (")?;
    Some(Frame {
        ip,
        name,
        dso: Some(dso),
    })
}

/// The stage of one leaf frame, before the rules: kernel code by address,
/// the C library by its object.
fn object_stage(frame: &Frame<'_>) -> Option<Stage> {
    if frame.ip >= KERNEL_START {
        return Some(Stage::Kernel);
    }
    let object = frame.dso?.rsplit('/').next()?;
    object.starts_with("libc.so").then_some(Stage::Libc)
}

/// One sample of `perf script` output while its lines are read.
struct Block {
    /// The sample's period.
    period: u64,
    /// The sampled address, the first frame's; every frame of the leaf's
    /// inline chain carries it.
    leaf: Option<u64>,
    /// The stage the first matching frame decided, or [`Stage::TokenModel`]
    /// where that was the binary coder's `decode` under a
    /// [`TOKEN_DECISION`] frame.
    stage: Option<Stage>,
    /// Whether a frame of another address, a caller, has been read.
    past_leaf: bool,
}

/// Sampled time per [`Stage`], summed over any number of `perf script`
/// outputs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Sample periods per stage, indexed by [`Stage::ALL`]'s order; a
    /// `task-clock` period is nanoseconds of CPU time.
    pub periods: [u64; Stage::ALL.len()],
    /// Samples read.
    pub samples: u64,
}

impl Tally {
    /// Adds every sample of `script`, the output of `perf script -F
    /// ip,sym,dso,period --inline` on a `perf record -g` run: blocks
    /// separated by blank lines, each a period line and then frame lines,
    /// the leaf's inline chain first.
    ///
    /// # Errors
    ///
    /// The 1-based line number and text of the first line that is neither
    /// a period where a block starts nor a frame after it, so a change in
    /// `perf`'s format fails loudly instead of counting nothing.
    pub fn add(&mut self, script: &str) -> Result<(), String> {
        let mut block: Option<Block> = None;
        for (number, line) in script.lines().enumerate() {
            let bad = || format!("perf script line {}: {line:?}", number + 1);
            if line.trim().is_empty() {
                self.close(block.take());
                continue;
            }
            let Some(open) = block.as_mut() else {
                let period = line.trim().parse().map_err(|_| bad())?;
                block = Some(Block {
                    period,
                    leaf: None,
                    stage: None,
                    past_leaf: false,
                });
                continue;
            };
            let frame = parse_frame(line).ok_or_else(bad)?;
            if *open.leaf.get_or_insert(frame.ip) != frame.ip {
                open.past_leaf = true;
            }
            if open.past_leaf {
                continue;
            }
            match open.stage {
                None => open.stage = rule_stage(frame.name).or_else(|| object_stage(&frame)),
                Some(Stage::BitDecode) if ends_with_rule(&segments(frame.name), TOKEN_DECISION) => {
                    open.stage = Some(Stage::TokenModel);
                }
                Some(_) => {}
            }
        }
        self.close(block);
        Ok(())
    }

    fn close(&mut self, block: Option<Block>) {
        if let Some(block) = block {
            self.periods[block.stage.unwrap_or(Stage::Rest).index()] += block.period;
            self.samples += 1;
        }
    }

    /// Every stage's period, summed.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.periods.iter().sum()
    }
}

/// Nanoseconds as seconds.
#[allow(
    clippy::cast_precision_loss,
    reason = "a profile's nanoseconds stay far below 2^53"
)]
fn seconds(nanos: u64) -> f64 {
    nanos as f64 / 1e9
}

/// `tally` as a markdown table: one row per [`Stage`] in [`Stage::ALL`]'s
/// order, every row printed even at zero so two runs line up, then the
/// total. Share is of the sampled time; seconds are CPU seconds, a
/// `task-clock` period being nanoseconds.
#[must_use]
pub fn format_table(tally: &Tally) -> String {
    let total = tally.total();
    let mut out = String::from("| stage | share | s |\n|---|---|---|\n");
    for stage in Stage::ALL {
        let period = tally.periods[stage.index()];
        let share = if total == 0 {
            0.0
        } else {
            seconds(period) / seconds(total) * 100.0
        };
        writeln!(
            out,
            "| {} | {share:.1}% | {:.2} |",
            stage.label(),
            seconds(period)
        )
        .expect("writing to a String never fails");
    }
    writeln!(out, "| total | 100.0% | {:.2} |", seconds(total))
        .expect("writing to a String never fails");
    out
}

/// `tally`'s time per [`TokenClass`] over the tokens `classes` counted, as
/// a markdown table: each class's stages by [`Stage::class`], its bytes
/// and tokens, and nanoseconds per byte and per token, `-` where a class
/// has none. Closing lines name the time charged to neither class, the
/// bytes no token wrote, and the literal flags the copy row's time holds.
#[must_use]
pub fn format_classes(tally: &Tally, classes: &ByteClasses) -> String {
    let charged = |class: Option<TokenClass>| -> u64 {
        Stage::ALL
            .iter()
            .filter(|stage| stage.class() == class)
            .map(|stage| tally.periods[stage.index()])
            .sum()
    };
    let per = |nanos: u64, count: u64| match count {
        0 => "-".to_string(),
        #[allow(
            clippy::cast_precision_loss,
            reason = "a profile's nanoseconds and counts stay far below 2^53"
        )]
        n => format!("{:.1}", nanos as f64 / n as f64),
    };
    let mut out = String::from(
        "| class | bytes | tokens | s | ns per byte | ns per token |\n|---|---|---|---|---|---|\n",
    );
    for (class, name, bytes, tokens) in [
        (
            TokenClass::Literal,
            "literal",
            classes.literals,
            classes.literals,
        ),
        (TokenClass::Copy, "copy", classes.copied, classes.copies),
    ] {
        let nanos = charged(Some(class));
        writeln!(
            out,
            "| {name} | {bytes} | {tokens} | {:.2} | {} | {} |",
            seconds(nanos),
            per(nanos, bytes),
            per(nanos, tokens)
        )
        .expect("writing to a String never fails");
    }
    writeln!(
        out,
        "\nNeither class: {:.2} s of libc, kernel and rest. Bytes in frames with no tokens: {}.",
        seconds(charged(None)),
        classes.untokened
    )
    .expect("writing to a String never fails");
    // The line below is true only while the stage that decodes every
    // token's flag is charged to the copy row; moving it breaks the build
    // here rather than leaving the line false.
    const {
        assert!(matches!(Stage::TokenModel.class(), Some(TokenClass::Copy)));
    }
    writeln!(
        out,
        "The copy row's time includes the token flag each of the {} literals decodes, \
         so its ns per token is not a per-copy price.",
        classes.literals
    )
    .expect("writing to a String never fails");
    out
}

/// The node LLVM's loop vectorizer adds to the loop ID of each loop it
/// emits, the vector body and the scalar remainder alike.
const VECTORIZED_MARK: &str = "!{!\"llvm.loop.isvectorized\", i32 1}";

/// The numbered metadata of one IR module: for `!7 = distinct
/// !DILocation(...)`, 7 and the node's text from `!DILocation`.
struct Metadata<'a>(HashMap<u32, &'a str>);

impl<'a> Metadata<'a> {
    fn parse(ir: &'a str) -> Self {
        Self(
            ir.lines()
                .filter_map(|line| {
                    let (id, node) = line.strip_prefix('!')?.split_once(" = ")?;
                    // Named metadata, `!llvm.ident = ...`, fails the parse.
                    let id = id.parse().ok()?;
                    Some((id, node.strip_prefix("distinct ").unwrap_or(node)))
                })
                .collect(),
        )
    }

    fn node(&self, id: u32) -> Result<&'a str, String> {
        self.0
            .get(&id)
            .copied()
            .ok_or_else(|| format!("IR metadata !{id} is referenced and never defined"))
    }

    /// The node `key` refers to in node `id`, as its id.
    fn follow(&self, id: u32, key: &str) -> Result<u32, String> {
        let node = self.node(id)?;
        field(node, key)
            .and_then(reference)
            .ok_or_else(|| format!("IR metadata !{id} has no `{key}` reference: {node}"))
    }

    /// The source file of scope `id`, as its `DIFile` names it.
    fn file(&self, scope: u32) -> Result<&'a str, String> {
        let id = self.follow(scope, "file")?;
        let node = self.node(id)?;
        field(node, "filename").ok_or_else(|| format!("IR metadata !{id} has no filename: {node}"))
    }
}

/// The value of `key` in a specialized metadata node such as
/// `!DILocation(line: 3, scope: !7)`: a quoted string without its quotes,
/// else the text up to the next `,` or `)`. The key must start the node's
/// field list or follow a space, so `name` never matches `linkageName`.
fn field<'a>(node: &'a str, key: &str) -> Option<&'a str> {
    let mut start = 0;
    while let Some(found) = node[start..].find(key) {
        let at = start + found;
        start = at + key.len();
        if !matches!(node[..at].chars().next_back(), Some('(' | ' ')) {
            continue;
        }
        let Some(value) = node[start..].strip_prefix(": ") else {
            continue;
        };
        // LLVM escapes a quote inside a string as `\22`, so the next quote
        // closes it.
        return Some(match value.strip_prefix('"') {
            Some(quoted) => quoted.split_once('"').map_or(quoted, |(text, _)| text),
            None => value.split([',', ')']).next().unwrap_or(value),
        });
    }
    None
}

/// `!12` as 12.
fn reference(value: &str) -> Option<u32> {
    value.strip_prefix('!')?.parse().ok()
}

/// The metadata id an instruction attaches under `pattern`, such as
/// `, !dbg !`.
fn attachment(line: &str, pattern: &str) -> Option<u32> {
    let (_, rest) = line.split_once(pattern)?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// The symbol a `define` line defines: `@name(` or `@"name"(`.
fn defined_symbol(line: &str) -> Option<&str> {
    let (_, rest) = line.split_once('@')?;
    Some(rest.split('(').next()?.trim_matches('"'))
}

/// Every symbol of `ir` worth demangling: each subprogram's `linkageName`
/// and each defined function's name, the names [`Vectorized::add`] reads.
#[must_use]
pub fn symbols(ir: &str) -> BTreeSet<&str> {
    ir.lines()
        .filter_map(|line| match line.strip_prefix("define ") {
            Some(_) => defined_symbol(line),
            None if line.starts_with('!') => field(line, "linkageName"),
            None => None,
        })
        .collect()
}

/// Vectorized loops per [`Stage`], read from optimized LLVM IR built with
/// line tables, summed over any number of modules (issue #1930).
///
/// A loop is a latch, the branch an `!llvm.loop` ID is attached to, and it
/// is vectorized when that ID lists `llvm.loop.isvectorized`. The latch's
/// `!dbg` location and its `inlinedAt` chain, innermost first, decide the
/// stage through [`RULES`], the way [`Tally`] walks a sample's inline
/// frames. Counting per `define` instead would lose every function
/// inlined into another, whose IR keeps no `define` for it. A loop the
/// compiler did not vectorize carries no mark, often no ID at all, so no
/// row counts loops that stayed scalar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vectorized {
    /// Distinct vectorized loops by stage and the latch's line, the
    /// innermost of its chain in `src/` (`src/lib.rs:812`) or the
    /// innermost of all where none is, with how many loops share the key.
    /// Distinct by location: LLVM uniques a `DILocation`, and a vector
    /// body and its scalar remainder share one latch location, so the two
    /// count once where the mark alone would count them twice.
    pub loops: BTreeMap<(Stage, String), u64>,
    /// The demangled function of each vectorized latch with no `!dbg`,
    /// which no stage can claim.
    pub unattributed: Vec<String>,
}

impl Vectorized {
    /// Adds the vectorized loops of one IR module, its symbols resolved
    /// through `demangled` (a symbol absent from it is read as written).
    ///
    /// # Errors
    ///
    /// A metadata node a latch's chain references and the module does not
    /// define, or a node lacking a field the chain needs, so IR outside
    /// the shape this reads fails loudly instead of counting nothing.
    pub fn add(&mut self, ir: &str, demangled: &HashMap<String, String>) -> Result<(), String> {
        let metadata = Metadata::parse(ir);
        let marks: HashSet<u32> = metadata
            .0
            .iter()
            .filter(|(_, node)| **node == VECTORIZED_MARK)
            .map(|(id, _)| *id)
            .collect();
        let name = |symbol: &str| {
            demangled
                .get(symbol)
                .map_or_else(|| symbol.to_string(), String::clone)
        };
        let mut seen = HashSet::new();
        let mut function = None;
        for line in ir.lines() {
            if line.starts_with("define ") {
                function = defined_symbol(line);
                continue;
            }
            let Some(id) = attachment(line, ", !llvm.loop !") else {
                continue;
            };
            let node = metadata.node(id)?;
            let marked = node
                .strip_prefix("!{")
                .and_then(|list| list.strip_suffix('}'))
                .is_some_and(|list| {
                    list.split(", ")
                        .filter_map(reference)
                        .any(|item| marks.contains(&item))
                });
            if !marked {
                continue;
            }
            match attachment(line, ", !dbg !") {
                Some(location) if seen.insert(location) => {
                    let key = classify(&metadata, location, demangled)?;
                    *self.loops.entry(key).or_default() += 1;
                }
                Some(_) => {}
                None => self
                    .unattributed
                    .push(name(function.unwrap_or("a latch outside any define"))),
            }
        }
        Ok(())
    }
}

/// The stage and line of the loop whose latch sits at `location`.
fn classify(
    metadata: &Metadata<'_>,
    location: u32,
    demangled: &HashMap<String, String>,
) -> Result<(Stage, String), String> {
    let mut stage = None;
    let mut innermost = None;
    let mut in_src = None;
    let mut next = Some(location);
    while let Some(id) = next {
        let node = metadata.node(id)?;
        let line =
            field(node, "line").ok_or_else(|| format!("IR metadata !{id} has no line: {node}"))?;
        let scope = metadata.follow(id, "scope")?;
        let file = metadata.file(scope)?;
        let mut subprogram = scope;
        while !metadata.node(subprogram)?.starts_with("!DISubprogram(") {
            subprogram = metadata.follow(subprogram, "scope")?;
        }
        let sp = metadata.node(subprogram)?;
        let function = field(sp, "linkageName")
            .or_else(|| field(sp, "name"))
            .ok_or_else(|| format!("IR metadata !{subprogram} names no function: {sp}"))?;
        stage =
            stage.or_else(|| rule_stage(demangled.get(function).map_or(function, String::as_str)));
        let here = format!("{file}:{line}");
        if in_src.is_none() && file.starts_with("src/") {
            in_src = Some(here.clone());
        }
        innermost.get_or_insert(here);
        next = field(node, "inlinedAt").and_then(reference);
    }
    let line = in_src
        .or(innermost)
        .expect("the chain holds at least the latch's own location");
    Ok((stage.unwrap_or(Stage::Rest), line))
}

/// `vectorized` as a markdown table: one row per [`Stage`] in
/// [`Stage::ALL`]'s order, like [`format_table`] so the two line up, each
/// with its distinct vectorized loops and their lines (a count after a
/// line two or more loops share), then the total; then the vectorized
/// latches no stage could claim.
#[must_use]
pub fn format_vectorized(vectorized: &Vectorized) -> String {
    let mut out = String::from("| stage | vectorized loops | lines |\n|---|---|---|\n");
    for stage in Stage::ALL {
        let rows: Vec<(&String, u64)> = vectorized
            .loops
            .iter()
            .filter(|((of, _), _)| *of == stage)
            .map(|((_, line), count)| (line, *count))
            .collect();
        let lines: Vec<String> = rows
            .iter()
            .map(|(line, count)| match count {
                1 => (*line).clone(),
                n => format!("{line} ({n})"),
            })
            .collect();
        writeln!(
            out,
            "| {} | {} | {} |",
            stage.label(),
            rows.iter().map(|(_, count)| count).sum::<u64>(),
            lines.join(", ")
        )
        .expect("writing to a String never fails");
    }
    writeln!(
        out,
        "| total | {} | |\n\nVectorized latches with no `!dbg`, by function: {}.",
        vectorized.loops.values().sum::<u64>(),
        if vectorized.unattributed.is_empty() {
            "none".to_string()
        } else {
            vectorized.unattributed.join("; ")
        }
    )
    .expect("writing to a String never fails");
    out
}

#[cfg(test)]
mod tests {
    use super::{
        RULES, Stage, Tally, Vectorized, field, format_classes, format_table, format_vectorized,
        rule_stage, segments, symbols,
    };
    use mothergod::codec::ByteClasses;
    use std::collections::HashMap;

    /// Five samples as `perf script -F ip,sym,dso,period --inline` printed
    /// them for a `perf record -g` decode (perf 7.0.14), binary path cut.
    /// The second's leaf is in the kernel under a libc caller; the third's
    /// chain resolves through `ln` and `stretch` to `locate`.
    const SCRIPT: &str = "   1001001 \n\
\t    5a2aff2aa5e9 upper_half_masses (inlined)\n\
\t    5a2aff2aa5e9 walk_logit_sse<mothergod::literal::{impl#5}::decode_logit_sse::{closure_env#0}> (inlined)\n\
\t    5a2aff2aa5e9 <mothergod::literal::Literal>::decode_logit_sse (mothergod)\n\
\t    74bc05946010 [unknown] ([unknown])\n\
\n\
\n\
   2000000 \n\
\tffffffff90422188 [unknown] ([unknown])\n\
\tffffffff91771443 [unknown] ([unknown])\n\
\t    74bc065a33e6 [unknown] (/usr/lib/x86_64-linux-gnu/libc.so.6)\n\
\n\
   1001001 \n\
\t    5a2aff2b6aff ln (inlined)\n\
\t    5a2aff2b6aff stretch (inlined)\n\
\t    5a2aff2b6aff position (inlined)\n\
\t    5a2aff2b6aff <mothergod::sse::Table<mothergod::sse::Logit>>::locate (mothergod)\n\
\n\
   1001001 \n\
\t    74bc065a33b7 [unknown] (/usr/lib/x86_64-linux-gnu/libc.so.6)\n\
\n\
   1001001 \n\
\t    5a2aff29cf30 {closure#0} (inlined)\n\
\t    5a2aff29cf30 fold<u8, u32, mothergod::crc32::crc32::{closure_env#0}> (inlined)\n\
\t    5a2aff29cf30 crc32 (inlined)\n\
\t    5a2aff29cf30 <mothergod::Frames as core::iter::traits::iterator::Iterator>::next (mothergod)\n\
\t    5a2aff29d000 <mothergod::literal::Literal>::decode_logit_sse (mothergod)\n";

    /// The SSE leaf chains of a `-3` decode after #1970 (perf 7.0.14,
    /// binary path cut, #1973): `Logit::position` out of line, under it
    /// `ln` and `stretch` or `split_position` inlined, and `interpolate`
    /// and `learn` inlined into `refine_then_update`. The last sample is
    /// built, not recorded: `refine_then_update` inlined into the walk,
    /// whose frame must not claim it.
    const SSE_SCRIPT: &str = "   1001001 \n\
\t    5f61f85675e2 ln (inlined)\n\
\t    5f61f85675e2 stretch (inlined)\n\
\t    5f61f85675e2 <mothergod::sse::Logit as mothergod::sse::Spacing>::position (mothergod)\n\
\n\
   1001001 \n\
\t    5f61f8571c90 <mothergod::sse::Logit as mothergod::sse::Spacing>::position (mothergod)\n\
\n\
   1001001 \n\
\t    5f61f8571eb8 split_position (inlined)\n\
\t    5f61f8571eb8 <mothergod::sse::Logit as mothergod::sse::Spacing>::position (mothergod)\n\
\n\
   1001001 \n\
\t    5f61f856f146 interpolate<mothergod::sse::Logit> (inlined)\n\
\t    5f61f856f146 <mothergod::sse::Table<mothergod::sse::Logit>>::refine_then_update::<<mothergod::literal::Literal>::walk_logit_sse<<mothergod::literal::Literal>::decode_logit_sse::{closure#0}>::{closure#2}::{closure#0}> (mothergod)\n\
\n\
   1001001 \n\
\t    5f61f856f18f learn<mothergod::sse::Logit> (inlined)\n\
\t    5f61f856f18f <mothergod::sse::Table<mothergod::sse::Logit>>::refine_then_update::<<mothergod::literal::Literal>::walk_logit_sse<<mothergod::literal::Literal>::decode_logit_sse::{closure#0}>::{closure#2}::{closure#0}> (mothergod)\n\
\n\
   1001001 \n\
\t    5f61f856f100 <mothergod::sse::Table<mothergod::sse::Logit>>::refine_then_update::<<mothergod::literal::Literal>::walk_logit_sse<<mothergod::literal::Literal>::decode_logit_sse::{closure#0}>::{closure#2}::{closure#0}> (mothergod)\n\
\n\
   1001001 \n\
\t    5f61f856e0a0 learn<mothergod::sse::Logit> (inlined)\n\
\t    5f61f856e0a0 refine_then_update<mothergod::sse::Logit, <mothergod::literal::Literal>::walk_logit_sse::{closure#2}::{closure_env#0}> (inlined)\n\
\t    5f61f856e0a0 {closure#2}<mothergod::literal::{impl#5}::decode_logit_sse::{closure_env#0}> (inlined)\n\
\t    5f61f856e0a0 mothergod::bittree::walk_nodes::<<mothergod::literal::Literal>::walk_logit_sse<<mothergod::literal::Literal>::decode_logit_sse::{closure#0}>::{closure#2}> (mothergod)\n";

    fn period(tally: &Tally, stage: Stage) -> u64 {
        tally.periods[Stage::ALL.iter().position(|s| *s == stage).expect("listed")]
    }

    #[test]
    fn all_lists_every_stage_once_in_index_order() {
        for (i, stage) in Stage::ALL.into_iter().enumerate() {
            assert_eq!(stage.index(), i, "{stage:?}");
        }
    }

    #[test]
    fn segments_drop_generics_and_unwrap_qualified_paths() {
        for (name, want) in [
            (
                "<mothergod::sse::Table<mothergod::sse::Logit>>::locate",
                &["mothergod", "sse", "Table", "locate"][..],
            ),
            (
                "<mothergod::codec::StreamingSink<mothergod::TryBufWriter<mothergod::Counted<&mut dyn core::io::write::Write>>> as mothergod::codec::DecodeSink>::copy",
                &["mothergod", "codec", "StreamingSink", "copy"],
            ),
            ("update<mothergod::sse::Logit>", &["update"]),
            (
                "mothergod::bittree::walk_nodes::<<mothergod::literal::Literal>::walk_logit_sse<<mothergod::literal::Literal>::decode_logit_sse::{closure#0}>::{closure#0}>",
                &["mothergod", "bittree", "walk_nodes"],
            ),
            (
                "{closure#0}<mothergod::literal::{impl#5}::decode_logit_sse::{closure_env#0}>",
                &["{closure#0}"],
            ),
            ("apply<fn(u8) -> u8>", &["apply"]),
            ("[unknown]", &["[unknown]"]),
        ] {
            assert_eq!(segments(name), want, "{name}");
        }
    }

    #[test]
    fn a_rule_matches_a_path_suffix_and_never_a_part_of_a_segment() {
        assert_eq!(
            rule_stage("<mothergod::model::Decisions>::decode"),
            Some(Stage::TokenModel)
        );
        // The coder's inlined `decode` is not `Decisions::decode`.
        assert_eq!(rule_stage("decode"), None);
        // An SSE `update` is not `Literal::update`.
        assert_eq!(rule_stage("update<mothergod::sse::Logit>"), None);
        assert_eq!(
            rule_stage("<mothergod::literal::Literal>::update"),
            Some(Stage::LiteralRest)
        );
        // `position` is defined three times; only `Logit`'s is the
        // literal model's.
        assert_eq!(rule_stage("position"), None);
        assert_eq!(
            rule_stage("<mothergod::sse::Linear as mothergod::sse::Spacing>::position"),
            None
        );
        assert_eq!(rule_stage("exp_unbiased"), None);
        // `c++filt`'s v0 form, read for `Vectorized`: crate hashes in
        // brackets, a trait method qualified by its impl.
        assert_eq!(
            rule_stage(
                "<mothergod[a695cf2a3b6bd424]::sse::Logit as mothergod[a695cf2a3b6bd424]::sse::Spacing>::position"
            ),
            Some(Stage::Sse)
        );
        assert_eq!(
            rule_stage("compiler_builtins::math::libm_math::floor::floor"),
            Some(Stage::Libm)
        );
    }

    #[test]
    fn a_sample_takes_the_first_stage_its_leaf_chain_names() {
        let mut tally = Tally::default();
        tally.add(SCRIPT).expect("well-formed");
        assert_eq!(tally.samples, 5);
        assert_eq!(period(&tally, Stage::UpperMasses), 1_001_001);
        assert_eq!(period(&tally, Stage::Kernel), 2_000_000);
        assert_eq!(period(&tally, Stage::Sse), 1_001_001);
        assert_eq!(period(&tally, Stage::Libc), 1_001_001);
        // The checksum's chain names no rule, and its caller is past the
        // leaf, so `decode_logit_sse` does not claim it.
        assert_eq!(period(&tally, Stage::Rest), 1_001_001);
        assert_eq!(tally.total(), 6_004_004);
    }

    #[test]
    fn every_sse_chain_lands_in_the_sse_row() {
        let mut tally = Tally::default();
        tally.add(SSE_SCRIPT).expect("well-formed");
        assert_eq!(tally.samples, 7);
        assert_eq!(period(&tally, Stage::Sse), tally.total());
    }

    #[test]
    fn tallies_add_across_outputs() {
        let mut tally = Tally::default();
        tally.add(SCRIPT).expect("well-formed");
        tally.add(SCRIPT).expect("well-formed");
        assert_eq!((tally.samples, tally.total()), (10, 12_008_008));
    }

    #[test]
    fn a_line_outside_the_format_is_an_error_naming_it() {
        let mut tally = Tally::default();
        // A frame where a block's period belongs: `-F` lacked `period`.
        assert_eq!(
            tally.add("\t    5a2aff29cf30 crc32 (inlined)\n"),
            Err("perf script line 1: \"\\t    5a2aff29cf30 crc32 (inlined)\"".to_string())
        );
        let err = tally
            .add("   1001001 \n\tnot-hex crc32 (inlined)\n")
            .expect_err("no address");
        assert!(err.starts_with("perf script line 2: "), "{err}");
        let err = tally
            .add("   1001001 \n\t    5a2aff29cf30 crc32\n")
            .expect_err("neither inlined nor an object");
        assert!(err.starts_with("perf script line 2: "), "{err}");
    }

    #[test]
    fn the_wired_literal_path_has_a_stage_for_its_walk_and_its_coder() {
        // Version 23's `-3` literals (ADR-0085): without these rules the
        // class (b) walk and the binary coder's bit fall to `rest` and the
        // table cannot name where the default level's literal time goes.
        assert_eq!(
            rule_stage("<mothergod::literal::bit_mix::BitMix>::walk"),
            Some(Stage::Walk)
        );
        assert_eq!(
            rule_stage("<mothergod::coder::binary::BinaryDecoder>::decode"),
            Some(Stage::BitDecode)
        );
        // The dividing coder's `decode` is not the binary coder's.
        assert_eq!(rule_stage("<mothergod::coder::Decoder>::decode"), None);
    }

    /// Two samples of the binary coder's `decode`, built and not recorded:
    /// a token decision's, whose chain runs through `Decisions::decode`,
    /// and a literal bit's, whose chain runs through the walk.
    const BINARY_DECODE_SCRIPT: &str = "   1001001 \n\
\t    5a2aff2aa5e9 <mothergod::coder::binary::BinaryDecoder>::decode (inlined)\n\
\t    5a2aff2aa5e9 <mothergod::model::Decisions>::decode (inlined)\n\
\t    5a2aff2aa5e9 <mothergod::model::Decisions>::decode_tree (inlined)\n\
\t    5a2aff2aa5e9 mothergod::codec::decode_tokens::<mothergod::codec::VecSink> (mothergod)\n\
\n\
   2002002 \n\
\t    5a2aff2aa6a0 <mothergod::coder::binary::BinaryDecoder>::decode (inlined)\n\
\t    5a2aff2aa6a0 <mothergod::literal::bit_mix::BitMix>::walk::<mothergod::codec::VecSink::literal::{closure#0}> (inlined)\n\
\t    5a2aff2aa6a0 mothergod::codec::decode_tokens::<mothergod::codec::VecSink> (mothergod)\n";

    #[test]
    fn the_binary_coders_decode_is_a_token_decision_only_under_decisions() {
        // Without the chain's second look both samples are `BitDecode`, and
        // the literal row would hold every token bit's time.
        let mut tally = Tally::default();
        tally.add(BINARY_DECODE_SCRIPT).expect("well-formed");
        assert_eq!(tally.samples, 2);
        assert_eq!(period(&tally, Stage::TokenModel), 1_001_001);
        assert_eq!(period(&tally, Stage::BitDecode), 2_002_002);
        assert_eq!(tally.total(), 3_003_003);
    }

    #[test]
    fn table_prints_every_stage_in_order_and_the_total() {
        let mut tally = Tally::default();
        tally.add(SCRIPT).expect("well-formed");
        let table = format_table(&tally);
        let rows: Vec<&str> = table.lines().collect();
        assert_eq!(rows.len(), 2 + Stage::ALL.len() + 1, "{table}");
        assert_eq!(
            rows[2],
            "| literal: `locate`, `Logit::position`, `refine_then_update` | 16.7% | 0.00 |",
            "{table}"
        );
        assert_eq!(rows[4], "| literal: `upper_half_masses` | 16.7% | 0.00 |");
        assert_eq!(rows[13], "| kernel | 33.3% | 0.00 |");
        assert_eq!(rows[15], "| total | 100.0% | 0.01 |");
        // A tally of nothing prints zeros, not a division by zero.
        assert!(format_table(&Tally::default()).contains("| rest | 0.0% | 0.00 |"));
    }

    #[test]
    fn class_table_charges_each_stage_to_its_class_per_byte_and_token() {
        let mut tally = Tally::default();
        for (stage, nanos) in [
            (Stage::Mix, 3_000_000),
            (Stage::Libm, 1_000_000),
            (Stage::TokenModel, 600_000),
            (Stage::OffsetBits, 300_000),
            (Stage::Copy, 100_000),
            (Stage::Libc, 2_000_000),
            (Stage::Rest, 500_000),
        ] {
            tally.periods[Stage::ALL.iter().position(|s| *s == stage).expect("listed")] = nanos;
        }
        let classes = ByteClasses {
            literals: 2_000,
            copies: 50,
            copied: 4_000,
            untokened: 7,
        };
        let table = format_classes(&tally, &classes);
        let rows: Vec<&str> = table.lines().collect();
        assert_eq!(
            rows[2], "| literal | 2000 | 2000 | 0.00 | 2000.0 | 2000.0 |",
            "{table}"
        );
        assert_eq!(
            rows[3], "| copy | 4000 | 50 | 0.00 | 250.0 | 20000.0 |",
            "{table}"
        );
        assert_eq!(
            rows[5],
            "Neither class: 0.00 s of libc, kernel and rest. Bytes in frames with no tokens: 7.",
            "{table}"
        );
        assert_eq!(
            rows[6],
            "The copy row's time includes the token flag each of the 2000 literals decodes, \
             so its ns per token is not a per-copy price.",
            "{table}"
        );
        assert_eq!(rows.len(), 7, "{table}");
        // A class with no tokens prints a dash, not a division by zero.
        let none = format_classes(&tally, &ByteClasses::default());
        assert!(none.contains("| copy | 0 | 0 | 0.00 | - | - |"), "{none}");
    }

    /// A module in the shape `rustc --emit=llvm-ir` prints at one codegen
    /// unit with line tables (rustc 1.100.1), cut to five latches. The
    /// first two are a vector body and its scalar remainder, sharing one
    /// location whose chain runs from `core` through `rescale_bank` into
    /// `Literal::update`, the `src/` line in a lexical block of
    /// `rescale_bank`. The third loop stayed scalar, the fourth latch
    /// lost its `!dbg`, and the fifth sits in an encoder function no rule
    /// names. Symbols are short stand-ins; [`demangled`] maps them.
    const IR: &str = "\
define internal void @_RUPDATE(ptr %self) unnamed_addr !dbg !10 {
vector.body:
  br i1 %c, label %middle.block, label %vector.body, !dbg !20, !llvm.loop !30
scalar:
  br i1 %d, label %exit, label %scalar, !dbg !20, !llvm.loop !33
other:
  br i1 %e, label %exit, label %other, !dbg !21, !llvm.loop !34
lost:
  br i1 %f, label %exit, label %lost, !llvm.loop !35
}
define internal void @\"_RENCODE\"(ptr %data) unnamed_addr !dbg !12 {
start:
  br i1 %g, label %x, label %start, !dbg !22, !llvm.loop !36
}
!llvm.ident = !{!1}
!1 = !{!\"rustc version 1.100.1 (20ddd0171 2026-11-25)\"}
!10 = distinct !DISubprogram(name: \"update\", linkageName: \"_RUPDATE\", scope: !40, file: !50, line: 690, type: !41, scopeLine: 690)
!11 = distinct !DISubprogram(name: \"next<u32>\", linkageName: \"_RNEXT\", scope: !42, file: !51, line: 100, type: !41, scopeLine: 100)
!12 = distinct !DISubprogram(name: \"encode\", linkageName: \"_RENCODE\", scope: !43, file: !50, line: 20, type: !41, scopeLine: 20)
!13 = distinct !DISubprogram(name: \"rescale_bank\", scope: !44, file: !50, line: 800, type: !41, scopeLine: 800)
!20 = !DILocation(line: 1100, column: 12, scope: !11, inlinedAt: !23)
!21 = !DILocation(line: 710, column: 3, scope: !10)
!22 = !DILocation(line: 25, column: 9, scope: !12)
!23 = distinct !DILocation(line: 805, column: 9, scope: !60, inlinedAt: !24)
!24 = distinct !DILocation(line: 700, column: 5, scope: !10)
!30 = distinct !{!30, !31, !32}
!31 = !{!\"llvm.loop.isvectorized\", i32 1}
!32 = !{!\"llvm.loop.unroll.runtime.disable\"}
!33 = distinct !{!33, !32, !31}
!34 = distinct !{!34, !37}
!35 = distinct !{!35, !31}
!36 = distinct !{!36, !31, !32}
!37 = !{!\"llvm.loop.mustprogress\"}
!50 = !DIFile(filename: \"src/lib.rs\", directory: \"/repo\")
!51 = !DIFile(filename: \"library/core/src/slice/iter/macros.rs\", directory: \"/rustc/20ddd0171\")
!60 = distinct !DILexicalBlock(scope: !13, file: !50, line: 803, column: 5)
";

    /// [`IR`]'s symbols as `c++filt` prints Rust v0 names: a crate hash
    /// in brackets, a trait method qualified by its impl.
    fn demangled() -> HashMap<String, String> {
        [
            (
                "_RUPDATE",
                "<mothergod[a695cf2a3b6bd424]::literal::Literal>::update",
            ),
            (
                "_RNEXT",
                "<core[f0e1d2c3b4a59687]::slice::iter::Iter<u32> as core[f0e1d2c3b4a59687]::iter::traits::iterator::Iterator>::next",
            ),
            (
                "_RENCODE",
                "mothergod[a695cf2a3b6bd424]::filters::delta::encode",
            ),
        ]
        .into_iter()
        .map(|(symbol, name)| (symbol.to_string(), name.to_string()))
        .collect()
    }

    #[test]
    fn a_field_is_read_by_its_whole_key() {
        let node = "!DISubprogram(name: \"update\", linkageName: \"_RUPDATE\", scope: !40, scopeLine: 690)";
        assert_eq!(field(node, "name"), Some("update"));
        assert_eq!(field(node, "linkageName"), Some("_RUPDATE"));
        assert_eq!(field(node, "scope"), Some("!40"));
        assert_eq!(field(node, "scopeLine"), Some("690"));
        assert_eq!(field(node, "line"), None);
    }

    #[test]
    fn symbols_lists_linkage_names_and_defined_functions() {
        assert_eq!(
            symbols(IR).into_iter().collect::<Vec<_>>(),
            ["_RENCODE", "_RNEXT", "_RUPDATE"]
        );
    }

    #[test]
    fn a_vectorized_loop_counts_once_at_its_first_ruled_frame_and_src_line() {
        let mut vectorized = Vectorized::default();
        vectorized.add(IR, &demangled()).expect("well-formed");
        // The vector body and its remainder are one loop; the scalar loop
        // is not counted; `core`'s `next` names no rule and `rescale_bank`
        // none either, so `Literal::update` decides, while the line is
        // `rescale_bank`'s, the innermost in `src/`.
        assert_eq!(
            vectorized.loops.into_iter().collect::<Vec<_>>(),
            [
                ((Stage::LiteralRest, "src/lib.rs:805".to_string()), 1),
                ((Stage::Rest, "src/lib.rs:25".to_string()), 1),
            ]
        );
        assert_eq!(
            vectorized.unattributed,
            ["<mothergod[a695cf2a3b6bd424]::literal::Literal>::update"]
        );
    }

    #[test]
    fn modules_add_and_their_locations_stay_distinct() {
        let mut vectorized = Vectorized::default();
        vectorized.add(IR, &demangled()).expect("well-formed");
        vectorized.add(IR, &demangled()).expect("well-formed");
        assert_eq!(vectorized.loops.values().sum::<u64>(), 4);
        assert_eq!(vectorized.unattributed.len(), 2);
    }

    #[test]
    fn a_chain_through_an_undefined_node_is_an_error_naming_it() {
        let broken = IR.replace("inlinedAt: !24)", "inlinedAt: !99)");
        assert_eq!(
            Vectorized::default().add(&broken, &demangled()),
            Err("IR metadata !99 is referenced and never defined".to_string())
        );
    }

    #[test]
    fn vectorized_table_prints_every_stage_its_lines_and_the_total() {
        let mut vectorized = Vectorized::default();
        vectorized.add(IR, &demangled()).expect("well-formed");
        vectorized.add(IR, &demangled()).expect("well-formed");
        let table = format_vectorized(&vectorized);
        let rows: Vec<&str> = table.lines().collect();
        assert_eq!(rows.len(), 2 + Stage::ALL.len() + 3, "{table}");
        assert_eq!(
            rows[2], "| literal: `locate`, `Logit::position`, `refine_then_update` | 0 |  |",
            "{table}"
        );
        assert_eq!(
            rows[7],
            "| literal: `exp`, `pow2`, `expert_estimates`, `Literal::update`, `decode_logit_sse` \
             | 2 | src/lib.rs:805 (2) |",
            "{table}"
        );
        assert_eq!(rows[14], "| rest | 2 | src/lib.rs:25 (2) |", "{table}");
        assert_eq!(rows[15], "| total | 4 | |", "{table}");
        assert_eq!(
            rows[17],
            "Vectorized latches with no `!dbg`, by function: \
             <mothergod[a695cf2a3b6bd424]::literal::Literal>::update; \
             <mothergod[a695cf2a3b6bd424]::literal::Literal>::update.",
            "{table}"
        );
        assert!(format_vectorized(&Vectorized::default()).ends_with("by function: none.\n"));
    }

    /// Whether `fn <name>` opens a definition in `text`: followed by `(`
    /// or by generic parameters.
    fn defines(text: &str, name: &str) -> usize {
        text.matches(&format!("fn {name}("))
            .chain(text.matches(&format!("fn {name}<")))
            .count()
    }

    // A lint of `RULES` against the source tree, with no platform content:
    // one host proves it. `repo_root()` is a host path baked in at compile
    // time, and `.github/scripts/android-runner` pushes only the test
    // executable and the test corpora, never `src/` (issue #208).
    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "android-runner ships no src/; repo_root() is a host path (#208)"
    )]
    fn every_rule_but_libm_names_a_function_in_src() {
        let mut sources = String::new();
        let mut dirs = vec![crate::repo_root().join("src")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).expect("src/ is readable") {
                let path = entry.expect("a directory entry").path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    sources.push_str(&std::fs::read_to_string(&path).expect("a source file"));
                }
            }
        }
        for (path, stage) in RULES.iter().filter(|(_, stage)| *stage != Stage::Libm) {
            let name = path.last().expect("a rule names a function");
            let found = defines(&sources, name);
            match path {
                // One segment identifies the function only where it is
                // defined once.
                [_] => assert_eq!(found, 1, "{path:?} ({stage:?}) is defined {found} times"),
                [owner, ..] => {
                    assert!(found > 0, "{path:?} ({stage:?}) names no function");
                    assert!(
                        [
                            format!("struct {owner}"),
                            format!("enum {owner}"),
                            format!("trait {owner}")
                        ]
                        .iter()
                        .any(|item| sources.contains(item.as_str())),
                        "{path:?} ({stage:?}) names no type {owner}"
                    );
                }
                [] => unreachable!("a rule names a function"),
            }
        }
    }
}
