//! The numeric primitives Cursory gets from numpy and CPython `math`, each in the exact
//! evaluation order of the routine it replaces (ported from cursory-js `src/numeric.ts`):
//! the trajectory a seed produces depends on it.

/// `np.finfo(float).eps`.
pub const EPSILON: f64 = f64::EPSILON;

/// `math.hypot(x, y)`: CPython's `vector_norm` (PSF License v2). Not `f64::hypot`, which is
/// libm's and is what `np.hypot` calls instead.
pub fn hypot(x: f64, y: f64) -> f64 {
    let first = x.abs();
    let second = y.abs();
    let found_nan = first.is_nan() || second.is_nan();
    // Built with `>` so a NaN does not hide an infinity: hypot(inf, nan) is inf.
    let mut max = 0.0f64;
    if first > max {
        max = first;
    }
    if second > max {
        max = second;
    }
    if max == f64::INFINITY {
        return f64::INFINITY;
    }
    if found_nan {
        return f64::NAN;
    }
    if max == 0.0 {
        return max;
    }
    let max_exponent = frexp_exponent(max);
    if max_exponent < -1023 {
        // ldexp(1.0, -max_exponent) would overflow; renormalise the subnormals first.
        return f64::MIN_POSITIVE * hypot(first / f64::MIN_POSITIVE, second / f64::MIN_POSITIVE);
    }
    let scale = pow2(-max_exponent);
    let mut csum = 1.0f64;
    let mut frac1 = 0.0f64;
    let mut frac2 = 0.0f64;
    for coordinate in [first, second] {
        let x = coordinate * scale;
        let square = x * x;
        frac1 += x.mul_add(x, -square); // exact residual of the square
        let sum = csum + square;
        frac2 += (csum - sum) + square;
        csum = sum;
    }
    let mut root = (csum - 1.0 + (frac1 + frac2)).sqrt();
    let square = -root * root;
    frac1 += (-root).mul_add(root, -square);
    let sum = csum + square;
    frac2 += (csum - sum) + square;
    csum = sum;
    // Differential correction.
    root += (csum - 1.0 + (frac1 + frac2)) / (2.0 * root);
    root / scale
}

/// The exponent `frexp` reports: `value == m * 2**e` with `0.5 <= |m| < 1`.
fn frexp_exponent(value: f64) -> i32 {
    let biased = ((value.to_bits() >> 52) & 0x7ff) as i32;
    if biased == 0 {
        return frexp_exponent(value * pow2(64)) - 64;
    }
    biased - 1022
}

/// `2**e` for `-1074 <= e <= 1023`, exactly (`ldexp(1.0, e)`).
fn pow2(e: i32) -> f64 {
    if e >= -1022 {
        f64::from_bits(((e + 1023) as u64) << 52)
    } else {
        f64::from_bits(1u64 << (e + 1074))
    }
}

/// `np.sum` over float64: numpy's pairwise summation, not a running total.
pub fn sum(values: &[f64]) -> f64 {
    let count = values.len();
    if count == 0 {
        return 0.0;
    }
    if count < 8 {
        // numpy starts from -0.0 so that summing only -0.0 keeps the sign.
        let mut total = -0.0;
        for &value in values {
            total += value;
        }
        return total;
    }
    if count <= 128 {
        let mut lanes = [0.0f64; 8];
        lanes.copy_from_slice(&values[..8]);
        let mut i = 8;
        while i < count - count % 8 {
            for (lane, value) in lanes.iter_mut().zip(&values[i..i + 8]) {
                *lane += value;
            }
            i += 8;
        }
        let mut total = (lanes[0] + lanes[1] + (lanes[2] + lanes[3])) + (lanes[4] + lanes[5] + (lanes[6] + lanes[7]));
        for &value in &values[i..] {
            total += value;
        }
        return total;
    }
    // Halve, keeping the split on a multiple of the unroll factor.
    let mut half = count / 2;
    half -= half % 8;
    sum(&values[..half]) + sum(&values[half..])
}

/// `np.searchsorted(sorted, value, side='right')`.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // written as numpy compares, NaN included
pub fn search_sorted_right(sorted: &[f64], value: f64) -> usize {
    sorted.partition_point(|&entry| !(value < entry))
}

/// The first `count` indices of `np.argsort(values)`. numpy's introsort orders equal scores
/// by whichever SIMD kernel the CPU runs; this breaks ties by index, so it is deterministic
/// (parity fixtures skip tied cases for that reason).
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn arg_sort_top_n(values: &[f64], count: usize) -> Vec<usize> {
    let mut best: Vec<usize> = Vec::with_capacity(count + 1);
    if count == 0 {
        return best;
    }
    for (index, &value) in values.iter().enumerate() {
        if best.len() == count && !(value < values[best[count - 1]]) {
            continue;
        }
        let mut position = best.len();
        while position > 0 && value < values[best[position - 1]] {
            position -= 1;
        }
        best.insert(position, index);
        best.truncate(count);
    }
    best
}

/// Python `round()` / `np.rint(...).astype(int)`: halves to even, no negative zero.
pub fn rint(value: f64) -> i64 {
    value.round_ties_even() as i64
}

/// Python `min(a, b)`: `b` only if strictly smaller, so ties and NaN keep `a`.
pub fn py_min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// Python `max(a, b)`.
pub fn py_max(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}
