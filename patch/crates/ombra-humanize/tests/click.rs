//! M-06 on plans: aim spread, pause and hold distributions match the persona.

mod common;

use common::{ks_lognormal_p, ks_p_value, ks_statistic};
use ombra_humanize::click::{plan_click, plan_double_click, plan_drag, plan_second_click, ClickOptions, DOUBLE_CLICK_MAX_MS, DRAG_PAUSE};
use ombra_humanize::persona::LogNormal;
use ombra_humanize::{Os, Persona, Point, Preset};

const TARGET: Point = Point { x: 400.0, y: 300.0 };

#[test]
fn pause_and_hold_follow_the_persona() {
    let persona = Persona::from_seed(21, Os::Macos);
    for preset in [Preset::Default, Preset::Careful, Preset::Fast] {
        let plans: Vec<_> = (0..3000u64).map(|s| plan_click(&persona, preset, TARGET, &ClickOptions::default(), s)).collect();
        let t = preset.time_mult();
        let pre: Vec<f64> = plans.iter().map(|p| p.pre_press_ms).collect();
        let hold: Vec<f64> = plans.iter().map(|p| p.hold_ms).collect();
        let c = &persona.click;
        assert!(ks_lognormal_p(&pre, c.pre_click.median * t, c.pre_click.sigma) > 0.01, "{preset:?} pre-press");
        assert!(ks_lognormal_p(&hold, c.hold.median * t, c.hold.sigma) > 0.01, "{preset:?} hold");
    }
}

#[test]
fn aim_is_spread_but_stays_within_the_radius() {
    let persona = Persona::from_seed(22, Os::Macos);
    let plans: Vec<_> = (0..3000u64).map(|s| plan_click(&persona, Preset::Default, TARGET, &ClickOptions::default(), s)).collect();
    let offsets: Vec<(f64, f64)> = plans.iter().map(|p| (p.aim.x - TARGET.x, p.aim.y - TARGET.y)).collect();
    assert!(offsets.iter().all(|(x, y)| (x * x + y * y).sqrt() <= 3.0 + 1e-12));
    let off_center = offsets.iter().filter(|(x, y)| (x * x + y * y).sqrt() > 0.3).count();
    assert!(off_center > 2700, "only {off_center} of 3000 aims left the centre");
    let mean_x = offsets.iter().map(|o| o.0).sum::<f64>() / 3000.0;
    assert!(mean_x.abs() < 0.1, "aim is biased: {mean_x}");
    // The distance follows the persona's Gaussian truncated to the disc (a truncated Rayleigh).
    let (sigma, r) = (persona.click.aim_sigma_px, 3.0);
    let radii: Vec<f64> = offsets.iter().map(|(x, y)| x.hypot(*y)).collect();
    let cdf = |d: f64| (1.0 - (-d * d / (2.0 * sigma * sigma)).exp()) / (1.0 - (-r * r / (2.0 * sigma * sigma)).exp());
    assert!(ks_p_value(ks_statistic(&radii, cdf), radii.len()) > 0.01, "aim distance is not the persona's truncated Gaussian");
    // A small radius is still a spread, never a fallback onto the client's point.
    let tight = ClickOptions { aim_radius_px: 0.5, ..ClickOptions::default() };
    let mut wide = persona.clone();
    wide.click.aim_sigma_px = 4.0;
    assert!((0..2000u64).all(|s| plan_click(&wide, Preset::Default, TARGET, &tight, s).aim != TARGET));
    let exact = ClickOptions { aim: false, ..ClickOptions::default() };
    assert_eq!(plan_click(&persona, Preset::Default, TARGET, &exact, 1).aim, TARGET);
    let zero = ClickOptions { aim_radius_px: 0.0, ..ClickOptions::default() };
    assert_eq!(plan_click(&persona, Preset::Default, TARGET, &zero, 1).aim, TARGET);
}

#[test]
fn drift_is_rare_and_one_pixel() {
    let persona = Persona::from_seed(23, Os::Macos);
    let plans: Vec<_> = (0..5000u64).map(|s| plan_click(&persona, Preset::Default, TARGET, &ClickOptions::default(), s)).collect();
    let drifts: Vec<_> = plans.iter().filter_map(|p| p.drift.map(|d| (p, d))).collect();
    let share = drifts.len() as f64 / plans.len() as f64;
    assert!((share - persona.click.drift_p).abs() < 0.015, "drift share {share} vs {}", persona.click.drift_p);
    for (p, d) in drifts {
        assert_eq!((d.to.x - p.aim.x).abs() + (d.to.y - p.aim.y).abs(), 1.0);
        assert!(d.at_ms >= 0.2 * p.hold_ms && d.at_ms <= 0.8 * p.hold_ms, "drift at {} of {}", d.at_ms, p.hold_ms);
    }
}

