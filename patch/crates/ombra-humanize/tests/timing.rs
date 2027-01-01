//! Keystroke timing: pair classes, the persona's digraph signature, presets and pauses.

use ombra_humanize::keyboard::layout::{physical, EN_US, RU};
use ombra_humanize::keyboard::timing::{pair_class, PairClass, Rhythm};
use ombra_humanize::rng::Rng;
use ombra_humanize::{Os, Persona, Preset};

fn key(code: &str) -> &'static ombra_humanize::keyboard::layout::PhysicalKey {
    physical(code).unwrap()
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

#[test]
fn pairs_fall_into_their_classes() {
    assert_eq!(pair_class(key("KeyF"), key("KeyJ")), PairClass::Alternating);
    assert_eq!(pair_class(key("Space"), key("KeyF")), PairClass::Alternating);
    assert_eq!(pair_class(key("KeyA"), key("KeyS")), PairClass::SameHand);
    assert_eq!(pair_class(key("KeyF"), key("KeyR")), PairClass::SameFinger);
    assert_eq!(pair_class(key("KeyE"), key("KeyE")), PairClass::Repeat);
}

#[test]
fn class_ratios_follow_aalto() {
    let persona = Persona::from_seed(5, Os::Macos);
    let rhythm = Rhythm::new(&persona, Preset::Default, &[&EN_US]);
    let mut rng = Rng::new(1);
    let mut sample = |a: &str, b: &str| (0..20_000).map(|_| rhythm.interval(&mut rng, key(a), key(b), 1.0)).collect::<Vec<_>>();
    let base = 1000.0 / persona.keyboard.keys_per_sec;
    let log_sd = |v: &[f64]| {
        let m = v.iter().map(|x| x.ln()).sum::<f64>() / v.len() as f64;
        (v.iter().map(|x| (x.ln() - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
    };
    for (a, b, mult, spread) in [("KeyF", "KeyJ", 0.88, 0.93), ("KeyA", "KeyS", 1.0, 0.87),
                                ("KeyF", "KeyR", 1.23, 0.71), ("KeyE", "KeyE", 0.95, 0.38)] {
        let values = sample(a, b);
        let got_sigma = log_sd(&values) / persona.keyboard.iki_sigma;
        let got_median = median(values) / base;
        assert!((got_median - mult).abs() < 0.03, "{a}/{b}: median ratio {got_median}");
        assert!((got_sigma - spread).abs() < 0.03, "{a}/{b}: sigma ratio {got_sigma}");
    }
}

#[test]
fn signature_is_the_personas_own() {
    let persona = Persona::from_seed(6, Os::Macos);
    let rhythm = Rhythm::new(&persona, Preset::Default, &[&EN_US, &RU]);
    let en = persona.digraph_multipliers("en-US", 40);
    let ru = persona.digraph_multipliers("ru", 40);
    assert_eq!(rhythm.signature("en-US", 't', 'h'), en[0]);
    assert_eq!(rhythm.signature("en-US", 'E', 'A'), en[39]);
    assert_eq!(rhythm.signature("ru", 'т', 'ь'), ru[0]);
    assert_eq!(rhythm.signature("en-US", 'q', 'z'), 1.0);
    assert_eq!(rhythm.signature("ru", 't', 'h'), 1.0, "a digraph belongs to its layout");
    let other = Persona::from_seed(7, Os::Macos);
    assert_ne!(Rhythm::new(&other, Preset::Default, &[&EN_US]).signature("en-US", 't', 'h'), en[0]);
}

#[test]
fn presets_scale_every_duration() {
    let persona = Persona::from_seed(8, Os::Macos);
    let draw = |preset: Preset| {
        let rhythm = Rhythm::new(&persona, preset, &[&EN_US]);
        let mut rng = Rng::new(3);
        [
            rhythm.interval(&mut rng, key("KeyF"), key("KeyJ"), 1.0),
            rhythm.dwell(&mut rng),
            rhythm.first_key(&mut rng),
            rhythm.layout_switch(&mut rng),
            rhythm.picker(&mut rng, false),
            rhythm.correction(&mut rng),
        ]
    };
    let default = draw(Preset::Default);
    for (preset, mult) in [(Preset::Careful, 1.25), (Preset::Fast, 0.7)] {
        for (d, p) in default.iter().zip(draw(preset)) {
            assert!((p / d - mult).abs() < 1e-12, "{preset:?}: {p} vs {d}");
        }
    }
}

/// Stage Э6б: the pause from focus to the first key is the persona's log-normal, not one range for everyone.
#[test]
fn the_first_key_follows_the_persona() {
    for seed in [3u64, 9, 40] {
        let persona = Persona::from_seed(seed, Os::Macos);
        let rhythm = Rhythm::new(&persona, Preset::Default, &[&EN_US]);
        let mut rng = Rng::new(seed);
        let logs: Vec<f64> = (0..4000).map(|_| rhythm.first_key(&mut rng).ln()).collect();
        let mean = logs.iter().sum::<f64>() / logs.len() as f64;
        let sd = (logs.iter().map(|l| (l - mean).powi(2)).sum::<f64>() / logs.len() as f64).sqrt();
        let want = persona.keyboard.first_key;
        assert!((mean.exp() / want.median - 1.0).abs() < 0.03, "seed {seed}: median {} vs {}", mean.exp(), want.median);
        assert!((sd / want.sigma - 1.0).abs() < 0.05, "seed {seed}: sigma {sd} vs {}", want.sigma);
    }
}

#[test]
fn pauses_stay_in_their_ranges() {
    let persona = Persona::from_seed(9, Os::Macos);
    let rhythm = Rhythm::new(&persona, Preset::Default, &[&EN_US]);
    let mut rng = Rng::new(4);
    for _ in 0..1000 {
        assert!((2.0..=4.0).contains(&rhythm.boundary(&mut rng, true)));
        assert_eq!(rhythm.boundary(&mut rng, false), persona.keyboard.word_pause_mult);
    }
    let thinking: Vec<f64> = (0..100_000).map(|_| rhythm.thinking(&mut rng)).collect();
    let paused: Vec<&f64> = thinking.iter().filter(|t| **t > 0.0).collect();
    let share = paused.len() as f64 / thinking.len() as f64;
    let target = persona.keyboard.thinking_pause_p;
    let tolerance = 5.0 * (target * (1.0 - target) / thinking.len() as f64).sqrt() + 1.0 / thinking.len() as f64;
    assert!((share - target).abs() <= tolerance, "thinking share {share} vs {target}");
    assert!(paused.iter().all(|t| (500.0..=2000.0).contains(*t)));
}
