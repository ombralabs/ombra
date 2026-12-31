//! The mouse planner on the real cursory-rs, called through its C ABI as the browser will call it.

use ombra_humanize::click::plan_drag;
use ombra_humanize::mouse::{
    plan_move, plan_move_with_bias, CApiSource, CursoryFreeFn, CursoryGenerateFn, CursoryOptions, CursoryPoint, CursoryTrajectory,
    MouseContext, MousePlan, Sensor, SourceError, SourceOptions, SourceTrajectory, TrajectorySource, Viewport, PATH_HZ,
    TRACKPAD_REPORT_MS,
};
use ombra_humanize::rng::Rng;
use ombra_humanize::persona::{Movement, MovementTraits};
use ombra_humanize::{Os, Persona, PlanError, Point, Preset};
use std::cell::Cell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};

/// cursory-rs's exported functions, cast to the C ABI types the browser gets from dlsym.
fn cursory() -> CApiSource {
    unsafe {
        let generate = std::mem::transmute::<*const (), CursoryGenerateFn>(cursory::capi::cursory_generate as *const ());
        let free = std::mem::transmute::<*const (), CursoryFreeFn>(cursory::capi::cursory_trajectory_free as *const ());
        CApiSource::new(generate, free, cursory::capi::cursory_record_count())
    }
}

const SCREEN: Viewport = Viewport { width: 1440.0, height: 900.0 };
const A: Point = Point { x: 100.0, y: 150.0 };
const B: Point = Point { x: 1300.0, y: 700.0 };

fn plan(persona: &Persona, ctx: &MouseContext, from: Point, to: Point, seed: u64) -> MousePlan {
    plan_move(&cursory(), persona, Preset::Default, ctx, from, to, seed).unwrap()
}

/// Times of every event the page will see: the steps plus the client's destination.
fn event_times(p: &MousePlan) -> Vec<f64> {
    p.steps.iter().map(|s| s.at_ms).chain([p.end_at_ms]).collect()
}

#[test]
fn a_long_move_becomes_a_trajectory_ending_on_the_destination() {
    let persona = Persona::from_seed(1, Os::Macos);
    let p = plan(&persona, &MouseContext::new(SCREEN), A, B, 7);
    assert!(p.steps.len() >= 10, "{} steps", p.steps.len());
    assert!(p.steps.iter().all(|s| (s.x, s.y) != (B.x, B.y)), "the destination is the client's event, not a step");
    assert!(p.steps.windows(2).all(|w| w[0].at_ms < w[1].at_ms));
    assert!(p.steps.last().unwrap().at_ms < p.end_at_ms);
    assert!(p.end_at_ms > 0.0 && p.end_at_ms <= 1500.0);
    assert_eq!(p.seed, 7);
}

/// M-02 on plans: event rate ≤ frame rate + 5 %, no 250 ms window above 1.2 × the frame rate.
#[test]
fn rate_and_bursts_stay_within_m02() {
    let source = cursory();
    for frame_hz in [60.0, 120.0] {
        let ctx = MouseContext { frame_hz, ..MouseContext::new(SCREEN) };
        for seed in 0..400u64 {
            let persona = Persona::from_seed(seed % 40, Os::Macos);
            let mut r = Rng::new(seed);
            let from = Point { x: r.uniform(0.0, 1440.0), y: r.uniform(0.0, 900.0) };
            let to = Point { x: r.uniform(0.0, 1440.0), y: r.uniform(0.0, 900.0) };
            let p = plan_move(&source, &persona, Preset::Default, &ctx, from, to, seed).unwrap();
            if p.end_at_ms < 250.0 {
                continue;
            }
            let times = event_times(&p);
            let rate = times.len() as f64 / (p.end_at_ms / 1000.0);
            assert!(rate <= frame_hz * 1.05, "seed {seed} at {frame_hz} Hz: {rate:.1} events/s");
            let mut first = 0;
            for (i, t) in times.iter().enumerate() {
                while t - times[first] >= 250.0 {
                    first += 1;
                }
                assert!((i - first + 1) as f64 <= 1.2 * frame_hz * 0.25, "seed {seed}: {} events in 250 ms", i - first + 1);
            }
        }
    }
}

