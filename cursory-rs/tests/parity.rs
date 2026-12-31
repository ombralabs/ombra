//! Parity: the port against output recorded from Python Cursory 2.0.1 / numpy 2.3.5.
//! Random streams, numeric primitives and timings must match exactly; coordinates may differ
//! in the last bits (libm `exp`, `atan2`, `sin`, `cos` and BLAS round differently).

use cursory::numeric;
use cursory::random::Generator;
use cursory::{default_db, generate, Options, Point};
use serde_json::Value;
use sha2::{Digest, Sha256};

const COORDINATE_TOLERANCE: f64 = 1e-9;
const INTEGER_RANGES: [u64; 13] = [1, 2, 3, 5, 86, 255, 256, 1000, 2357, 65535, 65536, 1 << 32, 1_000_000];

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Decimal string -> uint32 words, lowest first (seeds up to 2**160 in the fixture).
fn words(decimal: &str) -> Vec<u32> {
    let mut digits: Vec<u32> = decimal.bytes().map(|b| u32::from(b - b'0')).collect();
    let mut out = Vec::new();
    while digits.iter().any(|&d| d != 0) {
        let mut remainder = 0u64;
        for digit in &mut digits {
            let value = remainder * 10 + u64::from(*digit);
            *digit = (value >> 32) as u32;
            remainder = value & 0xffff_ffff;
        }
        out.push(remainder as u32);
    }
    if out.is_empty() {
        out.push(0);
    }
    out
}

