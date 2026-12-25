//! Allocation-failure torture sweep (#453, `docs/TESTING.md` layer 2's
//! "never overallocate" made concrete under real allocator failure, not
//! just a size ceiling): hard rule 2 says the decoder never panics on any
//! input, but nothing exercised decode under an allocation that actually
//! FAILS. curl's torture mode and SQLite's OOM injection are the same
//! mechanism independently invented: run a decode once to count its
//! allocator calls, then re-run it once per call with that one call
//! sabotaged, and assert the decoder still returns `Err`, never panics,
//! never aborts.
//!
//! Rust's infallible allocation paths (`Vec::push`, `vec![x; n]`, `to_vec`)
//! call `std::alloc::handle_alloc_error` on failure, which **aborts the
//! process**: no unwind, no `Err`, nothing this test's own `catch_unwind`
//! could observe from inside the same process. So each sabotaged call runs
//! in a fresh child process (`std::env::current_exe()` re-exec, gated by
//! `MOTHERGOD_TORTURE_CHILD`); the parent's only observation is the child's
//! exit status, which is exactly what distinguishes an abort (signalled,
//! never reaches this file's own `ExitCode::SUCCESS` return) from a graceful
//! `Err` (reached it).
//!
//! Harness-off by default (`harness = false` in `Cargo.toml`, this file is
//! `fn main`, not `#[test]`): spawning a child process per allocation call
//! is too slow for the required gate's fast-and-deterministic contract
//! (`docs/TESTING.md`'s doctrine table). Opt in with
//! `MOTHERGOD_TORTURE=1 cargo test --test torture -- --nocapture`; unset,
//! `cargo test --all-targets` still builds this binary but its `main` exits
//! immediately.
//!
//! Coverage today: every fixture is swept through
//! [`mothergod::decompress`] (`codec::decode`'s buffered path),
//! [`mothergod::decompress_to_writer`] (`codec::decode_to_writer`/
//! `decode_undoable_streaming`'s streaming path) and
//! [`mothergod::read::Decoder`] (one frame read whole, its buffer grown
//! through `try_reserve`). The paths allocate different things for the
//! same frame, so a green run on one is not a claim about the others.
//! On the buffered path, every allocation of a frame's decode is
//! fallible. The exception is the thread start `decompress` and
//! `decompress_to_writer` pay to decode two or more frames of at least
//! 64 KiB at once (#2266, #2271): std allocates its
//! scope and thread handles infallibly, in sizes no input sets, and no
//! fixture here is such a stream, because one sabotaged call there would
//! abort by construction. `output`'s capacity, the one allocation whose size is
//! attacker-controlled (`declared_len`, up to `codec::MAX_DECODED_LEN`)
//! rather than fixed by a constant, is reserved through
//! `try_reserve_exact`. `Models::try_new` (`BitMix::try_new`,
//! `Decisions::try_new`, `ResidualTree::try_new`) and the
//! `Delta`/`Bcj`/`Transpose`/`Base64` filters' `try_decode` undo
//! buffers cover the rest, each a fallible sibling of the panicking constructor the encoder
//! and every test still use, since neither needs hard rule 2's guarantee.
//! The streaming path's own allocations (`filters::delta::Undo::try_new`,
//! `filters::bcj::Undo::try_new`, and `crate::TryBufWriter`'s write buffer)
//! are fallible by the same construction. Its error-construction path used
//! to allocate too, unconditionally: every `Err` it could return, even
//! `Truncated` on a two-byte input, boxed its payload through
//! `std::io::Error::other`'s inherent `Box<dyn Error>` — infallible on
//! stable Rust. `WriteError` (issue #479) replaced that boxing with plain
//! enum construction, which is what this sweep's `decompress_to_writer`
//! leg now verifies stays true. The summary this binary prints names
//! exactly which fixture/API/call index any future abort is found at, if a
//! new allocation joins the swept path without its own fallible form.

use std::alloc::{GlobalAlloc, Layout, System};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, ExitCode, ExitStatus};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

// Shared with the other fixture suites; this one reads both lookups.
#[path = "support/fixture_dirs.rs"]
mod fixture_dirs;
use fixture_dirs::{adversarial_dir, golden_dir};

/// Ceiling on one sabotaged-call child's runtime. A graceful `Err` or an
/// abort both exit within milliseconds; the only way a child runs long is a
/// sabotaged allocation driving decode into a loop instead of failing fast,
/// exactly the case `Command::status()` alone would block on forever
/// (reviewer, PR #467).
const CHILD_TIMEOUT: Duration = Duration::from_secs(10);

/// A child's outcome once it either exits or is killed for outliving
/// [`CHILD_TIMEOUT`]. Not folded into [`ExitStatus`]: the standard library
/// gives no portable way to construct one for the timeout case.
enum ChildOutcome {
    Exited(ExitStatus),
    TimedOut,
}

impl ChildOutcome {
    fn is_graceful(&self) -> bool {
        matches!(self, Self::Exited(status) if status.success())
    }
}

