//! C ABI (`include/cursory.h`). The library is meant to be loaded at run time, so that it can
//! be replaced by a compatible build (LGPL-3.0 section 4(d)(1)). No panic crosses the boundary.

use crate::{default_db, generate, Error, Options, Point};
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[cfg(panic = "abort")]
compile_error!("cursory's C ABI contains panics with catch_unwind and needs panic = \"unwind\"");

pub const CURSORY_ABI_VERSION: u32 = 1;

pub const CURSORY_OK: i32 = 0;
pub const CURSORY_ERR_NULL: i32 = -1;
pub const CURSORY_ERR_INVALID: i32 = -2;
pub const CURSORY_ERR_INTERNAL: i32 = -3;

#[repr(C)]
pub struct CursoryOptions {
    pub frequency_hz: f64,
    pub frequency_randomizer_ms: f64,
    pub seed: u64,
    pub directness: f64,
    /// `NULL` for none, whatever the length; otherwise exactly `cursory_record_count()` entries
    /// (any other length is `CURSORY_ERR_INVALID` and nothing is read).
    pub selection_bias: *const f64,
    pub selection_bias_len: usize,
}

#[repr(C)]
pub struct CursoryTrajectory {
    pub points: *mut Point,
    pub timings_ms: *mut i64,
    pub len: usize,
}

#[no_mangle]
pub extern "C" fn cursory_abi_version() -> u32 {
    CURSORY_ABI_VERSION
}

#[no_mangle]
pub extern "C" fn cursory_version() -> *const c_char {
    concat!("cursory-rs ", env!("CARGO_PKG_VERSION"), " (Cursory 2.0.1)\0").as_ptr().cast()
}

/// Number of recordings; loads the dataset on first call. 0 if the bundled dataset fails to parse.
#[no_mangle]
pub extern "C" fn cursory_record_count() -> usize {
    catch_unwind(|| default_db().len()).unwrap_or(0)
}

/// Writes `*out` whenever `out` is not null: zeroed on every failure, filled on success. A
/// caller can therefore pass it to `cursory_trajectory_free` on every path.
///
/// # Safety
/// `options` and `out` must be null or valid pointers; `selection_bias`, when not null, must point
/// to `cursory_record_count()` doubles (a different `selection_bias_len` is rejected before any
/// read). On success `*out` owns memory released by `cursory_trajectory_free`.
#[no_mangle]
pub unsafe extern "C" fn cursory_generate(
    start: Point,
    end: Point,
    options: *const CursoryOptions,
    out: *mut CursoryTrajectory,
) -> i32 {
    if out.is_null() {
        return CURSORY_ERR_NULL;
    }
    *out = CursoryTrajectory { points: std::ptr::null_mut(), timings_ms: std::ptr::null_mut(), len: 0 };
    if options.is_null() {
        return CURSORY_ERR_NULL;
    }
    let o = &*options;
    // The bias is copied inside the guard, and only once its length is known to be right: a wrong
    // length must be an error, not an out-of-bounds read, an oversized copy or an abort.
    let result = catch_unwind(AssertUnwindSafe(|| {
        let db = default_db();
        let selection_bias = if o.selection_bias.is_null() {
            None
        } else if o.selection_bias_len == db.len() {
            Some(std::slice::from_raw_parts(o.selection_bias, o.selection_bias_len).to_vec())
        } else {
            return Err(Error::SelectionBias);
        };
        let options = Options {
            frequency_hz: o.frequency_hz,
            frequency_randomizer_ms: o.frequency_randomizer_ms,
            seed: o.seed,
            directness: o.directness,
            selection_bias,
        };
        generate(db, start, end, &options)
    }));
    match result {
        Ok(Ok(trajectory)) => {
            debug_assert_eq!(trajectory.points.len(), trajectory.timings_ms.len());
            let len = trajectory.points.len();
            *out = CursoryTrajectory {
                points: Box::into_raw(trajectory.points.into_boxed_slice()).cast(),
                timings_ms: Box::into_raw(trajectory.timings_ms.into_boxed_slice()).cast(),
                len,
            };
            CURSORY_OK
        }
        Ok(Err(Error::Dataset(_))) | Err(_) => CURSORY_ERR_INTERNAL,
        Ok(Err(_)) => CURSORY_ERR_INVALID,
    }
}

/// # Safety
/// `trajectory` must be null or filled by `cursory_generate` and not freed yet.
#[no_mangle]
pub unsafe extern "C" fn cursory_trajectory_free(trajectory: *mut CursoryTrajectory) {
    if trajectory.is_null() || (*trajectory).points.is_null() {
        return;
    }
    let t = &mut *trajectory;
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(t.points, t.len)));
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(t.timings_ms, t.len)));
    *t = CursoryTrajectory { points: std::ptr::null_mut(), timings_ms: std::ptr::null_mut(), len: 0 };
}