fn f64s(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

#[test]
fn rng_streams_match_numpy() {
    let fx = fixture("parity.json");
    let vectors = fx["rng"]["vectors"].as_object().unwrap();
    assert!(vectors.len() >= 12);
    for (seed, expected) in vectors {
        let seed_words = words(seed);
        let mut g = Generator::from_entropy(&seed_words);
        let raw: Vec<String> = (0..16).map(|_| g.bits().next_u64().to_string()).collect();
        let want: Vec<String> = expected["raw"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        assert_eq!(raw, want, "raw, seed {seed}");

        let mut g = Generator::from_entropy(&seed_words);
        let doubles: Vec<f64> = (0..16).map(|_| g.random()).collect();
        assert_eq!(doubles, f64s(&expected["doubles"]), "doubles, seed {seed}");

        let mut g = Generator::from_entropy(&seed_words);
        let normals: Vec<f64> = (0..64).map(|_| g.standard_normal()).collect();
        assert_eq!(normals, f64s(&expected["normals"]), "normals, seed {seed}");

        let mut g = Generator::from_entropy(&seed_words);
        let ints: Vec<u64> = INTEGER_RANGES.iter().map(|&n| g.integers(n)).collect();
        let want: Vec<u64> = expected["integers"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
        assert_eq!(ints, want, "integers, seed {seed}");

        let mut g = Generator::from_entropy(&seed_words);
        let rejecting: Vec<u64> = (0..500).map(|_| g.integers(3_000_000_000)).collect();
        let want: Vec<u64> = expected["rejectingIntegers"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
        assert_eq!(rejecting, want, "rejecting integers, seed {seed}");

        let mut g = Generator::from_entropy(&seed_words);
        let uniforms: Vec<f64> = (0..8).map(|_| g.uniform(-3.5, 7.25)).collect();
        assert_eq!(uniforms, f64s(&expected["uniforms"]), "uniforms, seed {seed}");

        let mut g = Generator::from_entropy(&seed_words);
        let total: f64 = (1..=105).map(f64::from).sum::<f64>();
        let ramp: Vec<f64> = (1..=105).map(|w| f64::from(w) / total).collect();
        let choices: Vec<u64> = (0..8).map(|_| g.choice(&ramp) as u64).collect();
        let want: Vec<u64> = expected["choices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
        assert_eq!(choices, want, "choices, seed {seed}");
    }
}

#[test]
fn normal_stream_hash_matches_numpy() {
    let fx = fixture("parity.json");
    let stream = &fx["rng"]["normalStream"];
    let mut g = Generator::new(stream["seed"].as_u64().unwrap());
    let mut hash = Sha256::new();
    for _ in 0..stream["length"].as_u64().unwrap() {
        hash.update(g.standard_normal().to_le_bytes());
    }
    let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(digest, stream["sha256"].as_str().unwrap());
}

#[test]
fn numeric_primitives_match_numpy_and_cpython() {
    let fx = fixture("parity.json");
    let numeric = &fx["numeric"];
    for case in numeric["sums"].as_array().unwrap() {
        let values = f64s(&case["values"]);
        assert_eq!(numeric::sum(&values).to_bits(), case["sum"].as_f64().unwrap().to_bits(), "np.sum of {} values", values.len());
    }
    for case in numeric["hypots"].as_array().unwrap() {
        let (x, y) = (case["x"].as_f64().unwrap(), case["y"].as_f64().unwrap());
        assert_eq!(numeric::hypot(x, y).to_bits(), case["hypot"].as_f64().unwrap().to_bits(), "math.hypot({x}, {y})");
    }
    for case in numeric["rints"].as_array().unwrap() {
        assert_eq!(numeric::rint(case["value"].as_f64().unwrap()), case["rint"].as_i64().unwrap());
    }
}

/// Runs every case of a fixture: timings and point counts must match exactly. Returns each
/// case's worst coordinate gap, px.
fn coordinate_gaps(name: &str) -> Vec<f64> {
    let fx = fixture(name);
    let point = |v: &Value| Point { x: v[0].as_f64().unwrap(), y: v[1].as_f64().unwrap() };
    let mut gaps = Vec::new();
    for (i, case) in fx["trajectories"].as_array().unwrap().iter().enumerate() {
        let c = &case["case"];
        let options = Options {
            frequency_hz: c["frequency"].as_f64().unwrap(),
            frequency_randomizer_ms: c["frequencyRandomizer"].as_f64().unwrap(),
            seed: c["seed"].as_u64().unwrap(),
            directness: c["directness"].as_f64().unwrap(),
            selection_bias: None,
        };
        let got = generate(default_db(), point(&c["start"]), point(&c["end"]), &options).unwrap();
        let timings: Vec<i64> = case["timings"].as_array().unwrap().iter().map(|t| t.as_i64().unwrap()).collect();
        assert_eq!(got.timings_ms, timings, "{name} case {i}: timings");
        let points = case["points"].as_array().unwrap();
        assert_eq!(got.points.len(), points.len(), "{name} case {i}: point count");
        gaps.push(got.points.iter().zip(points).fold(0.0f64, |worst, (p, q)| {
            worst.max((p.x - q[0].as_f64().unwrap()).abs()).max((p.y - q[1].as_f64().unwrap()).abs())
        }));
    }
    gaps
}

/// Coordinates match to ~1e-12 px, except next to an endpoint: `knot_trajectory` adds
/// `copysign(sqrt(|offset|), offset)` and the offset there nearly cancels to ~1e-14, so a
/// last-bit difference upstream comes out near 1e-9 px. A cursor resolves 1/DPR px.
const COORDINATE_LIMIT: f64 = 1e-6;

#[test]
fn trajectories_match_python() {
    let mut gaps = coordinate_gaps("parity.json");
    let extended = coordinate_gaps("parity-extended.json");
    assert!(extended.len() >= 500, "the extended fixture has only {} cases", extended.len());
    gaps.extend(extended);
    gaps.sort_by(f64::total_cmp);
    let within = gaps.iter().filter(|g| **g <= COORDINATE_TOLERANCE).count();
    let worst = gaps[gaps.len() - 1];
    println!(
        "{} cases: exact {}, <= 1e-9 px {within}, p99 {:e}, worst {worst:e}",
        gaps.len(),
        gaps.iter().filter(|g| **g == 0.0).count(),
        gaps[gaps.len() * 99 / 100],
    );
    assert!(worst <= COORDINATE_LIMIT, "worst coordinate gap {worst:e} px");
    assert!(within * 100 >= gaps.len() * 99, "only {within} of {} cases within 1e-9 px", gaps.len());
}