#[test]
fn duration_follows_the_window_the_persona_and_the_preset() {
    let source = cursory();
    let persona = Persona::from_seed(3, Os::Macos);
    let ctx = MouseContext::new(SCREEN);
    let mut ratio = 0.0;
    for seed in 0..100u64 {
        let short = plan_move(&source, &persona, Preset::Default, &MouseContext { max_ms: 400.0, ..ctx }, A, B, seed).unwrap();
        assert!(short.end_at_ms <= 400.0);
        let long = plan_move(&source, &persona, Preset::Default, &MouseContext { min_ms: 1200.0, ..ctx }, A, B, seed).unwrap();
        assert!(long.end_at_ms >= 1200.0);
        let unbounded = MouseContext { max_ms: 10_000.0, ..ctx };
        let natural = plan_move(&source, &persona, Preset::Default, &unbounded, A, B, seed).unwrap();
        let doubled = MouseContext { min_ms: 2.0 * natural.end_at_ms, ..unbounded };
        let stretched = plan_move(&source, &persona, Preset::Default, &doubled, A, B, seed).unwrap();
        ratio += event_times(&stretched).len() as f64 / event_times(&natural).len() as f64 / 100.0;
    }
    // Regenerated at frequency · scale: twice as long, about twice the events. Stretching the clock
    // alone would keep the count and halve the rate (spec 5.4 p.2). Measured mean 1.9.
    assert!(ratio >= 1.7, "events grew by {ratio:.2} when the duration doubled");
    let mean = |preset: Preset| {
        (0..200u64).map(|s| plan_move(&source, &persona, preset, &ctx, A, B, s).unwrap().end_at_ms).sum::<f64>() / 200.0
    };
    let (fast, default, careful) = (mean(Preset::Fast), mean(Preset::Default), mean(Preset::Careful));
    assert!(fast < default && default < careful, "{fast} {default} {careful}");
    // Persona's speed_factor is wired to duration: halving it halves the duration.
    let unbounded = MouseContext { max_ms: 100_000.0, ..ctx };
    for seed in 0..20u64 {
        let full = plan_move(&source, &persona, Preset::Default, &unbounded, A, B, seed).unwrap();
        let mut quick = persona.clone();
        quick.mouse.speed_factor *= 0.5;
        let half = plan_move(&source, &quick, Preset::Default, &unbounded, A, B, seed).unwrap();
        assert!((half.end_at_ms - 0.5 * full.end_at_ms).abs() < 1e-9, "seed {seed}: speed_factor × 0.5 → duration × 0.5");
    }
}

/// Spec 5.5: a drag moves 1.2–1.7 times slower. `DragPlan::speed_mult` reaches the movement through
/// the context: the same seed gives the same recording, stretched to the multiplied duration.
#[test]
fn a_drag_moves_slower_by_its_multiplier() {
    let source = cursory();
    let persona = Persona::from_seed(3, Os::Macos);
    let ctx = MouseContext { max_ms: 100_000.0, ..MouseContext::new(SCREEN) };
    let drag = plan_drag(&persona, Preset::Default, 1);
    for seed in 0..20u64 {
        let base = plan_move(&source, &persona, Preset::Default, &MouseContext { duration_mult: 1.0, ..ctx }, A, B, seed).unwrap();
        let slow = plan_move(&source, &persona, Preset::Default, &MouseContext { duration_mult: drag.speed_mult, ..ctx }, A, B, seed).unwrap();
        assert!((slow.end_at_ms - drag.speed_mult * base.end_at_ms).abs() < 1e-9 * base.end_at_ms, "seed {seed}: duration × {}", drag.speed_mult);
    }
}

/// The window bounds the stretched movement: a drag's multiplier comes before `[min_ms, max_ms]`, so
/// a drag never outlasts `max_ms` (spec 5.4 p.2).
#[test]
fn the_duration_window_bounds_a_drag_too() {
    let source = cursory();
    let persona = Persona::from_seed(3, Os::Macos);
    let free = MouseContext { max_ms: 100_000.0, ..MouseContext::new(SCREEN) };
    for seed in 0..50u64 {
        let natural = plan_move(&source, &persona, Preset::Default, &free, A, B, seed).unwrap().end_at_ms;
        let ctx = MouseContext { max_ms: 1.2 * natural, duration_mult: 1.5, ..free };
        let drag = plan_move(&source, &persona, Preset::Default, &ctx, A, B, seed).unwrap();
        assert!((drag.end_at_ms - 1.2 * natural).abs() < 1e-9 * natural, "seed {seed}: {} ms past the window", drag.end_at_ms);
    }
}

