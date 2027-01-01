//! Scroll plans (spec 5.6) on a test calibration; the real tables come from the stand (Э3, Э6).

use ombra_humanize::persona::ScrollDevice;
use ombra_humanize::scroll::{plan_scroll, table_for, Phase, ScrollTable, TrackpadTable, WheelStep, WheelTable, MAX_SCROLL_PX, MIN_BURST_PAUSE_MS};
use ombra_humanize::{Os, Persona, PlanError, Preset};

fn table() -> ScrollTable {
    ScrollTable {
        wheel: WheelTable {
            notch_px: 100.0,
            burst_events: vec![2.0, 5.0],
            event_ticks: vec![vec![1.0, 1.0], vec![1.0, 1.0], vec![3.0, 6.0]],
            event_interval_ms: vec![20.0, 50.0],
            burst_pause: vec![300.0, 300.0],
        },
        trackpad: TrackpadTable {
            event_interval_ms: vec![16.0, 16.0],
            stroke_px: (200.0, 500.0),
            stroke_duration: vec![90.0, 160.0],
            momentum_decay: 0.92,
            momentum_min_px: 1.0,
            momentum_share: 1.0,
            stroke_pause: vec![250.0, 250.0],
            integer_deltas: false,
        },
    }
}

fn persona(device: ScrollDevice) -> Persona {
    let mut p = Persona::from_seed(1, Os::Macos);
    p.scroll.device = device;
    p
}

fn sums(steps: &[WheelStep]) -> (f64, f64) {
    steps.iter().fold((0.0, 0.0), |(x, y), s| (x + s.delta_x, y + s.delta_y))
}

#[test]
fn a_wheel_turns_whole_notches() {
    let wheel = persona(ScrollDevice::Wheel);
    for (dx, dy, notches_x, notches_y) in [(0.0, 530.0, 0, 5), (0.0, -250.0, 0, -3), (40.0, 0.0, 1, 0), (-120.0, 260.0, -1, 3)] {
        let steps = plan_scroll(&wheel, Preset::Default, &table(), dx, dy, 1).unwrap();
        assert_eq!(sums(&steps), (100.0 * notches_x as f64, 100.0 * notches_y as f64), "({dx}, {dy})");
        assert!(steps.iter().all(|s| s.phase == Phase::None && s.momentum_phase == Phase::None));
        assert!(steps.iter().all(|s| s.ticks >= 1 && (s.delta_x == 0.0) != (s.delta_y == 0.0) && (s.delta_x.abs() + s.delta_y.abs()) == 100.0 * f64::from(s.ticks)));
        assert!(steps.windows(2).all(|w| w[1].at_ms > w[0].at_ms));
        assert_eq!(steps[0].at_ms, 0.0);
    }
}

/// A flick (Э6в): a detent an event, the first two a tick each, the later ones the ticks of their
/// place (3-6 here), at most `burst_events` detents 20-50 ms apart; flicks split at the pauses.
#[test]
fn a_flick_speeds_up_in_its_ticks() {
    let wheel = persona(ScrollDevice::Wheel);
    let (mut flicks, mut later) = (0, Vec::new());
    for seed in 0..300u64 {
        let steps = plan_scroll(&wheel, Preset::Default, &table(), 0.0, 1500.0, seed).unwrap();
        assert_eq!(steps.iter().map(|s| s.ticks).sum::<u32>(), 15, "seed {seed}");
        let gaps: Vec<f64> = steps.windows(2).map(|w| w[1].at_ms - w[0].at_ms).collect();
        assert!(gaps.iter().all(|g| (20.0..=50.0).contains(g) || *g >= MIN_BURST_PAUSE_MS), "seed {seed}: {gaps:?}");
        let mut start = 0;
        for i in 1..=steps.len() {
            if i == steps.len() || gaps[i - 1] > 150.0 {
                let flick = &steps[start..i];
                flicks += 1;
                assert!(flick.len() <= 5 && flick[0].ticks == 1, "seed {seed}: {flick:?}");
                // The 2nd detent is a tick unless it ends the request or its flick and takes the rest.
                assert!(flick.iter().skip(1).take(1).all(|s| s.ticks <= 2), "seed {seed}: {flick:?}");
                later.extend(flick.iter().skip(2).map(|s| s.ticks));
                start = i;
            }
        }
    }
    assert!(flicks > 600, "1500 px in flicks of 2-5 detents: several flicks per scroll");
    assert!(later.iter().all(|t| (1..=7).contains(t)), "later detents: the place's 3-6 ticks, one more for the rest");
    assert!(later.iter().sum::<u32>() as f64 / later.len() as f64 > 3.0, "a flick speeds up in its ticks");
}

