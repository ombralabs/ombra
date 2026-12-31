//! The generators against published reference vectors, the distributions against their moments.

use ombra_humanize::rng::{fnv1a, normal_stream, Rng, SplitMix64};

#[test]
fn splitmix64_matches_the_reference() {
    let mut bits = SplitMix64::new(0);
    let got: Vec<u64> = (0..4).map(|_| bits.next_u64()).collect();
    assert_eq!(got, [0xe220a8397b1dcdaf, 0x6e789e6aa1b965f4, 0x06c45d188009454f, 0xf88bb8a8724c81ec]);
}

#[test]
fn xoshiro256plusplus_matches_the_reference() {
    let mut rng = Rng::from_state([1, 2, 3, 4]);
    let got: Vec<u64> = (0..6).map(|_| rng.next_u64()).collect();
    assert_eq!(got, [41943041, 58720359, 3588806011781223, 3591011842654386, 9228616714210784205, 9973669472204895162]);
}

#[test]
fn fnv1a_matches_the_reference() {
    assert_eq!(fnv1a(""), 0xcbf29ce484222325);
    assert_eq!(fnv1a("a"), 0xaf63dc4c8601ec8c);
    assert_eq!(fnv1a("foobar"), 0x85944171f73967e8);
}

#[test]
fn labels_give_independent_reproducible_streams() {
    assert_eq!(Rng::for_label(7, "x").next_u64(), Rng::for_label(7, "x").next_u64());
    assert_ne!(Rng::for_label(7, "x").next_u64(), Rng::for_label(7, "y").next_u64());
    assert_ne!(Rng::for_label(7, "x").next_u64(), Rng::for_label(8, "x").next_u64());
}

fn mean_and_var(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    (mean, values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n)
}

#[test]
fn distributions_have_the_right_moments() {
    let mut rng = Rng::new(1);
    let n = 200_000;
    let normal: Vec<f64> = (0..n).map(|_| rng.normal()).collect();
    let (m, v) = mean_and_var(&normal);
    assert!(m.abs() < 0.01 && (v - 1.0).abs() < 0.01, "normal {m} {v}");

    let mut logs: Vec<f64> = (0..n).map(|_| rng.lognormal(100.0, 0.3)).collect();
    logs.sort_by(f64::total_cmp);
    assert!((logs[n / 2] / 100.0 - 1.0).abs() < 0.01, "lognormal median {}", logs[n / 2]);

    let gamma: Vec<f64> = (0..n).map(|_| rng.gamma(2.5)).collect();
    let (m, v) = mean_and_var(&gamma);
    assert!((m - 2.5).abs() < 0.02 && (v - 2.5).abs() < 0.05, "gamma {m} {v}");
    let small: Vec<f64> = (0..n).map(|_| rng.gamma(0.5)).collect();
    assert!((mean_and_var(&small).0 - 0.5).abs() < 0.01);

    let beta: Vec<f64> = (0..n).map(|_| rng.beta(6.5, 3.5)).collect();
    assert!((mean_and_var(&beta).0 - 0.65).abs() < 0.005);

    let mut lu: Vec<f64> = (0..n).map(|_| rng.log_uniform(0.005, 0.04)).collect();
    lu.sort_by(f64::total_cmp);
    assert!(lu[0] >= 0.005 && lu[n - 1] < 0.04);
    assert!((lu[n / 2] / (0.005f64 * 0.04).sqrt() - 1.0).abs() < 0.02, "log-uniform median {}", lu[n / 2]);

    let t: Vec<f64> = (0..n).map(|_| rng.truncated(2.5, 9.0, |r| 5.1 + 2.1 * r.normal())).collect();
    assert!(t.iter().all(|v| (2.5..=9.0).contains(v)));
    assert!(t.iter().filter(|v| **v == 2.5 || **v == 9.0).count() == 0, "truncation must not pile on the bounds");

    let idx: Vec<usize> = (0..n).map(|_| rng.below(7)).collect();
    assert!(idx.iter().all(|i| *i < 7));
    assert!((0..7).all(|k| idx.iter().filter(|i| **i == k).count() > n / 8));
}

/// The values themselves are pinned by the persona golden file (tests/persona.rs).
#[test]
fn normal_stream_is_reproducible_and_standard() {
    let got: Vec<f64> = normal_stream(42).take(3).collect();
    let again: Vec<f64> = normal_stream(42).take(3).collect();
    assert_eq!(got, again);
    let (m, v) = mean_and_var(&normal_stream(9).take(100_000).collect::<Vec<_>>());
    assert!(m.abs() < 0.015 && (v - 1.0).abs() < 0.015);
}
