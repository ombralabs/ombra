//! Recording database and trajectory selection: `cursory/trajectory_selection.py` (2.0.1),
//! ported from cursory-js `src/trajectorySelection.ts`.

use crate::numeric::{arg_sort_top_n, hypot, py_max, py_min, search_sorted_right, sum, EPSILON};
use crate::random::Generator;
use crate::{Error, Point};
use serde::de::{self, Visitor};
use std::fmt;

/// One recorded human movement.
pub struct Record {
    pub points: Vec<Point>,
    pub timing: Vec<f64>,
    /// Path length along the recording, px.
    pub length: f64,
    /// Every coordinate is a JSON integer, so numpy builds an int64 array from it and
    /// `jitter_trajectory` truncates its normals (see `jitter`).
    pub whole_pixel: bool,
}

/// The recordings plus the per-record features `trajectory_selection.py` precomputes.
pub struct TrajectoryDb {
    pub(crate) records: Vec<Record>,
    lengths: Vec<f64>,
    displacements: Vec<f64>,
    norm_dx: Vec<f64>,
    norm_dy: Vec<f64>,
    sorted_efficiencies: Vec<f64>,
}

/// Private struct for deserializing raw record data.
#[derive(serde::Deserialize)]
struct RawRecord {
    points: Vec<[serde_json::Number; 2]>,
    timing: Vec<serde_json::Number>,
    length: f64,
}

impl TrajectoryDb {
    /// Parse the gzipped JSON shipped with Cursory (`trajectories.json.gz`).
    pub fn from_gzip(bytes: &[u8]) -> Result<Self, Error> {
        let mut decompressed = Vec::with_capacity(bytes.len() * 4);
        std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(bytes), &mut decompressed)
            .map_err(|e| Error::Dataset(e.to_string()))?;
        Self::from_slice(&decompressed)
    }

    pub fn from_json(text: &str) -> Result<Self, Error> {
        Self::from_slice(text.as_bytes())
    }

    /// Deserialize records one at a time from a JSON array using a streaming approach.
    fn from_slice(bytes: &[u8]) -> Result<Self, Error> {
        let mut deserializer = serde_json::Deserializer::from_slice(bytes);
        let mut records = Vec::new();
        let visitor = RecordVisitor(&mut records);
        serde::Deserializer::deserialize_seq(&mut deserializer, visitor)
            .map_err(|e| Error::Dataset(e.to_string()))?;
        deserializer.end().map_err(|e| Error::Dataset(e.to_string()))?;
        if records.is_empty() {
            return Err(Error::Dataset("no records".to_string()));
        }
        let lengths: Vec<f64> = records.iter().map(|r| r.length).collect();
        let (dx, dy): (Vec<f64>, Vec<f64>) = records.iter().map(endpoint_delta).unzip();
        // np.hypot is libm's hypot, which is what f64::hypot calls.
        let displacements: Vec<f64> = dx.iter().zip(&dy).map(|(x, y)| x.hypot(*y)).collect();
        let norm = |d: &[f64]| -> Vec<f64> {
            d.iter().zip(&displacements).map(|(v, len)| if *len != 0.0 { v / len } else { 0.0 }).collect()
        };
        let (norm_dx, norm_dy) = (norm(&dx), norm(&dy));
        let mut sorted_efficiencies: Vec<f64> = displacements
            .iter()
            .zip(&lengths)
            .map(|(d, len)| if *len > 0.0 { d / len } else { 1.0 })
            .collect();
        sorted_efficiencies.sort_by(f64::total_cmp);
        Ok(TrajectoryDb { records, lengths, displacements, norm_dx, norm_dy, sorted_efficiencies })
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

/// Visitor that deserializes records one at a time from a JSON array.
struct RecordVisitor<'a>(&'a mut Vec<Record>);

impl<'a> Visitor<'a> for RecordVisitor<'a> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a JSON array of records")
    }

    fn visit_seq<A: de::SeqAccess<'a>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        while let Some(raw) = seq.next_element::<RawRecord>()? {
            let mut whole_pixel = true;
            let mut points = Vec::with_capacity(raw.points.len());
            for point_pair in &raw.points {
                whole_pixel &= point_pair.iter().all(|n| n.is_i64() || n.is_u64());
                let x = point_pair[0].as_f64().ok_or_else(|| de::Error::custom("coordinate"))?;
                let y = point_pair[1].as_f64().ok_or_else(|| de::Error::custom("coordinate"))?;
                points.push(Point { x, y });
            }
            let timing: Result<Vec<f64>, _> = raw.timing.iter().map(|t| t.as_f64().ok_or_else(|| de::Error::custom("timing value"))).collect();
            let timing = timing?;
            let length = raw.length;
            if points.len() < 2 || points.len() != timing.len() {
                return Err(de::Error::custom("record shape"));
            }
            self.0.push(Record { points, timing, length, whole_pixel });
        }
        Ok(())
    }
}

