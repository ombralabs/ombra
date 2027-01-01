//! P-02 (variety and coverage of the priors) and stability of the seed → persona derivation.

use ombra_humanize::persona::{Movement, MovementTraits, ScrollDevice, TrackpadMovement, AFFINITY_SIGMA};
use ombra_humanize::{Os, Persona};
use serde_json::Value;
use std::collections::HashSet;

fn close(a: &Value, b: &Value, path: &str) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{path}: fields");
            for (k, v) in x {
                close(v, &y[k], &format!("{path}.{k}"));
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{path}: length");
            for (i, (v, w)) in x.iter().zip(y).enumerate() {
                close(v, w, &format!("{path}[{i}]"));
            }
        }
        (Value::Number(x), Value::Number(y)) if x.is_f64() || y.is_f64() => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!((x - y).abs() <= 1e-12 * x.abs().max(1.0), "{path}: {x} vs {y}");
        }
        _ => assert_eq!(a, b, "{path}"),
    }
}

const GOLDEN_SEEDS: [u64; 3] = [0, 42, u64::MAX];

fn golden_line(seed: u64) -> Value {
    let p = Persona::from_seed(seed, Os::Macos);
    serde_json::json!({
        "persona": p,
        "affinity_head": &p.affinity_weights(2356)[..3],
        "digraphs_en_head": &p.digraph_multipliers("en-US", 40)[..3],
    })
}

/// Personas of fixed seeds do not change unless the generator changes on purpose (then bump
/// GENERATOR_VERSION), or gains a parameter whose stream is its own (the others keep their values);
/// either way regenerate tests/golden/personas.jsonl with `print_golden` below.
#[test]
fn golden_personas_are_stable() {
    let golden = include_str!("golden/personas.jsonl");
    assert_eq!(golden.lines().count(), GOLDEN_SEEDS.len());
    for (line, seed) in golden.lines().zip(GOLDEN_SEEDS) {
        let expected: Value = serde_json::from_str(line).unwrap();
        close(&golden_line(seed), &expected, &format!("seed {seed}"));
    }
}

/// `cargo test --release --test persona print_golden -- --ignored --nocapture 2>/dev/null | grep '^{' > tests/golden/personas.jsonl`
#[test]
#[ignore]
fn print_golden() {
    for seed in GOLDEN_SEEDS {
        println!("{}", serde_json::to_string(&golden_line(seed)).unwrap());
    }
}

#[test]
fn the_os_only_changes_the_os_and_the_pointing_device() {
    for seed in 0..200 {
        let mac = Persona::from_seed(seed, Os::Macos);
        for os in [Os::Windows, Os::Linux] {
            let mut other = Persona::from_seed(seed, os);
            assert_eq!(other.os, os);
            other.os = Os::Macos;
            // The OS picks the device (spec 7.3), and the device the movement priors (D61).
            other.scroll = mac.scroll.clone();
            other.mouse.movement = mac.mouse.movement.clone();
            assert_eq!(other, mac, "seed {seed}");
        }
    }
}

#[test]
fn same_seed_same_persona() {
    assert_eq!(Persona::from_seed(7, Os::Macos), Persona::from_seed(7, Os::Macos));
    let mut p7 = Persona::from_seed(7, Os::Macos);
    let mut p8 = Persona::from_seed(8, Os::Macos);
    p7.seed = 0;
    p8.seed = 0;
    assert_ne!(p7, p8);
}

/// Owner policy 2026-10-12: the measured owner is inside the population support.
#[test]
fn keyboard_priors_contain_the_owner() {
    let people: Vec<Persona> = (0..10_000u64)
        .map(|s| Persona::from_seed(s.wrapping_mul(0x9E37_79B9_7F4A_7C15), Os::Macos)).collect();
    let covers = |name: &str, low: f64, high: f64, get: &dyn Fn(&Persona) -> f64| {
        let min = people.iter().map(get).fold(f64::INFINITY, f64::min);
        let max = people.iter().map(get).fold(f64::NEG_INFINITY, f64::max);
        assert!(min <= low && max >= high, "{name}: [{min}, {max}] excludes owner [{low}, {high}]");
    };
    covers("keys_per_sec", 3.3344459007318523, 4.032258064516129, &|p| p.keyboard.keys_per_sec);
    covers("iki_sigma", 0.5262074670277805, 0.7001028687881304, &|p| p.keyboard.iki_sigma);
    covers("dwell.median", 85.90109804010923, 93.46470157994645, &|p| p.keyboard.dwell.median);
    covers("dwell.sigma", 0.17150667670607384, 0.23190727142988882, &|p| p.keyboard.dwell.sigma);
    // The crate's eligible denominator differs; it must at least reach the owner's low-overlap regime.
    covers("rollover", 0.011764705882352941, 0.03389830508474576, &|p| p.keyboard.rollover);
}