/// The browser draws the persona's recording weights once; planning with them is planning without.
#[test]
fn weights_drawn_once_plan_the_same_moves() {
    let source = cursory();
    let persona = Persona::from_seed(13, Os::Macos);
    let ctx = MouseContext::new(SCREEN);
    let weights = persona.affinity_weights(source.record_count());
    for seed in 0..50u64 {
        let cached = plan_move_with_bias(&source, &persona, Preset::Default, &ctx, A, B, &weights, seed);
        assert_eq!(cached, plan_move(&source, &persona, Preset::Default, &ctx, A, B, seed), "seed {seed}");
    }
}

/// M-05 on plans: same endpoints, different seeds, no two identical paths; same seed, same plan.
#[test]
fn every_seed_gives_its_own_path_and_a_seed_replays() {
    let persona = Persona::from_seed(5, Os::Macos);
    let ctx = MouseContext::new(SCREEN);
    let source = cursory();
    let paths: HashSet<String> = (0..1000u64)
        .map(|seed| format!("{:?}", plan_move(&source, &persona, Preset::Default, &ctx, A, B, seed).unwrap().steps))
        .collect();
    assert_eq!(paths.len(), 1000);
    assert_eq!(plan(&persona, &ctx, A, B, 9), plan(&persona, &ctx, A, B, 9));
}

#[test]
fn steps_sit_on_the_physical_pixel_grid() {
    let persona = Persona::from_seed(6, Os::Macos);
    for dpr in [1.0, 1.5, 2.0] {
        let ctx = MouseContext { device_pixel_ratio: dpr, ..MouseContext::new(SCREEN) };
        let p = plan(&persona, &ctx, Point { x: 10.3, y: 20.7 }, Point { x: 900.2, y: 610.9 }, 1);
        for s in &p.steps {
            for v in [s.x, s.y] {
                assert!(((v * dpr) - (v * dpr).round()).abs() < 1e-9, "{v} off the 1/{dpr} grid");
            }
        }
        assert!(p.steps.windows(2).all(|w| (w[0].x, w[0].y) != (w[1].x, w[1].y)), "a step that moves nothing");
    }
}

/// Spec 5.4 p.3: no step repeats the pixel the cursor already shows, the start included — also
/// after the frame collapse (seed 1312 at DPR 1 and 492 at DPR 2 once repeated one).
#[test]
fn no_step_repeats_the_cursor_pixel() {
    let persona = Persona::from_seed(5, Os::Macos);
    let source = cursory();
    for dpr in [1.0, 2.0] {
        let ctx = MouseContext { device_pixel_ratio: dpr, ..MouseContext::new(SCREEN) };
        for seed in 0..1000u64 {
            let p = plan_move(&source, &persona, Preset::Default, &ctx, A, B, seed).unwrap();
            let mut previous = (A.x, A.y);
            for s in &p.steps {
                assert_ne!((s.x, s.y), previous, "dpr {dpr} seed {seed}: a step that moves nothing");
                previous = (s.x, s.y);
            }
        }
    }
}

#[test]
fn steps_outside_the_viewport_are_skipped() {
    let persona = Persona::from_seed(8, Os::Macos);
    // On the 1/256 grid of macOS pointer events too: hit testing rounds 299.996 out of the page.
    for dpr in [1.0, 256.0] {
        let ctx = MouseContext { device_pixel_ratio: dpr, ..MouseContext::new(Viewport { width: 300.0, height: 200.0 }) };
        for seed in 0..200u64 {
            let p = plan(&persona, &ctx, Point { x: 2.0, y: 2.0 }, Point { x: 297.0, y: 198.0 }, seed);
            assert!(p.steps.iter().all(|s| s.x >= 0.0 && s.y >= 0.0 && s.x <= 299.0 && s.y <= 199.0), "dpr {dpr} seed {seed}");
        }
    }
}

#[test]
fn degenerate_moves() {
    let persona = Persona::from_seed(2, Os::Macos);
    let ctx = MouseContext::new(SCREEN);
    let still = plan(&persona, &ctx, A, A, 1);
    assert!(still.steps.is_empty() && still.end_at_ms == 0.0);
    let one_px = plan(&persona, &ctx, A, Point { x: A.x + 1.0, y: A.y }, 1);
    assert!(one_px.steps.is_empty(), "a 1 px move has no pixel between its ends");
    let off_screen = plan(&persona, &ctx, Point { x: -50.0, y: -50.0 }, Point { x: 1600.0, y: 1000.0 }, 1);
    assert!(off_screen.steps.iter().all(|s| s.x >= 0.0 && s.y >= 0.0 && s.x < SCREEN.width && s.y < SCREEN.height));
}

