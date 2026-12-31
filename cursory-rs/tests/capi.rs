//! The C ABI (`include/cursory.h`), called the way a C caller would.

use cursory::capi::*;
use cursory::{default_db, generate, Options, Point};
use std::ptr::{null, null_mut, NonNull};

const A: Point = Point { x: 100.0, y: 200.0 };
const B: Point = Point { x: 900.0, y: 500.0 };

fn options(bias: *const f64, bias_len: usize) -> CursoryOptions {
    CursoryOptions {
        frequency_hz: 60.0,
        frequency_randomizer_ms: 1.0,
        seed: 7,
        directness: 0.65,
        selection_bias: bias,
        selection_bias_len: bias_len,
    }
}

fn zeroed() -> CursoryTrajectory {
    CursoryTrajectory { points: null_mut(), timings_ms: null_mut(), len: 0 }
}

/// What an uninitialised `out` may hold: never dereferenced, so any non-null garbage will do, and
/// freeing it would crash the test.
fn poisoned() -> CursoryTrajectory {
    CursoryTrajectory { points: NonNull::<Point>::dangling().as_ptr(), timings_ms: NonNull::<i64>::dangling().as_ptr(), len: 99 }
}

fn is_zeroed(t: &CursoryTrajectory) -> bool {
    t.points.is_null() && t.timings_ms.is_null() && t.len == 0
}

/// `cursory_generate(A, B, o, &mut out)` into a poisoned `out`.
fn call(o: &CursoryOptions) -> (i32, CursoryTrajectory) {
    let mut out = poisoned();
    let status = unsafe { cursory_generate(A, B, o, &mut out) };
    (status, out)
}

/// Copies a successful result out and frees it.
fn take(mut t: CursoryTrajectory) -> (Vec<Point>, Vec<i64>) {
    let copy = unsafe {
        (std::slice::from_raw_parts(t.points, t.len).to_vec(), std::slice::from_raw_parts(t.timings_ms, t.len).to_vec())
    };
    unsafe { cursory_trajectory_free(&mut t) };
    assert!(is_zeroed(&t));
    copy
}

#[test]
fn c_abi_round_trip() {
    assert_eq!(cursory_abi_version(), CURSORY_ABI_VERSION);
    assert_eq!(cursory_record_count(), 2356);
    let version = unsafe { std::ffi::CStr::from_ptr(cursory_version()) }.to_str().unwrap();
    assert!(version.starts_with("cursory-rs "), "{version}");

    let mut o = options(null(), 0);
    let mut out = zeroed();
    assert_eq!(unsafe { cursory_generate(A, B, &o, &mut out) }, CURSORY_OK);
    let expected = generate(default_db(), A, B, &Options { seed: 7, ..Options::default() }).unwrap();
    let points = unsafe { std::slice::from_raw_parts(out.points, out.len) };
    let timings = unsafe { std::slice::from_raw_parts(out.timings_ms, out.len) };
    assert_eq!((points, timings), (&expected.points[..], &expected.timings_ms[..]));
    unsafe { cursory_trajectory_free(&mut out) };
    assert!(out.points.is_null());
    unsafe { cursory_trajectory_free(&mut out) }; // twice is harmless
    unsafe { cursory_trajectory_free(null_mut()) };

    o.directness = f64::NAN;
    assert_eq!(unsafe { cursory_generate(A, B, &o, &mut out) }, CURSORY_ERR_INVALID);
    assert_eq!(unsafe { cursory_generate(A, B, null(), &mut out) }, CURSORY_ERR_NULL);
    assert_eq!(unsafe { cursory_generate(A, B, &o, null_mut()) }, CURSORY_ERR_NULL);
}

/// A caller that frees `out` on every path must never hand garbage to `cursory_trajectory_free`.
#[test]
fn out_is_zeroed_on_every_failure() {
    let n = cursory_record_count();
    let nan_bias = {
        let mut bias = vec![1.0; n];
        bias[n / 2] = f64::NAN;
        bias
    };
    let failures = [
        (CursoryOptions { directness: f64::NAN, ..options(null(), 0) }, CURSORY_ERR_INVALID),
        (CursoryOptions { frequency_hz: 1e9, ..options(null(), 0) }, CURSORY_ERR_INVALID),
        (CursoryOptions { frequency_randomizer_ms: 1e308, ..options(null(), 0) }, CURSORY_ERR_INVALID),
        (options(nan_bias.as_ptr(), n), CURSORY_ERR_INVALID),
        (options(nan_bias.as_ptr(), n - 1), CURSORY_ERR_INVALID),
    ];
    for (i, (o, status)) in failures.iter().enumerate() {
        let (got, mut out) = call(o);
        assert_eq!(got, *status, "case {i}");
        assert!(is_zeroed(&out), "case {i}");
        unsafe { cursory_trajectory_free(&mut out) };
    }
    let mut out = poisoned();
    assert_eq!(unsafe { cursory_generate(A, B, null(), &mut out) }, CURSORY_ERR_NULL);
    assert!(is_zeroed(&out), "options == NULL");
    assert_eq!(unsafe { cursory_generate(A, B, &options(null(), 0), null_mut()) }, CURSORY_ERR_NULL);
}

#[test]
fn selection_bias_through_the_pointer() {
    let n = cursory_record_count();
    let (status, plain) = call(&options(null(), 0));
    assert_eq!(status, CURSORY_OK);
    let plain = take(plain);

    // A neutral bias is the original; a NULL pointer means no bias, whatever the length.
    let ones = vec![1.0; n];
    let (status, neutral) = call(&options(ones.as_ptr(), n));
    assert_eq!(status, CURSORY_OK);
    assert_eq!(take(neutral), plain);
    let (status, ignored) = call(&options(null(), n + 5));
    assert_eq!(status, CURSORY_OK);
    assert_eq!(take(ignored), plain);

    // A real bias is read through the pointer: same result as the Rust API, and not the original's.
    let favour_even: Vec<f64> = (0..n).map(|i| if i % 2 == 0 { 1.0 } else { 1e-6 }).collect();
    let mut moved = 0;
    for seed in 0..20 {
        let o = CursoryOptions { seed, ..options(favour_even.as_ptr(), n) };
        let (status, biased) = call(&o);
        assert_eq!(status, CURSORY_OK, "seed {seed}");
        let rust = Options { seed, selection_bias: Some(favour_even.clone()), ..Options::default() };
        let expected = generate(default_db(), A, B, &rust).unwrap();
        let biased = take(biased);
        assert_eq!(biased, (expected.points, expected.timings_ms), "seed {seed}");
        let (_, original) = call(&CursoryOptions { seed, ..options(null(), 0) });
        moved += usize::from(biased != take(original));
    }
    assert!(moved > 0, "the bias never changed a pick");
}

/// The length is checked before anything is read or copied: a lying length is an error, not an
/// out-of-bounds read, a capacity overflow or an allocation failure.
#[test]
fn wrong_bias_length_is_rejected_before_any_read() {
    let n = cursory_record_count();
    let ones = vec![1.0; n + 1];
    let dangling = NonNull::<f64>::dangling().as_ptr();
    let lies = [
        (ones.as_ptr(), 0),
        (ones.as_ptr(), 3),
        (ones.as_ptr(), n - 1),
        (ones.as_ptr(), n + 1),
        (dangling, usize::MAX / 8),
        (dangling, usize::MAX),
    ];
    for (pointer, len) in lies {
        let (status, out) = call(&options(pointer, len));
        assert_eq!(status, CURSORY_ERR_INVALID, "length {len}");
        assert!(is_zeroed(&out), "length {len}");
    }
}