#[test]
fn a_trackpad_lands_exactly_with_phases() {
    let trackpad = persona(ScrollDevice::Trackpad);
    for (dx, dy) in [(0.0, 1234.5), (0.0, -80.0), (300.0, -400.0), (7.0, 0.0)] {
        let steps = plan_scroll(&trackpad, Preset::Default, &table(), dx, dy, 3).unwrap();
        let (sx, sy) = sums(&steps);
        assert!((sx - dx).abs() < 1e-9 && (sy - dy).abs() < 1e-9, "({dx}, {dy}) -> ({sx}, {sy})");
        for s in &steps {
            assert!((s.delta_x * dy - s.delta_y * dx).abs() < 1e-9, "direction kept");
        }
        // Per stroke: Began, Changed…, Ended; then momentum Began, Changed…, Ended.
        let phases: String = steps
            .iter()
            .map(|s| match (s.phase, s.momentum_phase) {
                (Phase::Began, Phase::None) => 'B',
                (Phase::Changed, Phase::None) => 'c',
                (Phase::Ended, Phase::None) => 'E',
                (Phase::None, Phase::Began) => 'm',
                (Phase::None, Phase::Changed) => 'n',
                (Phase::None, Phase::Ended) => 'M',
                other => panic!("{other:?}"),
            })
            .collect();
        assert!(phases.starts_with('B'), "{phases}");
        for stroke in phases.split('B').skip(1) {
            let momentum = stroke.trim_start_matches('c').strip_prefix('E').unwrap_or_else(|| panic!("{phases}"));
            let ok = momentum.is_empty() || (momentum.starts_with('m') && momentum.ends_with('M') && momentum[1..momentum.len() - 1].chars().all(|c| c == 'n'));
            assert!(ok, "{phases}");
        }
        let momentum: Vec<f64> = steps.iter().filter(|s| s.momentum_phase == Phase::Changed).map(|s| s.delta_x.hypot(s.delta_y)).collect();
        assert!(!momentum.is_empty());
        assert!(steps.windows(2).all(|w| w[1].at_ms > w[0].at_ms));
    }
    for w in plan_scroll(&trackpad, Preset::Default, &table(), 0.0, 600.0, 4).unwrap().windows(2) {
        let decays = w[0].momentum_phase != Phase::None && w[1].momentum_phase == Phase::Changed;
        if decays {
            assert!(w[1].delta_y < w[0].delta_y, "momentum decays");
        }
    }
}

#[test]
fn nothing_to_scroll_and_bad_input() {
    for device in [ScrollDevice::Wheel, ScrollDevice::Trackpad] {
        assert!(plan_scroll(&persona(device), Preset::Default, &table(), 0.0, 0.0, 1).unwrap().is_empty());
        assert_eq!(plan_scroll(&persona(device), Preset::Default, &table(), f64::NAN, 1.0, 1), Err(PlanError::NonFinite));
        assert_eq!(plan_scroll(&persona(device), Preset::Default, &table(), 1.0, f64::INFINITY, 1), Err(PlanError::NonFinite));
    }
}