/// Every value lands in its range, the ranges are covered, means sit where the priors put them,
/// and 1000 seeds give 1000 different personas (P-02).
#[test]
fn thousand_personas_cover_the_priors() {
    let personas: Vec<Persona> = (0..1000u64).map(|s| Persona::from_seed(s.wrapping_mul(0x9E37_79B9_7F4A_7C15), Os::Macos)).collect();
    // Each persona with seed: 0 should be unique: the seed itself differs by construction, so we blank it to test the derived parameters.
    let unique: HashSet<String> = personas.iter().map(|p| {
        let mut p = p.clone();
        p.seed = 0;
        serde_json::to_string(&p).unwrap()
    }).collect();
    assert_eq!(unique.len(), personas.len());

    let check = |name: &str, low: f64, high: f64, get: &dyn Fn(&Persona) -> f64| {
        let values: Vec<f64> = personas.iter().map(get).collect();
        let (min, max) = values.iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(min >= low && max <= high, "{name}: [{min}, {max}] outside [{low}, {high}]");
        let span = high - low;
        assert!(min < low + 0.15 * span && max > high - 0.15 * span, "{name}: [{min}, {max}] does not cover [{low}, {high}]");
        values.iter().sum::<f64>() / values.len() as f64
    };
    let speed = check("speed_factor", 0.75, 1.35, &|p| p.mouse.speed_factor);
    assert!((speed - 1.0).abs() < 0.03, "speed_factor mean {speed}");
    let directness = check("directness", 0.4, 0.9, &|p| p.mouse.directness);
    assert!((directness - 0.65).abs() < 0.02, "directness mean {directness}");
    check("frequency_randomizer_ms", 0.0, 2.0, &|p| p.mouse.frequency_randomizer_ms);
    check("rest_zone.x", 0.35, 0.75, &|p| p.mouse.rest_zone.x);
    check("aim_sigma_px", 1.5, 4.0, &|p| p.click.aim_sigma_px);
    // Stage Э6б: the owner's sessions (pre-press 37.8–48.9 ms, log-sd 0.74–1.23; double click log-sd 0.12–0.42) fall
    // inside the ranges.
    check("pre_click.median", 30.0, 220.0, &|p| p.click.pre_click.median);
    check("pre_click.sigma", 0.3, 1.25, &|p| p.click.pre_click.sigma);
    check("hold.median", 60.0, 130.0, &|p| p.click.hold.median);
    check("double_click.median", 90.0, 180.0, &|p| p.click.double_click.median);
    check("double_click.sigma", 0.1, 0.45, &|p| p.click.double_click.sigma);
    check("drag_speed_mult", 1.2, 1.7, &|p| p.click.drag_speed_mult);
    let kps = check("keys_per_sec", 2.002002002002002, 11.627906976744185, &|p| p.keyboard.keys_per_sec);
    let centre = 6.2968096745235895;
    assert!((kps - centre).abs() < 0.25, "keys_per_sec mean {kps} vs Aalto {centre}");
    check("iki_sigma", 0.4045828656649969, 0.851337574337627, &|p| p.keyboard.iki_sigma);
    check("dwell_median", 60.642607826150915, 169.01606388901536, &|p| p.keyboard.dwell.median);
    check("dwell_sigma", 0.15682547005306466, 0.5337244173806087, &|p| p.keyboard.dwell.sigma);
    check("rollover_eligible", 0.0, 0.7945579640681536, &|p| p.keyboard.rollover);
    check("typo_rate", 0.0, 0.1338742183529251, &|p| p.keyboard.typo_rate);
    check("correction.median", 200.0, 500.0, &|p| p.keyboard.correction.median);
    check("word_pause_mult", 0.8740157480314961, 4.207677136702383, &|p| p.keyboard.word_pause_mult);
    check("thinking_pause_p", 0.0, 0.32187172653813173, &|p| p.keyboard.thinking_pause_p);
    // Stage Э6б, the owner's Command+V: focus to Command 274 and 734 ms (log-sd 0.39–0.49), Command to V 246 and 578 ms
    // (log-sd 0.31–0.39), Command's keyup less V's −38 and +41 ms (sd 17–18).
    check("first_key.median", 250.0, 750.0, &|p| p.keyboard.first_key.median);
    check("first_key.sigma", 0.2, 0.55, &|p| p.keyboard.first_key.sigma);
    check("paste.command_to_v.median", 150.0, 650.0, &|p| p.keyboard.paste.command_to_v.median);
    check("paste.command_to_v.sigma", 0.2, 0.45, &|p| p.keyboard.paste.command_to_v.sigma);
    check("paste.release_mean_ms", -60.0, 80.0, &|p| p.keyboard.paste.release_mean_ms);
    check("paste.release_sd_ms", 8.0, 30.0, &|p| p.keyboard.paste.release_sd_ms);
    let shift = check("shift_side_bias", 0.0, 1.0, &|p| p.keyboard.shift_side_bias);
    assert!((shift - 0.5).abs() < 0.03);
    check("idle.after.median", 8000.0, 20000.0, &|p| p.idle.after.median);
    check("idle.drift_px", 2.0, 6.0, &|p| p.idle.drift_px);
    assert!(personas.iter().all(Persona::is_sound), "a generated persona is unsound");

    // Rollover grows with typing speed (spec 6.3).
    let fast: Vec<&Persona> = personas.iter().filter(|p| p.keyboard.keys_per_sec > 7.0).collect();
    let slow: Vec<&Persona> = personas.iter().filter(|p| p.keyboard.keys_per_sec < 4.0).collect();
    let mean = |v: &[&Persona]| v.iter().map(|p| p.keyboard.rollover).sum::<f64>() / v.len() as f64;
    assert!(mean(&fast) > mean(&slow) + 0.1);
}

