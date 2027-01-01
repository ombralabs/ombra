//! Cursory in Rust: human mouse trajectories, replayed from 2356 recorded movements and
//! morphed onto the requested endpoints. A port of Cursory 2.0.1 (Vinyzu) by way of
//! cursory-js 2.0.2 (Jake Writer); for a given seed it returns what the Python original returns.
//! LGPL-3.0-or-later; see NOTICE for the parts of numpy and CPython reproduced here.

pub mod capi;
pub mod numeric;
pub mod random;
mod selection;
mod ziggurat_tables;

pub use selection::TrajectoryDb;

use numeric::{rint, sum, EPSILON};
use random::Generator;
use std::sync::OnceLock;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Highest `frequency_hz` accepted. The sample count is the recording's duration times the
/// frequency, so an unbounded rate would let a caller request an allocation that aborts the process.
pub const MAX_FREQUENCY_HZ: f64 = 10_000.0;
/// Highest `frequency_randomizer_ms` accepted. Sample intervals are tens of milliseconds; a jitter
/// of astronomical size flattens every interval to the floor and returns meaningless timings.
pub const MAX_FREQUENCY_RANDOMIZER_MS: f64 = 1_000.0;

#[derive(Clone, Debug)]
pub struct Options {
    /// Samples per second; fractional values are allowed. Valid: above 0, at most `MAX_FREQUENCY_HZ`.
    pub frequency_hz: f64,
    /// Max uniform jitter added to each sample interval, ms. Valid: 0 to `MAX_FREQUENCY_RANDOMIZER_MS`.
    pub frequency_randomizer_ms: f64,
    pub seed: u64,
    /// Preference for straighter paths, 0..=1.
    pub directness: f64,
    /// Per-record weight multipliers for the final pick (one per record, finite, >= 0).
    /// `None` reproduces the original exactly.
    pub selection_bias: Option<Vec<f64>>,
}

impl Default for Options {
    fn default() -> Self {
        Options { frequency_hz: 60.0, frequency_randomizer_ms: 1.0, seed: 0, directness: 0.65, selection_bias: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trajectory {
    pub points: Vec<Point>,
    /// Milliseconds from the first point.
    pub timings_ms: Vec<i64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// A coordinate or option is NaN or infinite.
    NonFinite,
    /// `frequency_hz` must be greater than zero and at most `MAX_FREQUENCY_HZ`.
    Frequency,
    /// `frequency_randomizer_ms` must be between zero and `MAX_FREQUENCY_RANDOMIZER_MS`.
    FrequencyRandomizer,
    /// `directness` must be between zero and one.
    Directness,
    /// `selection_bias` needs one finite, non-negative entry per record.
    SelectionBias,
    Dataset(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

/// The recordings shipped with Cursory, parsed on first use.
pub fn default_db() -> &'static TrajectoryDb {
    static DB: OnceLock<TrajectoryDb> = OnceLock::new();
    DB.get_or_init(|| {
        TrajectoryDb::from_gzip(include_bytes!("../data/trajectories.json.gz")).expect("bundled trajectories.json.gz")
    })
}

/// `cursory.generate_trajectory(start, end, frequency, frequency_randomizer, seed, directness)`.
pub fn generate(db: &TrajectoryDb, start: Point, end: Point, options: &Options) -> Result<Trajectory, Error> {
    let o = options;
    if ![start.x, start.y, end.x, end.y, o.frequency_hz, o.frequency_randomizer_ms, o.directness].iter().all(|v| v.is_finite()) {
        return Err(Error::NonFinite);
    }
    if o.frequency_hz <= 0.0 || o.frequency_hz > MAX_FREQUENCY_HZ {
        return Err(Error::Frequency);
    }
    if o.frequency_randomizer_ms < 0.0 || o.frequency_randomizer_ms > MAX_FREQUENCY_RANDOMIZER_MS {
        return Err(Error::FrequencyRandomizer);
    }
    if !(0.0..=1.0).contains(&o.directness) {
        return Err(Error::Directness);
    }
    if let Some(bias) = &o.selection_bias {
        if bias.len() != db.len() || !bias.iter().all(|w| w.is_finite() && *w >= 0.0) {
            return Err(Error::SelectionBias);
        }
    }
    if start == end {
        return Ok(Trajectory { points: vec![start], timings_ms: vec![0] });
    }
    let mut rng = Generator::new(o.seed);
    let (keyframes, mut timings) = selection::find_trajectory(db, start, end, &mut rng, o.directness, o.selection_bias.as_deref());
    let first = timings[0];
    for t in &mut timings {
        *t -= first;
    }
    let sampled_timings = sample_timings(&timings, o.frequency_hz, o.frequency_randomizer_ms, &mut rng);
    let sampled: Vec<Point> = sampled_timings
        .iter()
        .map(|&sample| {
            let sample = sample as f64;
            let previous = timings.partition_point(|&t| t <= sample) - 1;
            let next = (previous + 1).min(timings.len() - 1);
            let (tp, tn) = (timings[previous], timings[next]);
            let alpha = if tn != tp { (sample - tp) / (tn - tp) } else { 0.0 };
            let (p, q) = (keyframes[previous], keyframes[next]);
            Point { x: p.x + alpha * (q.x - p.x), y: p.y + alpha * (q.y - p.y) }
        })
        .collect();
    let points = selection::finish(&sampled, start, end, &mut rng);
    if !points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
        return Err(Error::NonFinite);
    }
    Ok(Trajectory { points, timings_ms: sampled_timings })
}

/// `_sample_timings`: the recording's interval sequence, rotated at random, time-warped to
/// `round(duration * frequency / 1000)` samples, optionally jittered, back to its duration.
fn sample_timings(timings: &[f64], frequency: f64, randomizer: f64, rng: &mut Generator) -> Vec<i64> {
    let total = rint(timings[timings.len() - 1] - timings[0]).max(1);
    let count = rint(total as f64 * frequency / 1000.0).max(1) as usize;
    let mut recorded: Vec<f64> = timings.windows(2).map(|w| w[1] - w[0]).filter(|d| *d > 0.0).collect();
    if recorded.is_empty() {
        recorded.push(1.0);
    }
    let roll = rng.integers(recorded.len() as u64) as usize;
    let n = recorded.len();
    let mut intervals: Vec<f64> = (0..count)
        .map(|i| recorded[(((i as f64 + 0.5) * n as f64 / count as f64).floor() as usize + roll) % n])
        .collect();
    rescale(&mut intervals, total as f64);
    if randomizer != 0.0 {
        for interval in &mut intervals {
            *interval = (*interval + rng.uniform(-randomizer, randomizer)).max(EPSILON);
        }
        rescale(&mut intervals, total as f64);
    }
    let mut out = Vec::with_capacity(count + 1);
    out.push(0);
    let mut elapsed = 0.0;
    for interval in &intervals {
        elapsed += interval;
        out.push(rint(elapsed));
    }
    out[count] = total;
    out
}

fn rescale(intervals: &mut [f64], total: f64) {
    let factor = total / sum(intervals);
    for interval in intervals {
        *interval *= factor;
    }
}