#[test]
fn presets_change_the_pace_not_the_distance() {
    for device in [ScrollDevice::Wheel, ScrollDevice::Trackpad] {
        let duration = |preset| -> f64 {
            (0..100u64).map(|s| plan_scroll(&persona(device), preset, &table(), 0.0, 2000.0, s).unwrap().last().unwrap().at_ms).sum()
        };
        assert!(duration(Preset::Fast) < duration(Preset::Default) && duration(Preset::Default) < duration(Preset::Careful), "{device:?}");
        let d = |preset| sums(&plan_scroll(&persona(device), preset, &table(), 0.0, 2000.0, 9).unwrap()).1;
        assert!((d(Preset::Fast) - d(Preset::Careful)).abs() < 1e-9);
    }
}

/// A request no person makes, or a table that would never end, is refused instead of hanging the
/// browser: the caller sends the event as it is.
#[test]
fn absurd_requests_and_unsound_tables_are_refused() {
    let broken: [fn(&mut ScrollTable); 10] = [
        |t| t.wheel.notch_px = 0.0,
        |t| t.wheel.burst_events = vec![2.0],
        |t| t.wheel.event_ticks = vec![vec![1.0, 1.0], vec![6.0, 3.0]],
        |t| t.trackpad.event_interval_ms = vec![0.0, 0.0],
        |t| t.trackpad.event_interval_ms = vec![16.0],
        |t| t.trackpad.event_interval_ms = vec![20.0, 10.0],
        |t| t.trackpad.stroke_px = (0.0, 0.0),
        |t| t.trackpad.momentum_decay = 1.0,
        |t| t.trackpad.momentum_min_px = 0.0,
        |t| t.trackpad.stroke_duration = vec![120.0, f64::INFINITY],
    ];
    for device in [ScrollDevice::Wheel, ScrollDevice::Trackpad] {
        let p = persona(device);
        for (dx, dy) in [(0.0, 1e12), (1.7e308, 1.7e308), (MAX_SCROLL_PX + 1.0, 0.0)] {
            assert_eq!(plan_scroll(&p, Preset::Default, &table(), dx, dy, 1), Err(PlanError::OutOfRange), "{device:?} ({dx}, {dy})");
        }
        assert!(plan_scroll(&p, Preset::Careful, &table(), -MAX_SCROLL_PX, MAX_SCROLL_PX, 1).is_ok(), "{device:?} at the cap");
        // The first three break the wheel half, the rest the trackpad half: only the persona of
        // that device is refused (the check is per device).
        for (i, f) in broken.iter().enumerate() {
            let mut t = table();
            f(&mut t);
            let broken_device = if i < 3 { ScrollDevice::Wheel } else { ScrollDevice::Trackpad };
            let planned = plan_scroll(&p, Preset::Default, &t, 0.0, 500.0, 1);
            if device == broken_device {
                assert_eq!(planned, Err(PlanError::OutOfRange), "{device:?} table {i}");
            } else {
                assert!(planned.is_ok(), "{device:?} table {i}");
            }
        }
    }
    // A sound table can still ask for an absurd plan: half-pixel ticks (20 000 of them, ~6 500 detents).
    let mut tiny = table();
    tiny.wheel.notch_px = 0.5;
    assert_eq!(plan_scroll(&persona(ScrollDevice::Wheel), Preset::Default, &tiny, 0.0, MAX_SCROLL_PX, 1), Err(PlanError::OutOfRange));
}