#[test]
fn double_click_stays_fast_and_close() {
    let persona = Persona::from_seed(24, Os::Macos);
    let c = &persona.click;
    for preset in [Preset::Default, Preset::Careful] {
        let t = preset.time_mult();
        let plans: Vec<_> = (0..2000u64).map(|s| plan_double_click(&persona, preset, TARGET, &ClickOptions::default(), s)).collect();
        let gaps: Vec<f64> = plans.iter().map(|d| d.gap_ms).collect();
        assert!(ks_lognormal_p(&gaps, c.double_click.median * t, c.double_click.sigma) > 0.01, "{preset:?} gap");
        let holds: Vec<f64> = plans.iter().map(|d| d.second_hold_ms).collect();
        assert!(ks_lognormal_p(&holds, c.hold.median * t, c.hold.sigma) > 0.01, "{preset:?} second hold");
        let mut moved = 0;
        for d in &plans {
            let step = (d.second_aim.x - d.first.aim.x).hypot(d.second_aim.y - d.first.aim.y);
            assert!(step <= 2.0 + 1e-12, "{preset:?}: second click {step} px from the first");
            assert!((d.second_aim.x - TARGET.x).hypot(d.second_aim.y - TARGET.y) <= 3.0 + 1e-12, "second click leaves the aim radius");
            assert!(d.first.drift.is_none());
            moved += usize::from(step > 0.0);
        }
        assert!(moved > 1000, "{preset:?}: only {moved} of 2000 second clicks moved");
    }
    // Press to press stays under the OS double-click interval where a persona's tails reach past
    // it: the first hold and the gap together, never the gap alone.
    for seed in 0..50u64 {
        let p = Persona::from_seed(seed, Os::Macos);
        for s in 0..300u64 {
            let d = plan_double_click(&p, Preset::Careful, TARGET, &ClickOptions::default(), s);
            assert!(d.gap_ms >= 30.0, "persona {seed}: gap {}", d.gap_ms);
            assert!(d.first.hold_ms + d.gap_ms <= DOUBLE_CLICK_MAX_MS, "persona {seed}: press to press {}", d.first.hold_ms + d.gap_ms);
        }
    }
    // Aiming off: both clicks on the client's point.
    for options in [ClickOptions { aim: false, ..ClickOptions::default() }, ClickOptions { aim_radius_px: 0.0, ..ClickOptions::default() }] {
        let d = plan_double_click(&persona, Preset::Default, TARGET, &options, 3);
        assert_eq!((d.first.aim, d.second_aim), (TARGET, TARGET));
    }
}

/// The browser runs a first click before it knows a second will come: the second is planned from
/// where the first landed and how long it was held, and stays within the double-click bounds.
#[test]
fn a_second_click_follows_the_first_that_ran() {
    let persona = Persona::from_seed(26, Os::Macos);
    for s in 0..2000u64 {
        let first = plan_click(&persona, Preset::Default, TARGET, &ClickOptions::default(), s);
        let second = plan_second_click(&persona, Preset::Default, TARGET, first.aim, first.hold_ms, &ClickOptions::default(), s);
        assert!(second.gap_ms >= 30.0);
        assert!(first.hold_ms + second.gap_ms <= DOUBLE_CLICK_MAX_MS || second.gap_ms == 30.0, "seed {s}");
        assert!((second.aim.x - first.aim.x).hypot(second.aim.y - first.aim.y) <= 2.0 + 1e-12);
        assert!((second.aim.x - TARGET.x).hypot(second.aim.y - TARGET.y) <= 3.0 + 1e-12);
    }
    let exact = ClickOptions { aim: false, ..ClickOptions::default() };
    assert_eq!(plan_second_click(&persona, Preset::Default, TARGET, TARGET, 80.0, &exact, 1).aim, TARGET);
}

/// A first hold that leaves no room for the shortest gap (or is no number at all) gets the shortest
/// gap: an empty window would make f64::clamp panic, which aborts the browser across cxx.
#[test]
fn a_first_hold_past_the_interval_gets_the_shortest_gap() {
    let persona = Persona::from_seed(26, Os::Macos);
    for first_hold_ms in [420.0, 500.0, 1e9, f64::NAN] {
        let second = plan_second_click(&persona, Preset::Default, TARGET, TARGET, first_hold_ms, &ClickOptions::default(), 1);
        assert_eq!(second.gap_ms, 30.0, "first hold {first_hold_ms}");
    }
}

