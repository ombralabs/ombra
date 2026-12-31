//! Retiming of `Input.dispatchKeyEvent` (spec 6.4, K-05 on the planner side).

mod common;

use common::ks_lognormal_p;
use ombra_humanize::keyboard::Retimer;
use ombra_humanize::{Os, Persona, Preset};

/// A Puppeteer-like client: each command right after the previous answer.
fn eager_client(retimer: &mut Retimer, keys: usize) -> Vec<(f64, f64)> {
    let mut now = 0.0;
    (0..keys)
        .map(|_| {
            let down = retimer.key_down(now);
            let up = retimer.key_up(down + 0.3);
            now = up + 0.3;
            (down, up)
        })
        .collect()
}

#[test]
fn an_eager_client_gets_the_personas_rhythm() {
    let persona = Persona::from_seed(1, Os::Macos);
    for preset in [Preset::Default, Preset::Careful, Preset::Fast] {
        let strokes = eager_client(&mut Retimer::new(&persona, preset, 7), 3000);
        let t = preset.time_mult();
        let dwell: Vec<f64> = strokes.iter().map(|(d, u)| u - d).collect();
        let k = &persona.keyboard;
        assert!(ks_lognormal_p(&dwell, k.dwell.median * t, k.dwell.sigma) > 0.01, "{preset:?} holds");
        let flight: Vec<f64> = strokes.windows(2).map(|w| w[1].0 - w[0].1).collect();
        let flight_median = (1000.0 / k.keys_per_sec - k.dwell.median).max(30.0) * t;
        assert!(ks_lognormal_p(&flight, flight_median, k.iki_sigma) > 0.01, "{preset:?} flights");
        assert!(strokes.windows(2).all(|w| w[1].0 > w[0].1), "no rollover in this mode");
    }
}

#[test]
fn a_slow_client_is_not_delayed() {
    let persona = Persona::from_seed(2, Os::Macos);
    let mut retimer = Retimer::new(&persona, Preset::Default, 1);
    let mut now = 0.0;
    for _ in 0..100 {
        assert_eq!(retimer.key_down(now), now);
        now += 2000.0;
        assert_eq!(retimer.key_up(now), now);
        now += 2000.0;
    }
}

#[test]
fn dispatch_never_reorders_or_runs_early() {
    let persona = Persona::from_seed(3, Os::Macos);
    let mut retimer = Retimer::new(&persona, Preset::Default, 2);
    // Shift held over two keys, everything sent at once.
    let mut last = 0.0;
    for (i, down) in [true, true, false, true, false, false].into_iter().enumerate() {
        let now = i as f64;
        let at = if down { retimer.key_down(now) } else { retimer.key_up(now) };
        assert!(at >= now && at >= last, "event {i} at {at} after {last}");
        last = at;
    }
}

/// A fast typist with long holds would have no flight at all: the floor keeps one.
#[test]
fn the_flight_never_drops_below_its_floor() {
    let mut persona = Persona::from_seed(1, Os::Macos);
    persona.keyboard.keys_per_sec = 9.0;
    persona.keyboard.dwell.median = 130.0;
    for preset in [Preset::Default, Preset::Careful, Preset::Fast] {
        let strokes = eager_client(&mut Retimer::new(&persona, preset, 9), 3000);
        let flight: Vec<f64> = strokes.windows(2).map(|w| w[1].0 - w[0].1).collect();
        assert!(ks_lognormal_p(&flight, 30.0 * preset.time_mult(), persona.keyboard.iki_sigma) > 0.01, "{preset:?} flights");
    }
}

/// A typing plan's keys went out another way: the next retimed key keeps the rhythm after them.
#[test]
fn follow_keeps_the_rhythm_after_a_typed_key() {
    let persona = Persona::from_seed(4, Os::Macos);
    let mut retimer = Retimer::new(&persona, Preset::Default, 3);
    retimer.follow(1000.0, 1090.0);
    let down = retimer.key_down(1091.0);
    assert!(down >= 1090.0 + 30.0, "a flight after the typed key's keyup, at least the floor: {down}");
    let up = retimer.key_up(down + 0.3);
    assert!(up > down, "and a hold after the retimed keydown");
}
