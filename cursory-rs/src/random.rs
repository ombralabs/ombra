//! `numpy.random.default_rng(seed)`: PCG64 seeded through SeedSequence, and the part of
//! `numpy.random.Generator` Cursory draws from. Ported from cursory-js `src/random/*.ts`,
//! which ports numpy (BSD-3-Clause); PCG64 © 2014 Melissa O'Neill, © 2015 Robert Kern (MIT).
//! Every method consumes the bit generator in exactly numpy's order.

use crate::numeric::search_sorted_right;
use crate::ziggurat_tables::{FI_DOUBLE, KI_DOUBLE, WI_DOUBLE, ZIGGURAT_NOR_INV_R, ZIGGURAT_NOR_R};

const PCG_MULTIPLIER: u128 = (2549297995355413924 << 64) + 4865540595714422341;

/// PCG64 (XSL-RR 128/64), numpy/random/src/pcg64/pcg64.h.
pub struct Pcg64 {
    state: u128,
    increment: u128,
    /// `next_u32` hands out a 64-bit draw in two halves; the unused half waits here.
    spare_u32: Option<u32>,
}

impl Pcg64 {
    pub fn new(initial_state: u128, initial_sequence: u128) -> Self {
        let mut rng = Pcg64 { state: 0, increment: (initial_sequence << 1) | 1, spare_u32: None };
        rng.step();
        rng.state = rng.state.wrapping_add(initial_state);
        rng.step();
        rng
    }

    fn step(&mut self) {
        self.state = self.state.wrapping_mul(PCG_MULTIPLIER).wrapping_add(self.increment);
    }

    pub fn next_u64(&mut self) -> u64 {
        self.step();
        let value = ((self.state >> 64) as u64) ^ (self.state as u64);
        value.rotate_right((self.state >> 122) as u32)
    }

    pub fn next_u32(&mut self) -> u32 {
        if let Some(spare) = self.spare_u32.take() {
            return spare;
        }
        let next = self.next_u64();
        self.spare_u32 = Some((next >> 32) as u32);
        next as u32
    }

    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9007199254740992.0)
    }
}

const INIT_A: u32 = 0x43b0_d7e5;
const MULT_A: u32 = 0x931e_8875;
const INIT_B: u32 = 0x8b51_f9dd;
const MULT_B: u32 = 0x58f3_8ded;
const MIX_MULT_L: u32 = 0xca01_f9dd;
const MIX_MULT_R: u32 = 0x4973_f715;
const XSHIFT: u32 = 16;
const POOL_SIZE: usize = 4;

/// numpy's `hashmix`: the multiplier advances on every call.
fn hashmix(value: u32, constant: &mut u32) -> u32 {
    let mut mixed = value ^ *constant;
    *constant = constant.wrapping_mul(MULT_A);
    mixed = mixed.wrapping_mul(*constant);
    mixed ^ (mixed >> XSHIFT)
}

fn mix(x: u32, y: u32) -> u32 {
    let result = MIX_MULT_L.wrapping_mul(x).wrapping_sub(MIX_MULT_R.wrapping_mul(y));
    result ^ (result >> XSHIFT)
}

/// `SeedSequence(entropy).generate_state(4, uint64)`, entropy as uint32 words, lowest first.
fn seed_state(entropy: &[u32]) -> [u64; 4] {
    let mut pool = [0u32; POOL_SIZE];
    let mut constant = INIT_A;
    for (i, slot) in pool.iter_mut().enumerate() {
        *slot = hashmix(entropy.get(i).copied().unwrap_or(0), &mut constant);
    }
    for source in 0..POOL_SIZE {
        for destination in 0..POOL_SIZE {
            if source != destination {
                pool[destination] = mix(pool[destination], hashmix(pool[source], &mut constant));
            }
        }
    }
    for &word in entropy.iter().skip(POOL_SIZE) {
        for slot in &mut pool {
            *slot = mix(*slot, hashmix(word, &mut constant));
        }
    }
    let mut words = [0u32; 8];
    let mut constant = INIT_B;
    for (i, word) in words.iter_mut().enumerate() {
        let mut value = pool[i % POOL_SIZE] ^ constant;
        constant = constant.wrapping_mul(MULT_B);
        value = value.wrapping_mul(constant);
        *word = value ^ (value >> XSHIFT);
    }
    // numpy views the uint32 words as little-endian uint64s.
    std::array::from_fn(|i| u64::from(words[2 * i]) | (u64::from(words[2 * i + 1]) << 32))
}