#[test]
fn scroll_device_follows_the_os() {
    let share = |os: Os| (0..2000u64).filter(|s| Persona::from_seed(*s, os).scroll.device == ScrollDevice::Trackpad).count() as f64 / 2000.0;
    assert!((share(Os::Macos) - 0.7).abs() < 0.04);
    assert!((share(Os::Windows) - 0.1).abs() < 0.03);
    assert!((share(Os::Linux) - 0.2).abs() < 0.03);
}

#[test]
fn expansions_are_stable_and_personal() {
    let a = Persona::from_seed(1, Os::Macos);
    let b = Persona::from_seed(2, Os::Macos);
    let w = a.affinity_weights(2356);
    assert_eq!(w.len(), 2356);
    assert_eq!(w, a.affinity_weights(2356));
    assert_ne!(w, b.affinity_weights(2356));
    assert!(w.iter().all(|v| v.is_finite() && *v > 0.0));
    let logs: Vec<f64> = w.iter().map(|v| v.ln()).collect();
    let sd = (logs.iter().map(|v| v * v).sum::<f64>() / logs.len() as f64).sqrt();
    assert!((sd - AFFINITY_SIGMA).abs() < 0.05, "log-weight sd {sd}");
    assert_eq!(a.affinity_weights(10), w[..10], "a longer dataset extends, never reshuffles");

    let en = a.digraph_multipliers("en-US", 40);
    assert_eq!(en.len(), 40);
    assert_ne!(en, a.digraph_multipliers("ru", 40));
    assert!(en.iter().all(|m| (0.6..1.6).contains(m)));
}