fn endpoint_delta(record: &Record) -> (f64, f64) {
    let (first, last) = (record.points[0], record.points[record.points.len() - 1]);
    (last.x - first.x, last.y - first.y)
}

/// `find_nearest_trajectory`: indices of the `top_n` recordings closest in direction and length.
fn find_nearest(db: &TrajectoryDb, start: Point, end: Point, top_n: usize) -> Vec<usize> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = hypot(dx, dy);
    if length == 0.0 {
        return arg_sort_top_n(&db.lengths, top_n);
    }
    let (ndx, ndy) = (dx / length, dy / length);
    let scores: Vec<f64> = (0..db.len())
        .map(|i| {
            let direction_distance = 1.0 - (db.norm_dx[i] * ndx + db.norm_dy[i] * ndy);
            let length_ratio = (db.displacements[i] - length).abs() / length.max(1.0);
            0.8 * direction_distance + 0.2 * length_ratio
        })
        .collect();
    arg_sort_top_n(&scores, top_n)
}

/// `find_closest_trajectory`: 105 candidates (5 nearest, then 5 more for each of 20 perturbed
/// endpoints), weighted by how their path efficiency ranks against `directness`. `bias`, when
/// set, multiplies each candidate's weight by its record's entry; `None` is the original.
fn find_closest(db: &TrajectoryDb, start: Point, end: Point, rng: &mut Generator, directness: f64, bias: Option<&[f64]>) -> usize {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = hypot(dx, dy);
    let mut candidates = find_nearest(db, start, end, 5);
    let spread = length * 0.1;
    for _ in 0..20 {
        let x = end.x + rng.uniform(-spread, spread);
        let y = end.y + rng.uniform(-spread, spread);
        candidates.extend(find_nearest(db, start, Point { x, y }, 5));
    }
    let preferred_rank = 0.2 + 0.75 * directness;
    let count = db.len() as f64;
    let mut weights: Vec<f64> = candidates
        .iter()
        .map(|&index| {
            let record = &db.records[index];
            let (rdx, rdy) = endpoint_delta(record);
            let displacement = hypot(rdx, rdy);
            let efficiency = if record.length > 0.0 { displacement / record.length } else { 1.0 };
            let rank = search_sorted_right(&db.sorted_efficiencies, efficiency) as f64 / count;
            let offset = (rank - preferred_rank) / 0.2;
            let core = (-0.5 * (offset * offset)).exp();
            let tail_floor = 0.05 * (1.0 + 0.1 * (2.0 * rank - 1.0).abs().powf(3.0));
            core + tail_floor
        })
        .collect();
    if let Some(bias) = bias {
        let biased: Vec<f64> = weights.iter().zip(&candidates).map(|(w, &i)| w * bias[i]).collect();
        // A bias that rules out every candidate (sum 0) or overflows (sum infinite, which would
        // normalise to NaN) falls back to the original weights.
        let biased_total = sum(&biased);
        if biased_total.is_finite() && biased_total > 0.0 {
            weights = biased;
        }
    }
    let total = sum(&weights);
    for weight in &mut weights {
        *weight /= total;
    }
    candidates[rng.choice(&weights)]
}

/// `morph_trajectory`: scale, rotate and translate onto the target, ends pinned exactly.
fn morph(points: &[Point], start: Point, end: Point, dx_target: f64, dy_target: f64, length_target: f64) -> Vec<Point> {
    let (first, last) = (points[0], points[points.len() - 1]);
    let dx = last.x - first.x;
    let dy = last.y - first.y;
    let length = (dx * dx + dy * dy).sqrt();
    let scale = if length != 0.0 { length_target / length } else { 1.0 };
    let rotation = dy_target.atan2(dx_target) - dy.atan2(dx);
    let (sin, cos) = (rotation.sin(), rotation.cos());
    let mut morphed: Vec<Point> = points
        .iter()
        .map(|p| {
            let x = (p.x - first.x) * scale;
            let y = (p.y - first.y) * scale;
            Point { x: x * cos - y * sin + start.x, y: x * sin + y * cos + start.y }
        })
        .collect();
    morphed[0] = start;
    let n = morphed.len();
    morphed[n - 1] = end;
    morphed
}

