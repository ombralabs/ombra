//! Idle drift (spec 5.7): only the `careful` preset drifts, a little and after a while.

use ombra_humanize::idle::plan_idle;
use ombra_humanize::{Os, Persona, Preset};

#[test]
fn only_careful_drifts_and_only_a_little() {
    let p = Persona::from_seed(11, Os::Macos);
    assert!(plan_idle(&p, Preset::Default, 1).is_none() && plan_idle(&p, Preset::Fast, 1).is_none());
    let mut distances = Vec::new();
    for seed in 0..500u64 {
        let plan = plan_idle(&p, Preset::Careful, seed).unwrap();
        assert!(plan.after_ms > 1000.0 && plan.after_ms.is_finite(), "seed {seed}: after {} ms", plan.after_ms);
        let d = plan.dx.hypot(plan.dy);
        assert!((1.0 - 1e-9..=p.idle.drift_px + 1e-9).contains(&d), "seed {seed}: {d} px");
        distances.push(d);
    }
    let mean = distances.iter().sum::<f64>() / distances.len() as f64;
    assert!((mean - (1.0 + p.idle.drift_px) / 2.0).abs() < 0.3, "mean {mean}");
    assert_eq!(plan_idle(&p, Preset::Careful, 7), plan_idle(&p, Preset::Careful, 7));
}