impl std::fmt::Display for ChildOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Exited(status) => write!(f, "exited {status}"),
            Self::TimedOut => write!(f, "timed out after {CHILD_TIMEOUT:?}, killed"),
        }
    }
}

/// Polls `child` for exit, killing it if it outlives `timeout`. Polling
/// rather than a blocking wait because the standard library has no portable
/// wait-with-timeout; the sweep runs at most a few hundred children, so the
/// poll interval's overhead is negligible next to spawn cost.
fn wait_with_timeout(mut child: Child, timeout: Duration) -> ChildOutcome {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait().expect("try_wait on child") {
            return ChildOutcome::Exited(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return ChildOutcome::TimedOut;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

struct TortureAlloc;

// Relaxed throughout: this binary never runs the counting/injection window
// (ARMED true) from more than one thread at a time, so there is nothing for
// a stronger ordering to synchronize with.
static ARMED: AtomicBool = AtomicBool::new(false);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static FAIL_AT: AtomicUsize = AtomicUsize::new(usize::MAX);

/// `None` outside the armed window (delegate as normal); `Some` inside it,
/// carrying whether this particular call is the one to fail. Centralizes
/// the count-and-compare so `alloc`/`alloc_zeroed`/`realloc` can't drift.
fn tick() -> bool {
    if !ARMED.load(Ordering::Relaxed) {
        return false;
    }
    let i = CALLS.fetch_add(1, Ordering::Relaxed);
    i == FAIL_AT.load(Ordering::Relaxed)
}

// SAFETY: every arm either returns a pointer straight from `System`, whose
// `GlobalAlloc` impl is trusted, or `ptr::null_mut()`, `GlobalAlloc`'s own
// documented spelling for "allocation failed". `dealloc` always forwards:
// freeing a pointer this allocator never actually withheld (the null case
// is never passed back to `dealloc`, since Rust's allocation failure paths
// never call `dealloc` on a null they got from `alloc`) must still work.
unsafe impl GlobalAlloc for TortureAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if tick() {
            return std::ptr::null_mut();
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if tick() {
            return std::ptr::null_mut();
        }
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if tick() {
            return std::ptr::null_mut();
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: TortureAlloc = TortureAlloc;

/// One fixture to sweep, named `<kind>:<file name>` so a child process can
/// resolve the same path the parent counted allocations against, without
/// the parent having to pass a full path through argv or env (`Command`
/// already inherits `MOTHERGOD_GOLDEN_DIR`/`MOTHERGOD_ADVERSARIAL_DIR`, the
/// same overrides `tests/golden.rs`/`tests/adversarial.rs` read, for the
/// Android runner's benefit).
struct Fixture {
    id: String,
    path: PathBuf,
}

fn fixtures() -> Vec<Fixture> {
    let mut out = Vec::new();
    for entry in fs::read_dir(golden_dir()).expect("tests/golden must exist") {
        let path = entry.expect("readable dir entry").path();
        if path.extension().is_some_and(|ext| ext == "mgdc") {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap()
                .to_owned();
            out.push(Fixture {
                id: format!("golden:{name}"),
                path,
            });
        }
    }
    for entry in fs::read_dir(adversarial_dir()).expect("tests/adversarial must exist") {
        let path = entry.expect("readable dir entry").path();
        if path.is_file() {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap()
                .to_owned();
            out.push(Fixture {
                id: format!("adversarial:{name}"),
                path,
            });
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn fixture_path(id: &str) -> PathBuf {
    let (kind, name) = id.split_once(':').expect("fixture id is kind:name");
    match kind {
        "golden" => golden_dir().join(name),
        "adversarial" => adversarial_dir().join(name),
        other => panic!("unknown fixture kind {other:?} in id {id:?}"),
    }
}

/// Which public decode entry point one sweep pass drives: [`mothergod::decompress`]'s
/// buffered path, [`mothergod::decompress_to_writer`]'s streaming one, or
/// [`mothergod::read::Decoder`]'s frame-at-a-time reader. They allocate
/// different things for the same frame (module doc), so each fixture is
/// swept under all three.
#[derive(Clone, Copy)]
enum Api {
    Decompress,
    DecompressToWriter,
    ReadDecoder,
}

impl Api {
    const ALL: [Self; 3] = [
        Self::Decompress,
        Self::DecompressToWriter,
        Self::ReadDecoder,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Decompress => "decompress",
            Self::DecompressToWriter => "decompress_to_writer",
            Self::ReadDecoder => "read_decoder",
        }
    }

    fn parse(label: &str) -> Self {
        match label {
            "decompress" => Self::Decompress,
            "decompress_to_writer" => Self::DecompressToWriter,
            "read_decoder" => Self::ReadDecoder,
            other => panic!("unknown api {other:?} in child spec"),
        }
    }

    fn run(self, data: &[u8]) {
        match self {
            Self::Decompress => {
                let _ = mothergod::decompress(data);
            }
            Self::DecompressToWriter => {
                // DiscardSink, not a Vec<u8>: Vec's own Write impl grows
                // through an infallible extend_from_slice, which would
                // abort under sabotage that belongs to this sweep's own
                // sink rather than to the decoder under test.
                let mut out = DiscardSink;
                // u32::MAX so this leg's only bound is codec::MAX_DECODED_LEN
                // itself, matching decompress's own effective bound.
                let _ = mothergod::decompress_to_writer(data, u32::MAX, &mut out);
            }
            Self::ReadDecoder => {
                // A stack buffer, not read_to_end into a Vec, for the reason
                // DiscardSink gives.
                use std::io::Read as _;
                let mut decoder = mothergod::read::Decoder::new(data);
                let mut buf = [0u8; 4096];
                while decoder.read(&mut buf).is_ok_and(|len| len > 0) {}
            }
        }
    }
}

/// A [`std::io::Write`] sink that discards every byte without allocating,
/// used as [`Api::DecompressToWriter`]'s destination so the sweep isolates
/// the decoder's own allocations from a destination's (a `Vec<u8>` would
/// grow through its own infallible `extend_from_slice`).
struct DiscardSink;

impl std::io::Write for DiscardSink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Runs one decode with the allocator armed. `fail_at = usize::MAX` (never
/// matched by `CALLS`, which starts at 0 and only grows) is the counting
/// mode: nothing fails, and the return value is the total call count.
fn armed_decode(api: Api, data: &[u8], fail_at: usize) -> usize {
    FAIL_AT.store(fail_at, Ordering::Relaxed);
    CALLS.store(0, Ordering::Relaxed);
    ARMED.store(true, Ordering::Relaxed);
    api.run(data);
    ARMED.store(false, Ordering::Relaxed);
    CALLS.load(Ordering::Relaxed)
}

/// Child mode: decode once with the allocator sabotaged at one specific
/// call, then exit success. Reaching the `ExitCode::SUCCESS` below is the
/// entire assertion — an abort inside `armed_decode` kills this process
/// before that, which is what the parent's exit-status check catches.
fn run_child(spec: &str) -> ExitCode {
    // Two rsplit_once calls because `id` is itself `kind:name` (fixture_path's
    // format): the outer split peels off fail_at, the inner one peels off
    // the api label, leaving id whole.
    let (rest, fail_at) = spec.rsplit_once(':').expect("child spec is id:api:fail_at");
    let fail_at: usize = fail_at.parse().expect("fail_at is a usize");
    let (id, api) = rest.rsplit_once(':').expect("child spec is id:api:fail_at");
    let api = Api::parse(api);
    let data = fs::read(fixture_path(id)).unwrap_or_else(|e| panic!("read fixture {id:?}: {e}"));
    armed_decode(api, &data, fail_at);
    ExitCode::SUCCESS
}

fn run_sweep() -> ExitCode {
    let self_exe = env::current_exe().expect("current_exe must resolve for re-exec");
    let mut failures = Vec::new();
    let mut total_calls = 0usize;
    let mut swept = 0usize;

    for fixture in fixtures() {
        let data = fs::read(&fixture.path)
            .unwrap_or_else(|e| panic!("read {}: {e}", fixture.path.display()));
        for api in Api::ALL {
            swept += 1;
            let n = armed_decode(api, &data, usize::MAX);
            total_calls += n;
            for k in 0..n {
                let child = Command::new(&self_exe)
                    .env(
                        "MOTHERGOD_TORTURE_CHILD",
                        format!("{}:{}:{k}", fixture.id, api.label()),
                    )
                    .spawn()
                    .unwrap_or_else(|e| {
                        panic!("spawn child for {}:{}:{k}: {e}", fixture.id, api.label())
                    });
                let outcome = wait_with_timeout(child, CHILD_TIMEOUT);
                if !outcome.is_graceful() {
                    failures.push((fixture.id.clone(), api.label(), k, n, outcome));
                }
            }
            println!(
                "torture: {} via {} — {n} allocator calls swept",
                fixture.id,
                api.label()
            );
        }
    }

    if failures.is_empty() {
        println!(
            "torture: {total_calls} allocator calls swept clean across {swept} fixture/API pairs"
        );
        return ExitCode::SUCCESS;
    }

    println!(
        "torture: {} sabotaged call(s) did not return gracefully:",
        failures.len()
    );
    for (id, api, k, n, outcome) in &failures {
        println!("  {id} via {api}: call {k} of {n} — child {outcome}");
    }
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    if let Ok(spec) = env::var("MOTHERGOD_TORTURE_CHILD") {
        return run_child(&spec);
    }
    if env::var_os("MOTHERGOD_TORTURE").is_none() {
        println!("torture: skipped (set MOTHERGOD_TORTURE=1 to run the allocation-failure sweep)");
        return ExitCode::SUCCESS;
    }
    run_sweep()
}