/// `Ombra.setHumanize` overrides go through JSON and back: the round trip is exact, and a value
/// out of its range (or an unknown field) is caught before it reaches a planner.
#[test]
fn a_persona_survives_json_and_overrides_are_checked() {
    let p = Persona::from_seed(42, Os::Macos);
    let json = serde_json::to_string(&p).unwrap();
    let back: Persona = serde_json::from_str(&json).unwrap();
    assert_eq!(back, p);
    let mut v: Value = serde_json::from_str(&json).unwrap();
    v["keyboard"]["typo_rate"] = Value::from(1.5);
    assert!(!serde_json::from_value::<Persona>(v.clone()).unwrap().is_sound());
    v["keyboard"]["typo_rate"] = Value::from(0.5);
    assert!(serde_json::from_value::<Persona>(v.clone()).unwrap().is_sound());
    v["keyboard"]["nope"] = Value::from(1);
    assert!(serde_json::from_value::<Persona>(v).is_err(), "an unknown field is refused");
}

/// A parameter, the owner's value of it, and where a persona keeps it.
type Owner<T> = (&'static str, f64, fn(&T) -> f64);

/// D61: the movement priors of each pointing device hold the owner's own movement — the stand's fit
/// of the owner's recordings (qa/humanize/reference/macos-humans.json, "fit" of mouse-75 and
/// trackpad-120): the owner is one of the people the personas are drawn around.
#[test]
fn movement_priors_hold_the_owner() {
    let personas: Vec<Persona> = (0..4000u64).map(|s| Persona::from_seed(s.wrapping_mul(0x9E37_79B9_7F4A_7C15), Os::Macos)).collect();
    let mice: Vec<MovementTraits> = personas.iter().filter_map(|p| match &p.mouse.movement { Movement::Mouse(m) => Some(m.clone()), _ => None }).collect();
    let pads: Vec<TrackpadMovement> = personas.iter().filter_map(|p| match &p.mouse.movement { Movement::Trackpad(t) => Some(t.clone()), _ => None }).collect();
    fn covers<T>(all: &[T], name: &str, owner: f64, get: &dyn Fn(&T) -> f64) {
        let (min, max) = all.iter().map(get).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
        assert!(min <= owner && owner <= max, "{name}: the owner's {owner} outside [{min}, {max}]");
    }
    let mouse: [Owner<MovementTraits>; 17] = [
        ("lead_p", 0.787, |m| m.lead_p),
        ("lead.median", 131.637, |m| m.lead.median),
        ("lead.sigma", 0.8163, |m| m.lead.sigma),
        ("lead_share.median", 0.0192, |m| m.lead_share.median),
        ("lead_stops", 0.6529, |m| m.lead_stops),
        ("primary.a", 5.6716, |m| m.primary.a),
        ("primary.b", -0.0305, |m| m.primary.b),
        ("primary.sigma", 0.4204, |m| m.primary.sigma),
        ("reach.mean", 0.9519, |m| m.reach.mean),
        ("reach.sd", 0.0865, |m| m.reach.sd),
        ("lateral", 0.0504, |m| m.lateral),
        ("correction.a", 4.3933, |m| m.correction.a),
        ("correction.b", 0.4315, |m| m.correction.b),
        ("correction.sigma", 0.6308, |m| m.correction.sigma),
        ("correction_stops", 0.7512, |m| m.correction_stops),
        ("dwell.median", 71.9499, |m| m.dwell.median),
        ("dwell.sigma", 0.4439, |m| m.dwell.sigma),
    ];
    for (name, owner, get) in mouse {
        covers(&mice, &format!("mouse {name}"), owner, &get);
    }
    let trackpad: [Owner<TrackpadMovement>; 8] = [
        ("stroke_scale", 909.43, |t| t.stroke_scale),
        ("clutch_scale", 31.45, |t| t.clutch_scale),
        ("duration.0", 4.7186, |t| t.duration[0]),
        ("peak_time.0", 3.8869, |t| t.peak_time[0]),
        ("tail_fraction.0", -1.5383, |t| t.tail_fraction[0]),
        ("overshoot.0", -1.0085, |t| t.overshoot[0]),
        ("lateral_noise.2", 0.8660, |t| t.lateral_noise[2]),
        ("microgap.2", 1.2534, |t| t.microgap[2]),
    ];
    for (name, owner, get) in trackpad {
        covers(&pads, &format!("trackpad {name}"), owner, &get);
    }
}

/// D61: a model and its device go together (the glue reports by the device); a covariance below the
/// Cholesky factor's diagonal may be negative.
#[test]
fn the_movement_model_goes_with_its_device() {
    let mut p = (0..).map(|s| Persona::from_seed(s, Os::Macos)).find(|p| matches!(p.mouse.movement, Movement::Trackpad(_))).unwrap();
    assert!(p.is_sound());
    let cholesky = |p: &mut Persona, i: usize, v: f64| {
        let Movement::Trackpad(tp) = &mut p.mouse.movement else { unreachable!() };
        tp.joint_cholesky[i] = v;
    };
    cholesky(&mut p, 2, -0.2);
    assert!(p.is_sound(), "a negative covariance of duration and width is a persona");
    cholesky(&mut p, 3, -0.2);
    assert!(!p.is_sound(), "a negative spread is not");
    cholesky(&mut p, 3, 0.2);
    let Movement::Trackpad(tp) = &mut p.mouse.movement else { unreachable!() };
    tp.clutch_scale = 1e308;
    assert!(!p.is_sound(), "a lift that overflows the plan's clock");
    let Movement::Trackpad(tp) = &mut p.mouse.movement else { unreachable!() };
    tp.clutch_scale = 40.0;
    p.scroll.device = ScrollDevice::Wheel;
    assert!(!p.is_sound(), "a trackpad's model on a wheel");
}

/// D61, the owner is one of the people: the mouse's priors reach the owner's values, but their
/// medians stay on cursory's own recordings.
#[test]
fn mouse_priors_centre_on_cursory() {
    let mice: Vec<MovementTraits> = (0..4000u64)
        .map(|s| Persona::from_seed(s.wrapping_mul(0x9E37_79B9_7F4A_7C15), Os::Macos))
        .filter_map(|p| match p.mouse.movement { Movement::Mouse(m) => Some(m), _ => None })
        .collect();
    let median = |get: &dyn Fn(&MovementTraits) -> f64| {
        let mut v: Vec<f64> = mice.iter().map(get).collect();
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    for (name, centre, got) in [
        ("lead_p", 0.59, median(&|m| m.lead_p)),
        ("primary.a", 5.34, median(&|m| m.primary.a)),
        ("primary.b", 0.038, median(&|m| m.primary.b)),
        ("reach.mean", 0.909, median(&|m| m.reach.mean)),
        ("correction.a", 4.229, median(&|m| m.correction.a)),
        ("correction.b", 0.372, median(&|m| m.correction.b)),
    ] {
        assert!((got - centre).abs() < 0.03 * centre.abs().max(0.3), "{name}: median {got}, cursory's {centre}");
    }
}

/// Overrides that would hold a key or a modifier for good: the paste chord's and the first key's
/// times stay within seconds (a release of 1e308 ms keeps Command down and the tab's input queue
/// blocked), and a mouse's sideways miss within the distance.
#[test]
fn overrides_that_hold_the_tab_are_refused() {
    let wheel = (0..).map(|s| Persona::from_seed(s, Os::Macos)).find(|p| matches!(p.mouse.movement, Movement::Mouse(_))).unwrap();
    let base = serde_json::to_value(&wheel).unwrap();
    let cases: [(&[&str], f64); 8] = [
        (&["keyboard", "first_key", "median"], 1e308),
        (&["keyboard", "first_key", "sigma"], 700.0),
        (&["keyboard", "paste", "command_to_v", "median"], 1e308),
        (&["keyboard", "paste", "command_to_v", "sigma"], 700.0),
        (&["keyboard", "paste", "release_mean_ms"], 1e308),
        (&["keyboard", "paste", "release_mean_ms"], -1e308),
        (&["keyboard", "paste", "release_sd_ms"], 1e308),
        (&["mouse", "movement", "mouse", "lateral"], 1e308),
    ];
    for (path, value) in cases {
        let mut v = base.clone();
        let field = path.iter().fold(&mut v, |v, k| &mut v[*k]);
        assert!(field.is_number(), "{path:?} is a field");
        *field = Value::from(value);
        assert!(!serde_json::from_value::<Persona>(v).unwrap().is_sound(), "{path:?} = {value:e}");
    }
}