/// The device's events come at intervals drawn from the table's quantiles (evenly spaced in
/// probability, linear between them), not at one fixed rate: a person's trackpad reports at
/// 4-33 ms (stage Э6а). The finger stays down for the stroke's duration whatever the draws, and
/// equal quantiles give the one fixed rate.
#[test]
fn trackpad_events_come_at_the_tables_intervals() {
    let trackpad = persona(ScrollDevice::Trackpad);
    let mut t = table();
    t.trackpad.event_interval_ms = vec![4.0, 8.0, 8.5, 17.0];
    let (mut gaps, mut fingers) = (Vec::new(), Vec::new());
    for seed in 0..300u64 {
        let steps = plan_scroll(&trackpad, Preset::Default, &t, 0.0, 1500.0, seed).unwrap();
        for w in steps.windows(2) {
            // Within a finger phase or a momentum, not across the pause between strokes.
            if w[1].phase != Phase::Began && !(w[0].momentum_phase == Phase::Ended) {
                gaps.push(w[1].at_ms - w[0].at_ms);
            }
        }
        let mut began = 0.0;
        for s in &steps {
            match s.phase {
                Phase::Began => began = s.at_ms,
                Phase::Ended => fingers.push(s.at_ms - began),
                _ => {}
            }
        }
    }
    gaps.sort_by(f64::total_cmp);
    let q = |p: f64| gaps[((gaps.len() - 1) as f64 * p) as usize];
    assert!(gaps[0] >= 4.0 - 1e-9 && *gaps.last().unwrap() <= 17.0 + 1e-9, "{} {}", gaps[0], gaps.last().unwrap());
    assert!((q(1.0 / 3.0) - 8.0).abs() < 0.3 && (q(2.0 / 3.0) - 8.5).abs() < 0.3, "{} {}", q(1.0 / 3.0), q(2.0 / 3.0));
    assert!(q(0.1) < 6.0 && q(0.9) > 13.0, "{} {}", q(0.1), q(0.9));
    fingers.sort_by(f64::total_cmp);
    let median = fingers[fingers.len() / 2];
    assert!((median / 120.0 - 1.0).abs() < 0.1, "the finger is down {median} ms, the table says 120");
    // Equal quantiles: the one fixed rate of the old table.
    for seed in 0..50u64 {
        let steps = plan_scroll(&trackpad, Preset::Default, &table(), 0.0, 1500.0, seed).unwrap();
        for w in steps.windows(2) {
            if w[1].phase != Phase::Began && !(w[0].momentum_phase == Phase::Ended) {
                assert!((w[1].at_ms - w[0].at_ms - 16.0).abs() < 1e-9, "seed {seed}: {}", w[1].at_ms - w[0].at_ms);
            }
        }
    }
}

/// A macOS trackpad reports whole pixels (D22): with `integer_deltas` every delta is an integer, the
/// sum is the request rounded, and no finger event reports nothing.
#[test]
fn integer_deltas_land_on_the_request() {
    let mut t = table();
    t.trackpad.integer_deltas = true;
    let trackpad = persona(ScrollDevice::Trackpad);
    for (seed, (dx, dy)) in [(0.0, 600.0), (0.0, -1234.5), (300.0, -400.0), (7.0, 0.0)].into_iter().enumerate() {
        let steps = plan_scroll(&trackpad, Preset::Default, &t, dx, dy, seed as u64).unwrap();
        assert!(steps.iter().all(|s| s.delta_x.fract() == 0.0 && s.delta_y.fract() == 0.0), "({dx}, {dy})");
        let (sx, sy) = sums(&steps);
        assert!((sx - dx).abs() <= 0.5 && (sy - dy).abs() <= 0.5, "({dx}, {dy}) -> ({sx}, {sy})");
        for s in steps.iter().filter(|s| s.phase == Phase::Began || s.phase == Phase::Changed) {
            assert!(s.delta_x != 0.0 || s.delta_y != 0.0, "a finger event with nothing to report");
        }
    }
    // No event goes against the request, and none reports nothing (found on the stand: a -1 px
    // event in a series down, from the carry of the event before).
    for seed in 0..300u64 {
        let steps = plan_scroll(&trackpad, Preset::Default, &t, 0.0, 600.0, seed).unwrap();
        assert!(steps.iter().all(|s| s.delta_y >= 0.0 && s.delta_x == 0.0 && !s.delta_y.is_sign_negative()), "seed {seed}: {:?}", steps.iter().map(|s| s.delta_y).collect::<Vec<_>>());
        assert!(steps.iter().filter(|s| s.phase == Phase::Changed || s.momentum_phase == Phase::Changed).all(|s| s.delta_y > 0.0), "seed {seed}: an event with nothing to report");
    }
}

