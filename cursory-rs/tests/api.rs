//! Behaviour beyond parity: input validation, degenerate moves, the selection-bias extension,
//! frequency scaling, concurrent callers.

use cursory::{default_db, generate, Error, Options, Point};

const A: Point = Point { x: 100.0, y: 200.0 };
const B: Point = Point { x: 900.0, y: 500.0 };

fn options(seed: u64) -> Options {
    Options { seed, ..Options::default() }
}

#[test]
fn same_seed_same_path_and_endpoints_exact() {
    let first = generate(default_db(), A, B, &options(7)).unwrap();
    assert_eq!(first, generate(default_db(), A, B, &options(7)).unwrap());
    assert_ne!(first.points, generate(default_db(), A, B, &options(8)).unwrap().points);
    assert_eq!((first.points[0], *first.points.last().unwrap()), (A, B));
    assert_eq!(first.timings_ms[0], 0);
    assert!(first.timings_ms.windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn degenerate_moves() {
    let still = generate(default_db(), A, A, &options(1)).unwrap();
    assert_eq!((still.points, still.timings_ms), (vec![A], vec![0]));
    let one_px = generate(default_db(), A, Point { x: 101.0, y: 200.0 }, &options(1)).unwrap();
    assert_eq!(*one_px.points.last().unwrap(), Point { x: 101.0, y: 200.0 });
}

#[test]
fn invalid_input_is_an_error_not_a_panic() {
    let nan = Point { x: f64::NAN, y: 0.0 };
    assert_eq!(generate(default_db(), nan, B, &options(1)), Err(Error::NonFinite));
    let far = Point { x: f64::INFINITY, y: 0.0 };
    assert_eq!(generate(default_db(), A, far, &options(1)), Err(Error::NonFinite));
    let huge = Point { x: 1e308, y: -1e308 };
    assert!(matches!(generate(default_db(), huge, B, &options(1)), Ok(_) | Err(Error::NonFinite)));
    for bad in [
        Options { frequency_hz: 0.0, ..options(1) },
        Options { frequency_randomizer_ms: -1.0, ..options(1) },
        Options { directness: 1.5, ..options(1) },
        Options { selection_bias: Some(vec![1.0; 3]), ..options(1) },
        Options { selection_bias: Some(vec![f64::NAN; default_db().len()]), ..options(1) },
    ] {
        assert!(generate(default_db(), A, B, &bad).is_err(), "{bad:?}");
    }
    // Upper bounds: 1e9 Hz would ask for gigabytes of samples (an allocation failure aborts the
    // process), and a jitter of 1e308 ms would flatten every timing without a word.
    for (bad, error) in [
        (Options { frequency_hz: 1e9, ..options(1) }, Error::Frequency),
        (Options { frequency_hz: 10_000.5, ..options(1) }, Error::Frequency),
        (Options { frequency_randomizer_ms: 1e308, ..options(1) }, Error::FrequencyRandomizer),
        (Options { frequency_randomizer_ms: 1_000.5, ..options(1) }, Error::FrequencyRandomizer),
    ] {
        assert_eq!(generate(default_db(), A, B, &bad), Err(error), "{bad:?}");
    }
    // The bounds themselves are valid.
    assert!(generate(default_db(), A, B, &Options { frequency_hz: 10_000.0, ..options(1) }).is_ok());
    assert!(generate(default_db(), A, B, &Options { frequency_randomizer_ms: 1_000.0, ..options(1) }).is_ok());
}

#[test]
fn neutral_bias_is_the_original_and_an_unusable_bias_falls_back() {
    let n = default_db().len();
    for seed in 0..50 {
        let plain = generate(default_db(), A, B, &options(seed)).unwrap();
        let ones = Options { selection_bias: Some(vec![1.0; n]), ..options(seed) };
        assert_eq!(generate(default_db(), A, B, &ones).unwrap(), plain, "seed {seed}");
        let zeros = Options { selection_bias: Some(vec![0.0; n]), ..options(seed) };
        assert_eq!(generate(default_db(), A, B, &zeros).unwrap(), plain, "seed {seed}");
        // Entries this large make the biased weights sum to infinity (NaN once normalised).
        for huge in [1e307, f64::MAX] {
            let overflowing = Options { selection_bias: Some(vec![huge; n]), ..options(seed) };
            assert_eq!(generate(default_db(), A, B, &overflowing).unwrap(), plain, "seed {seed}, bias {huge}");
        }
    }
}

#[test]
fn bias_shifts_which_recordings_are_picked() {
    let n = default_db().len();
    // Same seed, so any change in the result comes from the pick.
    let favour_even: Vec<f64> = (0..n).map(|i| if i % 2 == 0 { 1.0 } else { 1e-6 }).collect();
    let favour_odd: Vec<f64> = (0..n).map(|i| if i % 2 == 1 { 1.0 } else { 1e-6 }).collect();
    let differs = (0..40).filter(|&seed| {
        let even = generate(default_db(), A, B, &Options { selection_bias: Some(favour_even.clone()), ..options(seed) }).unwrap();
        let odd = generate(default_db(), A, B, &Options { selection_bias: Some(favour_odd.clone()), ..options(seed) }).unwrap();
        even.timings_ms != odd.timings_ms
    });
    assert!(differs.count() >= 30);
}

/// Callers that rescale a movement's duration regenerate it with the same seed at
/// `frequency * scale`: the recording is picked before the frequency is consulted, so the
/// duration is unchanged and only the sample count follows the new rate.
#[test]
fn same_seed_keeps_the_recording_whatever_the_frequency() {
    for seed in 0..200 {
        let natural = generate(default_db(), A, B, &options(seed)).unwrap();
        let total = *natural.timings_ms.last().unwrap();
        for scale in [0.5, 0.731, 1.6, 2.5] {
            let o = Options { frequency_hz: 60.0 * scale, ..options(seed) };
            let scaled = generate(default_db(), A, B, &o).unwrap();
            assert_eq!(*scaled.timings_ms.last().unwrap(), total, "seed {seed}, scale {scale}");
            let expected = ((total as f64 * 60.0 * scale / 1000.0).round_ties_even() as usize).max(1) + 1;
            assert_eq!(scaled.points.len(), expected, "seed {seed}, scale {scale}");
        }
    }
}

/// Callers may share the library between threads: the dataset loads once and generation is
/// pure.
#[test]
fn concurrent_callers_get_the_same_results() {
    let run = || (0..64).map(|seed| generate(default_db(), A, B, &options(seed)).unwrap()).collect::<Vec<_>>();
    let threads: Vec<_> = (0..8).map(|_| std::thread::spawn(run)).collect();
    let expected = run();
    for thread in threads {
        assert_eq!(thread.join().unwrap(), expected);
    }
}