/// A source that records what it was asked and returns a fixed answer.
struct Fake {
    records: usize,
    answer: Result<SourceTrajectory, SourceError>,
    saw_bias: Cell<Option<usize>>,
    bias: std::cell::RefCell<Option<Vec<f64>>>,
    calls: std::cell::RefCell<Vec<(f64, f64, f64, u64)>>,
}

impl TrajectorySource for Fake {
    fn record_count(&self) -> usize {
        self.records
    }
    fn generate(&self, _: Point, _: Point, o: &SourceOptions) -> Result<SourceTrajectory, SourceError> {
        self.saw_bias.set(o.selection_bias.map(|b| b.len()));
        *self.bias.borrow_mut() = o.selection_bias.map(|b| b.to_vec());
        self.calls.borrow_mut().push((o.frequency_hz, o.frequency_randomizer_ms, o.directness, o.seed));
        self.answer.clone()
    }
}

#[test]
fn bad_input_and_source_failures_are_errors() {
    // A mouse's persona: a trackpad's movement does not ask cursory (below).
    let persona = persona_with(false, 4);
    let ctx = MouseContext::new(SCREEN);
    let nan = Point { x: f64::NAN, y: 0.0 };
    assert_eq!(plan_move(&cursory(), &persona, Preset::Default, &ctx, nan, B, 1), Err(PlanError::NonFinite));
    let bad_ctx = MouseContext { frame_hz: 0.0, ..ctx };
    assert_eq!(plan_move(&cursory(), &persona, Preset::Default, &bad_ctx, A, B, 1), Err(PlanError::NonFinite));
    for duration_mult in [0.0, f64::NAN] {
        let bad_ctx = MouseContext { duration_mult, ..ctx };
        assert_eq!(plan_move(&cursory(), &persona, Preset::Default, &bad_ctx, A, B, 1), Err(PlanError::NonFinite), "duration_mult {duration_mult}");
    }
    let failing = Fake {
        records: 10,
        answer: Err(SourceError(-3)),
        saw_bias: Cell::new(None),
        bias: std::cell::RefCell::new(None),
        calls: std::cell::RefCell::new(Vec::new()),
    };
    assert_eq!(plan_move(&failing, &persona, Preset::Default, &ctx, A, B, 1), Err(PlanError::Source(SourceError(-3))));
    assert_eq!(failing.saw_bias.get(), Some(10), "the persona's weights go to the source, one per recording");
    assert_eq!(*failing.bias.borrow(), Some(persona.affinity_weights(10)), "the persona's own weights, not any list of the right length");
    let no_records = Fake {
        records: 0,
        answer: Ok(SourceTrajectory { points: vec![A, B], timings_ms: vec![0, 300] }),
        saw_bias: Cell::new(Some(99)),
        bias: std::cell::RefCell::new(None),
        calls: std::cell::RefCell::new(Vec::new()),
    };
    let p = plan_move(&no_records, &persona, Preset::Default, &ctx, A, B, 1).unwrap();
    assert_eq!(no_records.saw_bias.get(), None, "no recordings, no bias");
    let calls = no_records.calls.borrow().clone();
    assert!(!calls.is_empty(), "at least one call to generate");
    // cursory gives the way only (D61): every call asks for a dense path with the persona's own
    // options, and each its own seed drawn from the movement's, so a logged seed replays them all.
    for &(freq_hz, freq_rand, direct, _) in &calls {
        assert_eq!(freq_hz, PATH_HZ);
        assert_eq!(freq_rand, persona.mouse.frequency_randomizer_ms);
        assert_eq!(direct, persona.mouse.directness);
    }
    let seeds: Vec<u64> = calls.iter().map(|c| c.3).collect();
    no_records.calls.borrow_mut().clear();
    let again = plan_move(&no_records, &persona, Preset::Default, &ctx, A, B, 1).unwrap();
    assert_eq!(again, p);
    assert_eq!(no_records.calls.borrow().iter().map(|c| c.3).collect::<Vec<_>>(), seeds, "the same seed asks the same paths");
    // A replacement library (D2) may answer with one point: no way to follow, the destination only.
    let one_point = Fake {
        records: 0,
        answer: Ok(SourceTrajectory { points: vec![A], timings_ms: vec![300] }),
        saw_bias: Cell::new(None),
        bias: std::cell::RefCell::new(None),
        calls: std::cell::RefCell::new(Vec::new()),
    };
    let p = plan_move(&one_point, &persona, Preset::Default, &ctx, A, B, 1).unwrap();
    assert!(p.steps.is_empty() && p.end_at_ms == 0.0, "one point is no trajectory");
    // A trackpad's strokes are its own (D61): a failing source does not fail them.
    let trackpad = persona_with(true, 4);
    let p = plan_move(&failing, &trackpad, Preset::Default, &ctx, A, B, 1).unwrap();
    assert!(!p.steps.is_empty() && p.end_at_ms > 0.0);
}