/// A persona whose holds often pass what a double click leaves room for: the first hold is drawn
/// again under the cap, so press to press stays under the interval.
#[test]
fn a_long_holding_persona_keeps_double_clicks_within_the_interval() {
    let mut persona = Persona::from_seed(26, Os::Macos);
    persona.click.hold = LogNormal { median: 300.0, sigma: 0.5 };
    for s in 0..2000u64 {
        let d = plan_double_click(&persona, Preset::Default, TARGET, &ClickOptions::default(), s);
        assert!(d.first.hold_ms <= 420.0, "seed {s}: first hold {}", d.first.hold_ms);
        assert!(d.first.hold_ms + d.gap_ms <= DOUBLE_CLICK_MAX_MS, "seed {s}: press to press {}", d.first.hold_ms + d.gap_ms);
    }
}

/// The second click follows the first only where the first landed near the target. A first click
/// outside the aim radius (the client's second press came from somewhere else) gives it nothing to
/// stay near: the second aims around the target, inside the aim radius, and exactly at it when
/// aiming is off.
#[test]
fn a_second_click_far_from_the_first_aims_at_the_target() {
    let target = Point { x: 500.0, y: 500.0 };
    let options = ClickOptions::default();
    let exact = ClickOptions { aim: false, ..options };
    // 566 px away, and 0.5 px outside the aim radius.
    for first_aim in [Point { x: 100.0, y: 100.0 }, Point { x: target.x + options.aim_radius_px + 0.5, y: target.y }] {
        for seed in [26u64, 27, 28] {
            let persona = Persona::from_seed(seed, Os::Macos);
            for s in 0..300u64 {
                let second = plan_second_click(&persona, Preset::Default, target, first_aim, 80.0, &options, s);
                let off = (second.aim.x - target.x).hypot(second.aim.y - target.y);
                assert!(off <= options.aim_radius_px + 1e-12, "persona {seed}, first aim {first_aim:?}, seed {s}: {off} px from the target");
                let second = plan_second_click(&persona, Preset::Default, target, first_aim, 80.0, &exact, s);
                assert_eq!(second.aim, target, "persona {seed}, first aim {first_aim:?}, seed {s}: aiming off");
            }
        }
    }
}

/// The browser rounds the first click's aim to the device's 1/256 px grid before it plans the
/// second, which can put an aim drawn inside the radius a hair outside it (3.00009 px seen on the
/// stand). That first click still landed near the target: the second stays within 2 px of it.
#[test]
fn a_first_aim_a_hair_past_the_radius_is_still_near() {
    let options = ClickOptions::default();
    let r = options.aim_radius_px;
    for first_aim in [Point { x: TARGET.x + r + 0.003, y: TARGET.y }, Point { x: TARGET.x + 2.15625, y: TARGET.y + 2.0859375 }] {
        for seed in [26u64, 27, 28] {
            let persona = Persona::from_seed(seed, Os::Macos);
            for s in 0..300u64 {
                let second = plan_second_click(&persona, Preset::Default, TARGET, first_aim, 80.0, &options, s);
                let step = (second.aim.x - first_aim.x).hypot(second.aim.y - first_aim.y);
                assert!(step <= 2.0 + 1e-12, "persona {seed}, first aim {first_aim:?}, seed {s}: second click {step} px from the first");
            }
        }
    }
}

#[test]
fn drag_waits_after_the_press_and_moves_slower() {
    let persona = Persona::from_seed(25, Os::Macos);
    for s in 0..500u64 {
        let d = plan_drag(&persona, Preset::Default, s);
        assert!(d.after_press_ms > 0.0);
        assert_eq!(d.speed_mult, persona.click.drag_speed_mult);
        assert!((1.2..=1.7).contains(&d.speed_mult));
    }
    // The pause varies and scales with the preset.
    let pauses = |preset: Preset| (0..500u64).map(|s| plan_drag(&persona, preset, s).after_press_ms).collect::<Vec<f64>>();
    let (default, careful) = (pauses(Preset::Default), pauses(Preset::Careful));
    // Stage Э6б: the owner's drags start moving 3.9–129 ms after the press (median 9 ms), not 100–300.
    assert!(ks_lognormal_p(&default, DRAG_PAUSE.median, DRAG_PAUSE.sigma) > 0.01, "the drag pause is not DRAG_PAUSE");
    assert!(default.iter().zip(&careful).all(|(d, c)| (c - 1.25 * d).abs() < 1e-9));
    assert_eq!(plan_click(&persona, Preset::Default, TARGET, &ClickOptions::default(), 5), plan_click(&persona, Preset::Default, TARGET, &ClickOptions::default(), 5));
}