pub struct Generator {
    bits: Pcg64,
}

impl Generator {
    /// `np.random.default_rng(seed)`.
    pub fn new(seed: u64) -> Self {
        let words = [seed as u32, (seed >> 32) as u32];
        Self::from_entropy(if seed >> 32 == 0 { &words[..1] } else { &words })
    }

    /// `default_rng` of an arbitrary non-negative integer given as uint32 words, lowest first.
    pub fn from_entropy(words: &[u32]) -> Self {
        let state = seed_state(if words.is_empty() { &[0] } else { words });
        Generator {
            bits: Pcg64::new(
                (u128::from(state[0]) << 64) | u128::from(state[1]),
                (u128::from(state[2]) << 64) | u128::from(state[3]),
            ),
        }
    }

    pub fn bits(&mut self) -> &mut Pcg64 {
        &mut self.bits
    }

    /// `Generator.random()`.
    pub fn random(&mut self) -> f64 {
        self.bits.next_f64()
    }

    /// `Generator.uniform(low, high)`; the array form draws the same way per element.
    pub fn uniform(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.bits.next_f64()
    }

    /// `Generator.normal(loc, scale)`.
    pub fn normal(&mut self, loc: f64, scale: f64) -> f64 {
        loc + scale * self.standard_normal()
    }

    /// `random_standard_normal`: the 256-layer ziggurat with both rejection paths, which draw
    /// extra doubles and must be reproduced to keep the stream aligned.
    pub fn standard_normal(&mut self) -> f64 {
        loop {
            let mut draw = self.bits.next_u64();
            let index = (draw & 0xff) as usize;
            draw >>= 8;
            let sign = draw & 1;
            let magnitude = (draw >> 1) & 0x000f_ffff_ffff_ffff;
            let mut x = magnitude as f64 * WI_DOUBLE[index];
            if sign == 1 {
                x = -x;
            }
            if magnitude < KI_DOUBLE[index] {
                return x;
            }
            if index == 0 {
                loop {
                    let xx = -ZIGGURAT_NOR_INV_R * (-self.bits.next_f64()).ln_1p();
                    let yy = -(-self.bits.next_f64()).ln_1p();
                    if yy + yy > xx * xx {
                        return if (magnitude >> 8) & 1 == 1 { -(ZIGGURAT_NOR_R + xx) } else { ZIGGURAT_NOR_R + xx };
                    }
                }
            }
            let wedge = (FI_DOUBLE[index - 1] - FI_DOUBLE[index]) * self.bits.next_f64() + FI_DOUBLE[index];
            if wedge < (-0.5 * x * x).exp() {
                return x;
            }
        }
    }

    /// `Generator.integers(high)`: uniform in `[0, high)`. Only numpy's 32-bit branch is
    /// implemented: Cursory never asks for more, and a wider range draws differently.
    pub fn integers(&mut self, high: u64) -> u64 {
        assert!(high > 0 && high - 1 <= u64::from(u32::MAX), "integers: range outside numpy's 32-bit branch");
        let range = (high - 1) as u32;
        if range == 0 {
            return 0;
        }
        if range == u32::MAX {
            return u64::from(self.bits.next_u32());
        }
        // buffered_bounded_lemire_uint32
        let exclusive = u64::from(range) + 1;
        let mut scaled = u64::from(self.bits.next_u32()) * exclusive;
        let mut leftover = scaled & 0xffff_ffff;
        if leftover < exclusive {
            let threshold = u64::from((u32::MAX - range) % (range + 1));
            while leftover < threshold {
                scaled = u64::from(self.bits.next_u32()) * exclusive;
                leftover = scaled & 0xffff_ffff;
            }
        }
        scaled >> 32
    }

    /// `Generator.choice(len(weights), p=weights)`: running cumulative sum, normalised by its
    /// last entry, searched with one uniform draw.
    pub fn choice(&mut self, weights: &[f64]) -> usize {
        let mut cumulative = Vec::with_capacity(weights.len());
        let mut running = 0.0;
        for &weight in weights {
            running += weight;
            cumulative.push(running);
        }
        let total = running;
        for value in &mut cumulative {
            *value /= total;
        }
        search_sorted_right(&cumulative, self.bits.next_f64())
    }
}