#[test]
fn the_c_abi_source_returns_what_cursory_returns() {
    let source = cursory();
    let options = SourceOptions { frequency_hz: 60.0, frequency_randomizer_ms: 1.0, seed: 11, directness: 0.65, selection_bias: None };
    let via_abi = source.generate(A, B, &options).unwrap();
    let direct = cursory::generate(
        cursory::default_db(),
        cursory::Point { x: A.x, y: A.y },
        cursory::Point { x: B.x, y: B.y },
        &cursory::Options { seed: 11, ..cursory::Options::default() },
    )
    .unwrap();
    assert_eq!(via_abi.timings_ms, direct.timings_ms);
    assert!(via_abi.points.iter().zip(&direct.points).all(|(a, b)| a.x == b.x && a.y == b.y));
    let bad = SourceOptions { frequency_hz: -1.0, ..options };
    assert_eq!(source.generate(A, B, &bad), Err(SourceError(-2)));
}

static FREED: AtomicUsize = AtomicUsize::new(0);

/// A replacement library (D2) that answers OK with no arrays and the length it was given.
unsafe extern "C" fn empty_generate(_: CursoryPoint, _: CursoryPoint, o: *const CursoryOptions, out: *mut CursoryTrajectory) -> i32 {
    // The length rides in on the seed, so one function covers both answers.
    *out = CursoryTrajectory { points: std::ptr::null_mut(), timings_ms: std::ptr::null_mut(), len: (*o).seed as usize };
    0
}

unsafe extern "C" fn counting_free(_: *mut CursoryTrajectory) {
    FREED.fetch_add(1, Ordering::SeqCst);
}

/// An OK answer with NULL arrays is an empty trajectory, whatever its length says, and is freed
/// once: `from_raw_parts` on NULL would be undefined behaviour.
#[test]
fn null_arrays_from_the_c_abi_are_an_empty_trajectory() {
    let source = unsafe { CApiSource::new(empty_generate, counting_free, 0) };
    for len in [0u64, 5] {
        let options = SourceOptions { frequency_hz: 60.0, frequency_randomizer_ms: 1.0, seed: len, directness: 0.65, selection_bias: None };
        let before = FREED.load(Ordering::SeqCst);
        assert_eq!(source.generate(A, B, &options), Ok(SourceTrajectory { points: Vec::new(), timings_ms: Vec::new() }), "len {len}");
        assert_eq!(FREED.load(Ordering::SeqCst), before + 1, "len {len}: freed once");
    }
    let persona = Persona::from_seed(14, Os::Macos);
    let p = plan_move(&source, &persona, Preset::Default, &MouseContext::new(SCREEN), A, B, 0).unwrap();
    assert!(p.steps.is_empty() && p.end_at_ms == 0.0, "no trajectory, no curve: the destination alone");
}