/// `jitter_trajectory`: AR(1) lateral drift along the path normal. `whole_pixel` reproduces
/// numpy's int64 arrays for all-integer input: the normals are truncated towards zero, so only
/// axis-aligned tangents get jitter.
fn jitter(points: &[Point], trajectory_length: f64, rng: &mut Generator, whole_pixel: bool) -> Vec<Point> {
    let n = points.len();
    let length_scale = py_min(1.0, trajectory_length / 400.0);
    let gaps: Vec<f64> = points
        .windows(2)
        .map(|w| {
            let (dx, dy) = (w[1].x - w[0].x, w[1].y - w[0].y);
            (dx * dx + dy * dy).sqrt()
        })
        .collect();
    let scales: Vec<f64> = (0..n)
        .map(|i| {
            let average = ((if i > 0 { gaps[i - 1] } else { 0.0 }) + (if i + 1 < n { gaps[i] } else { 0.0 })) / 2.0;
            0.01 * (average / average.max(1.0)) * length_scale
        })
        .collect();
    let normals: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let ahead = points[(i + 1).min(n - 1)];
            let behind = points[i.saturating_sub(1)];
            let (tx, ty) = (ahead.x - behind.x, ahead.y - behind.y);
            let tangent = (tx * tx + ty * ty).sqrt();
            if tangent > EPSILON {
                let (nx, ny) = (-ty / tangent, tx / tangent);
                if whole_pixel { (nx.trunc(), ny.trunc()) } else { (nx, ny) }
            } else {
                (0.0, 0.0)
            }
        })
        .collect();
    let innovations: Vec<f64> = (0..n).map(|_| rng.standard_normal()).collect();
    let correlation = 0.75;
    let innovation_scale = (1.0f64 - correlation * correlation).sqrt();
    let mut lateral = 0.0;
    (0..n)
        .map(|i| {
            lateral = if i == 0 { innovations[0] } else { correlation * lateral + innovation_scale * innovations[i] };
            let displacement = lateral * scales[i];
            Point { x: points[i].x + normals[i].0 * displacement, y: points[i].y + normals[i].1 * displacement }
        })
        .collect()
}

/// `generate_middle_biased_point`: a Gaussian point in the endpoints' box, biased to its centre.
fn middle_biased_point(start: Point, end: Point, rng: &mut Generator) -> Point {
    let (min_x, max_x) = (py_min(start.x, end.x), py_max(start.x, end.x));
    let (min_y, max_y) = (py_min(start.y, end.y), py_max(start.y, end.y));
    let offset_x = rng.normal(0.0, (max_x - min_x) / 4.0);
    let offset_y = rng.normal(0.0, (max_y - min_y) / 4.0);
    Point {
        x: py_max(min_x, py_min(max_x, (min_x + max_x) / 2.0 + offset_x)),
        y: py_max(min_y, py_min(max_y, (min_y + max_y) / 2.0 + offset_y)),
    }
}

/// `knot_trajectory`: five pulls towards middle-biased points, square-root damped.
fn knot(points: &[Point], start: Point, end: Point, rng: &mut Generator) -> Vec<Point> {
    let n = points.len();
    let mut offsets = vec![(0.0f64, 0.0f64); n];
    for _ in 0..5 {
        let knot = middle_biased_point(start, end, rng);
        let to_knot: Vec<(f64, f64)> = points.iter().map(|p| (knot.x - p.x, knot.y - p.y)).collect();
        let distances: Vec<f64> = to_knot.iter().map(|(x, y)| (x * x + y * y).sqrt()).collect();
        let max_distance = distances.iter().copied().fold(f64::NEG_INFINITY, |a, b| if b > a { b } else { a });
        if max_distance < 1e-6 {
            continue;
        }
        for i in 0..n {
            let scaling = (1.0 - distances[i] / max_distance) * 0.15;
            offsets[i].0 += to_knot[i].0 * scaling;
            offsets[i].1 += to_knot[i].1 * scaling;
        }
    }
    let signed_sqrt = |v: f64| v.abs().sqrt().copysign(v);
    points
        .iter()
        .zip(&offsets)
        .map(|(p, (ox, oy))| Point { x: p.x + signed_sqrt(*ox), y: p.y + signed_sqrt(*oy) })
        .collect()
}

/// `find_trajectory`: the chosen recording jittered, knotted and morphed onto the target, with
/// its timing shortened by `sqrt(target / recorded)` when the target is shorter.
pub(crate) fn find_trajectory(
    db: &TrajectoryDb,
    start: Point,
    end: Point,
    rng: &mut Generator,
    directness: f64,
    bias: Option<&[f64]>,
) -> (Vec<Point>, Vec<f64>) {
    let record = &db.records[find_closest(db, start, end, rng, directness, bias)];
    let (dx, dy) = (end.x - start.x, end.y - start.y);
    let length = hypot(dx, dy);
    let mut timings = record.timing.clone();
    if 0.0 < length && length < record.length {
        let time_scale = (length / record.length).sqrt();
        let first = timings[0];
        for t in &mut timings {
            *t = first + (*t - first) * time_scale;
        }
    }
    let jittered = jitter(&record.points, length, rng, record.whole_pixel);
    let knotted = knot(&jittered, start, end, rng);
    (morph(&knotted, start, end, dx, dy, length), timings)
}

/// The second half of `generate_trajectory`: knot, jitter (float input) and morph.
pub(crate) fn finish(points: &[Point], start: Point, end: Point, rng: &mut Generator) -> Vec<Point> {
    let (dx, dy) = (end.x - start.x, end.y - start.y);
    let trajectory_length = (dx * dx + dy * dy).sqrt();
    let knotted = knot(points, start, end, rng);
    let jittered = jitter(&knotted, trajectory_length, rng, false);
    morph(&jittered, start, end, dx, dy, hypot(dx, dy))
}