/// The analyzer of the stand splits bursts at gaps over 90 ms (D22): a planned pause never reads as
/// an interval of a burst, whatever the preset.
#[test]
fn burst_pauses_stay_over_the_analyzers_gap() {
    let mut t = table();
    t.wheel.burst_pause = vec![60.0, 60.0];
    let wheel = persona(ScrollDevice::Wheel);
    for seed in 0..50u64 {
        let steps = plan_scroll(&wheel, Preset::Fast, &t, 0.0, 2000.0, seed).unwrap();
        let gaps: Vec<f64> = steps.windows(2).map(|w| w[1].at_ms - w[0].at_ms).collect();
        let longest = t.wheel.event_interval_ms.last().unwrap() * 0.7;
        for g in gaps.iter().filter(|g| **g > longest) {
            assert!(*g >= MIN_BURST_PAUSE_MS - 1e-6, "seed {seed}: a pause of {g} ms");
        }
    }
}

/// The recording never had a flick shorter than two ticks (1 + 1), so the planner leaves none at the
/// end of a request: a rest under two goes with the flick before it (D43). The ticks land on the
/// request, and no flick has more detents than the table's most.
#[test]
fn no_wheel_flick_is_left_shorter_than_the_recorded_minimum() {
    let wheel = persona(ScrollDevice::Wheel);
    for events in [vec![2.0, 5.0], vec![1.0, 1.0], vec![3.0, 3.0], vec![2.0, 6.0]] {
        let mut t = table();
        let most = *events.last().unwrap() as usize;
        t.wheel.burst_events = events;
        // Pauses far longer than any gap of a flick, so the split below is exact.
        t.wheel.burst_pause = vec![2000.0, 2000.0];
        for notches in [1u32, 2, 3, 4, 5, 6, 7, 8, 9, 11, 13, 23, 24, 25, 26, 37, 44, 45, 46, 47] {
            for seed in 0..500u64 {
                let steps = plan_scroll(&wheel, Preset::Default, &t, 0.0, 100.0 * f64::from(notches), seed).unwrap();
                let mut flicks: Vec<Vec<u32>> = vec![vec![steps[0].ticks]];
                for w in steps.windows(2) {
                    if w[1].at_ms - w[0].at_ms > 500.0 {
                        flicks.push(Vec::new());
                    }
                    flicks.last_mut().unwrap().push(w[1].ticks);
                }
                assert_eq!(flicks.iter().flatten().sum::<u32>(), notches, "seed {seed}");
                assert!(flicks.last().unwrap().iter().sum::<u32>() >= notches.min(2), "{notches} notches, seed {seed}: {flicks:?}");
                assert!(flicks.iter().all(|f| f.len() <= most), "{notches} notches, seed {seed}: {flicks:?}");
            }
        }
    }
}

/// One unsound half leaves the other device planned (D22 asked for a check per device).
#[test]
fn soundness_is_checked_per_device() {
    let mut t = table();
    t.wheel.notch_px = 0.0;
    assert!(!t.is_sound() && !t.wheel.is_sound() && t.trackpad.is_sound());
    assert_eq!(plan_scroll(&persona(ScrollDevice::Wheel), Preset::Default, &t, 0.0, 500.0, 1), Err(PlanError::OutOfRange));
    assert!(plan_scroll(&persona(ScrollDevice::Trackpad), Preset::Default, &t, 0.0, 500.0, 1).is_ok());
}