/// C-02 in the browser: planning one movement ≤ 2 ms at p95 (release build).
#[test]
fn planning_is_within_the_budget() {
    if cfg!(debug_assertions) {
        return;
    }
    let source = cursory();
    let ctx = MouseContext::new(SCREEN);
    let persona = Persona::from_seed(12, Os::Macos);
    let _ = plan_move(&source, &persona, Preset::Default, &ctx, A, B, 0); // dataset load
    let mut times: Vec<f64> = (1..500u64)
        .map(|seed| {
            let t = std::time::Instant::now();
            plan_move(&source, &persona, Preset::Default, &ctx, A, B, seed).unwrap();
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    let p95 = times[times.len() * 95 / 100];
    eprintln!("plan p95 {p95:.3} ms");
    assert!(p95 <= 2.0, "plan p95 {p95:.3} ms");
}

/// A persona of one pointing device (D61): the first seed from `from` whose persona has it.
fn persona_with(trackpad: bool, from: u64) -> Persona {
    (from..).map(|s| Persona::from_seed(s, Os::Macos)).find(|p| matches!(p.mouse.movement, Movement::Trackpad(_)) == trackpad).unwrap()
}

/// D61: a mouse's steps are its sensor's reports — at its polls, each a whole number of counts on
/// each axis from the last, so a slow stretch reports seldom.
#[test]
fn a_mouse_reports_whole_counts_at_its_polls() {
    let persona = persona_with(false, 0);
    let sensor = Sensor { poll_ms: 2.0, count_px: 0.254 };
    let ctx = MouseContext { sensor: Some(sensor), device_pixel_ratio: 1e6, ..MouseContext::new(SCREEN) };
    for seed in 0..50u64 {
        let p = plan(&persona, &ctx, A, B, seed);
        let mut last = (A.x, A.y);
        for s in &p.steps {
            assert!((s.at_ms / 2.0 - (s.at_ms / 2.0).round()).abs() < 1e-9, "seed {seed}: a step at {} ms is off the 2 ms polls", s.at_ms);
            for (d, axis) in [(s.x - last.0, "x"), (s.y - last.1, "y")] {
                let counts = d / sensor.count_px;
                assert!((counts - counts.round()).abs() < 1e-6, "seed {seed}: {axis} moved {d} px, not whole counts");
            }
            last = (s.x, s.y);
        }
        let gaps: Vec<f64> = p.steps.windows(2).map(|w| w[1].at_ms - w[0].at_ms).collect();
        assert!(gaps.iter().any(|&g| g > 2.0 + 1e-9), "seed {seed}: a slow stretch skips polls");
    }
}

/// D61: a trackpad crosses a long way in strokes. The first step after the finger was lifted says so
/// (the browser fills no reports across it), 200 ms or more after the step before; so does the step
/// after a halt in a slow stretch, more than a report after the one before.
#[test]
fn a_trackpad_lifts_its_finger_between_strokes() {
    let persona = persona_with(true, 0);
    let ctx = MouseContext { max_ms: 1e9, frame_hz: 1e4, ..MouseContext::new(Viewport { width: 3000.0, height: 3000.0 }) };
    let (from, to) = (Point { x: 100.0, y: 1500.0 }, Point { x: 2900.0, y: 1500.0 });
    let (mut lifts, mut halts) = (0, 0);
    for seed in 0..50u64 {
        let p = plan(&persona, &ctx, from, to, seed);
        let mut starts = vec![];
        for (i, s) in p.steps.iter().enumerate().filter(|(i, s)| s.rest && *i > 0) {
            let gap = s.at_ms - p.steps[i - 1].at_ms;
            if gap >= 200.0 {
                lifts += 1;
                starts.push(s.x);
            } else {
                assert!(gap > TRACKPAD_REPORT_MS, "seed {seed}: a halt of {gap} ms");
                halts += 1;
            }
        }
        assert!(starts.windows(2).all(|w| w[0] < w[1]), "seed {seed}: each stroke starts further on: {starts:?}");
    }
    assert!(lifts >= 50, "2800 px take more than one stroke: {lifts} lifts in 50 moves");
    assert!(halts >= 1, "slow stretches halt now and then: {halts} halts in 50 moves");
}

/// D61: a mouse's primary submovement falls short of the target or passes it, then corrects: some
/// movements pass the target on the way and come back.
#[test]
fn a_mouse_misses_and_corrects() {
    let along = |p: &MousePlan, from: Point, to: Point| {
        let d = (to.x - from.x).hypot(to.y - from.y);
        p.steps.iter().map(|s| ((s.x - from.x) * (to.x - from.x) + (s.y - from.y) * (to.y - from.y)) / d).fold(f64::MIN, f64::max) - d
    };
    let ctx = MouseContext { max_ms: 1e9, ..MouseContext::new(SCREEN) };
    let (from, to) = (Point { x: 300.0, y: 400.0 }, Point { x: 700.0, y: 400.0 });
    let mouse = persona_with(false, 0);
    let passed = (0..200u64).filter(|&s| along(&plan(&mouse, &ctx, from, to, s), from, to) > 1.0).count();
    assert!((10..=120).contains(&passed), "a mouse passes the target in some movements: {passed} of 200");
}

/// Captcha plan E4d-6: with overshoot off — the captcha module's drag of a slider — neither device
/// passes the destination on its way (a mouse's primary ends short of it or on it, a trackpad's
/// strokes do not overshoot, no step lies past it); the move still ends there. With it on, as
/// before, both do now and then.
#[test]
fn with_overshoot_off_the_hand_never_passes_the_destination() {
    let past = |p: &MousePlan, from: Point, to: Point| {
        let d = (to.x - from.x).hypot(to.y - from.y);
        p.steps.iter().map(|s| ((s.x - from.x) * (to.x - from.x) + (s.y - from.y) * (to.y - from.y)) / d).fold(f64::MIN, f64::max) - d
    };
    // A slider's handle dragged 180 px right (the recon's drags: 56-212 px).
    let (from, to) = (Point { x: 300.0, y: 400.0 }, Point { x: 480.0, y: 400.0 });
    let on = MouseContext { max_ms: 1e9, ..MouseContext::new(SCREEN) };
    let off = MouseContext { overshoot: false, ..on };
    for trackpad in [false, true] {
        let persona = persona_with(trackpad, 0);
        let passed = |ctx: &MouseContext| (0..200u64).filter(|&s| past(&plan(&persona, ctx, from, to, s), from, to) > 0.5).count();
        assert_eq!(passed(&off), 0, "trackpad {trackpad}: never past the destination (the 1 px grid's half aside)");
        assert!(passed(&on) > 0, "trackpad {trackpad}: on, some movements pass it");
        for seed in 0..50u64 {
            let p = plan(&persona, &off, from, to, seed);
            assert!(p.steps.len() >= 3 && p.end_at_ms > 0.0, "trackpad {trackpad} seed {seed}: still a movement");
        }
    }
}

/// Review (Codex): the bound holds on the emitted coordinates — after pixel rounding and the
/// sensor's counts — on diagonals, at device pixel ratio 2 and with a sensor.
#[test]
fn with_overshoot_off_no_emitted_step_is_past_the_destination() {
    let (from, to) = (Point { x: 100.0, y: 100.0 }, Point { x: 280.0, y: 220.0 });
    let d = (to.x - from.x).hypot(to.y - from.y);
    let base = MouseContext { max_ms: 1e9, overshoot: false, ..MouseContext::new(SCREEN) };
    let ctxs = [
        base,
        MouseContext { device_pixel_ratio: 2.0, ..base },
        MouseContext { sensor: Some(Sensor { poll_ms: 1.0, count_px: 0.7 }), ..base },
        MouseContext { sensor: Some(Sensor { poll_ms: 2.0, count_px: 0.25 }), device_pixel_ratio: 2.0, ..base },
    ];
    for trackpad in [false, true] {
        let persona = persona_with(trackpad, 0);
        for (c, ctx) in ctxs.iter().enumerate() {
            for seed in 0..100u64 {
                for s in &plan(&persona, ctx, from, to, seed).steps {
                    let along = ((s.x - from.x) * (to.x - from.x) + (s.y - from.y) * (to.y - from.y)) / d;
                    assert!(along <= d + 1e-6, "trackpad {trackpad} ctx {c} seed {seed}: step ({}, {}) is {} px past", s.x, s.y, along - d);
                }
            }
        }
    }
}

/// Review 2 (Codex): a step past the destination is nudged back, not dropped — dropping erased the
/// steps of a long sideways correction that ends beside a nearly horizontal move's destination.
/// Over 300 seeds, 50 mouse plans keep a step within 1.5 px of the destination's column and more
/// than 8 px off its row; with dropping, 21.
#[test]
fn with_overshoot_off_a_late_correction_is_not_erased() {
    let (from, to) = (Point { x: 100.0, y: 100.0 }, Point { x: 1100.0, y: 101.0 });
    let off = MouseContext { max_ms: 1e9, overshoot: false, ..MouseContext::new(SCREEN) };
    let persona = persona_with(false, 0);
    let kept = (0..300u64).filter(|&sd| plan(&persona, &off, from, to, sd).steps.iter().any(|s| s.x >= 1098.5 && (s.y - 101.0).abs() > 8.0)).count();
    assert!(kept >= 40, "late corrections kept in {kept} of 300 plans");
}

/// Review: a client may override the trackpad's laws with anything finite (`Ombra.setHumanize`); a
/// stroke is bounded all the same, and the duration window cuts the plan.
#[test]
fn an_absurd_trackpad_law_plans_a_bounded_movement() {
    let mut persona = persona_with(true, 0);
    let Movement::Trackpad(tp) = &mut persona.mouse.movement else { unreachable!() };
    tp.duration = [1000.0, 0.0, 0.0];
    tp.overshoot = [50.0, 0.0, 50.0, 0.0, 0.0];
    tp.stroke_scale = 1e-6;
    let started = std::time::Instant::now();
    let p = plan(&persona, &MouseContext::new(SCREEN), A, B, 1);
    assert!(started.elapsed().as_secs_f64() < 5.0, "planned in {:?}", started.elapsed());
    assert!(p.end_at_ms <= 1500.0 && p.steps.iter().all(|s| s.x.is_finite() && s.y.is_finite()));
}

/// A mouse persona with absurd overrides still plans a bounded movement that ends on the target
/// (no NaN clock, no endless sampling); a trackpad with an absurd noise scale is not a persona.
#[test]
fn absurd_mouse_laws_plan_a_bounded_movement() {
    let ctx = MouseContext::new(SCREEN);
    type Tweak = fn(&mut Persona, &mut MovementTraits);
    let tweaks: [Tweak; 5] = [
        |p, _| p.mouse.speed_factor = 1e308,
        |p, m| {
            m.dwell.median = 1e308;
            p.mouse.speed_factor = 1.3;
        },
        |_, m| {
            m.lead.sigma = 700.0;
            m.correction.sigma = 700.0;
            m.lead_p = 1.0;
            m.lead_stops = 5.0;
            m.correction_stops = 5.0;
        },
        |p, m| {
            m.lead_p = 1.0;
            m.lead.median = 1e308;
            m.lead.sigma = 0.0;
            m.lead_stops = 20.0;
            p.mouse.speed_factor = 2.0;
        },
        |p, _| p.mouse.speed_factor = 1e300,
    ];
    for (i, tweak) in tweaks.iter().enumerate() {
        let mut persona = persona_with(false, 0);
        let Movement::Mouse(mv) = persona.mouse.movement.clone() else { unreachable!() };
        let mut mv = mv;
        tweak(&mut persona, &mut mv);
        persona.mouse.movement = Movement::Mouse(mv);
        for seed in 0..5u64 {
            let p = plan(&persona, &ctx, A, B, seed);
            assert!(!p.steps.is_empty(), "tweak {i}");
            assert!(p.end_at_ms.is_finite() && p.end_at_ms > 0.0 && p.end_at_ms <= ctx.max_ms, "tweak {i}: {}", p.end_at_ms);
            assert!(p.steps.iter().all(|s| s.x.is_finite() && s.y.is_finite() && s.at_ms.is_finite()));
            assert!(p.steps.windows(2).all(|w| w[0].at_ms < w[1].at_ms) && p.steps.last().unwrap().at_ms < p.end_at_ms, "tweak {i}");
        }
    }
    let mut persona = persona_with(true, 0);
    let Movement::Trackpad(tp) = &mut persona.mouse.movement else { unreachable!() };
    tp.speed_noise_scale = 1e308;
    assert!(!persona.is_sound());
    let Movement::Trackpad(tp) = &mut persona.mouse.movement else { unreachable!() };
    tp.speed_noise_scale = 0.3;
    tp.lateral_noise[0] = f64::INFINITY;
    assert!(!persona.is_sound());
}

/// Review Focus 1: the first report after a lift moves a sensor count on its own grid, so the browser
/// (which reports nothing under a count) never drops it and fills the lift with a creeping cursor.
#[test]
fn the_first_report_after_a_lift_moves_a_count() {
    let persona = persona_with(true, 0);
    let ctx = MouseContext { max_ms: 1e9, frame_hz: 1e4, device_pixel_ratio: 256.0, ..MouseContext::new(Viewport { width: 3000.0, height: 3000.0 }) };
    let mut lifts = 0;
    for seed in 0..50u64 {
        let p = plan(&persona, &ctx, Point { x: 100.0, y: 2900.0 }, Point { x: 2900.0, y: 100.0 }, seed);
        for w in p.steps.windows(2).filter(|w| w[1].rest && w[1].at_ms - w[0].at_ms >= 200.0) {
            let moved = (w[1].x - w[0].x).abs().max((w[1].y - w[0].y).abs());
            assert!(moved >= 0.25, "seed {seed}: the first report after a lift moved {moved} px");
            lifts += 1;
        }
    }
    assert!(lifts > 0);
}