/// The table the crate ships for macOS is the stand's reference and sound; the other OSes have none
/// yet (stage Э7); a file with a missing half says which.
#[test]
fn the_shipped_table_parses_and_a_missing_half_is_named() {
    let table = table_for(Os::Macos).expect("the macOS table");
    assert!(table.is_sound() && table.trackpad.integer_deltas);
    let reference = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/data/scroll-macos.json")).unwrap();
    // Pinned against the measured macOS calibration table (len + FNV-1a 64-bit digest).
    assert_eq!(reference.len(), 10792, "data/scroll-macos.json length drifted from reference calibration");
    assert_eq!(ombra_humanize::rng::fnv1a(&reference), 0x25de_7ff7_bdff_296b, "data/scroll-macos.json digest drifted from reference calibration");
    assert_eq!(&ScrollTable::from_json(&reference).unwrap(), table, "data/scroll-macos.json does not round-trip");
    for os in [Os::Windows, Os::Linux] {
        assert!(table_for(os).unwrap_err().contains("none for"), "{os:?}");
    }
    let err = ScrollTable::from_json(r#"{"wheel": null, "trackpad": null}"#).unwrap_err();
    assert!(err.contains("no wheel half"), "{err}");
    assert!(ScrollTable::from_json("{").unwrap_err().starts_with("scroll table:"));
    let steps = plan_scroll(&persona(ScrollDevice::Trackpad), Preset::Default, table, 0.0, 600.0, 5).unwrap();
    assert!((sums(&steps).1 - 600.0).abs() <= 0.5 && steps.iter().all(|s| s.delta_y.fract() == 0.0));
    // The shipped trackpad begins a stroke with events under a pixel: none of them goes against the
    // request once rounded (the stand saw a -1 px event in a series down).
    for seed in 0..500u64 {
        for (dx, dy) in [(0.0, 600.0), (0.0, -600.0), (300.0, 0.0), (250.0, -250.0)] {
            let steps = plan_scroll(&persona(ScrollDevice::Trackpad), Preset::Default, table, dx, dy, seed).unwrap();
            assert!(steps.iter().all(|s| s.delta_x * dx >= 0.0 && s.delta_y * dy >= 0.0), "seed {seed} ({dx}, {dy}): {:?}", steps.iter().map(|s| (s.delta_x, s.delta_y)).collect::<Vec<_>>());
            let (sx, sy) = sums(&steps);
            assert!((sx - dx).abs() <= 0.5 && (sy - dy).abs() <= 0.5, "seed {seed}: ({sx}, {sy})");
        }
    }
}

/// Stage Э6б: a share of a trackpad's strokes end on the finger's lift with no momentum, as 6 of the
/// owner's 42 did; the table says how many.
#[test]
fn some_strokes_end_on_the_lift() {
    let mut t = table();
    t.trackpad.momentum_share = 0.75;
    let persona = persona(ScrollDevice::Trackpad);
    let lifted = (0..2000u64)
        .filter(|&seed| {
            let steps = plan_scroll(&persona, Preset::Default, &t, 0.0, 100.0, seed).unwrap();
            !steps.iter().any(|s| s.momentum_phase != Phase::None)
        })
        .count();
    assert!((400..=600).contains(&lifted), "{lifted} of 2000 single-stroke series ended on the lift at a share of 0.75");
    for share in [-0.1, 1.5, f64::NAN] {
        t.trackpad.momentum_share = share;
        assert!(!t.is_sound(), "a share of {share} is no table");
    }
}

fn macos_table() -> &'static ScrollTable {
    table_for(Os::Macos).expect("the macOS table")
}

fn wheel_steps(table: &ScrollTable, px: f64, seed: u64) -> Vec<WheelStep> {
    plan_scroll(&persona(ScrollDevice::Wheel), Preset::Default, table, 0.0, px, seed).unwrap()
}

#[test]
fn a_small_wheel_request_is_one_flick() {
    // Review Focus 1 of Э6в: 42-84 px is one or two ticks; the plan ends on the detent that carries
    // them, with no empty flick and no pause.
    let table = macos_table();
    for px in [42.0, 60.0, 84.0] {
        for seed in 0..50 {
            let steps = wheel_steps(table, px, seed);
            let want = (px / table.wheel.notch_px).round() as u32;
            assert_eq!(steps.iter().map(|s| s.ticks).sum::<u32>(), want, "{px} px seed {seed}");
            assert!(steps.iter().all(|s| s.ticks >= 1), "{px} px seed {seed}: {steps:?}");
            assert!(steps.len() <= 2, "{px} px seed {seed}: {steps:?}");
            let gaps: Vec<f64> = steps.windows(2).map(|w| w[1].at_ms - w[0].at_ms).collect();
            assert!(gaps.iter().all(|g| *g < MIN_BURST_PAUSE_MS), "{px} px seed {seed}: a pause in {gaps:?}");
        }
    }
}
