//! Budgets for the library's share: dataset load once per process, generation p95, memory.
//! Release only: `cargo test --release --test budget -- --ignored --nocapture`.

use cursory::{generate, Options, Point, TrajectoryDb};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let live = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
        PEAK.fetch_max(live, Relaxed);
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
#[ignore = "timing; run in release"]
fn load_generate_and_memory_budgets() {
    let before = LIVE.load(Relaxed);
    let started = Instant::now();
    let db = TrajectoryDb::from_gzip(include_bytes!("../data/trajectories.json.gz")).unwrap();
    let load_ms = started.elapsed().as_secs_f64() * 1e3;
    let resident = LIVE.load(Relaxed) - before;
    let load_peak = PEAK.load(Relaxed) - before;

    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut times: Vec<f64> = (0..2000)
        .map(|_| {
            let start = Point { x: (next() % 1920) as f64, y: (next() % 1080) as f64 };
            let end = Point { x: (next() % 1920) as f64, y: (next() % 1080) as f64 };
            let options = Options { seed: next(), ..Options::default() };
            let t = Instant::now();
            generate(&db, start, end, &options).unwrap();
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    let p95 = times[times.len() * 95 / 100];
    println!(
        "load {load_ms:.1} ms; resident {:.2} MB (peak during load {:.2} MB); generate p50 {:.3} ms, p95 {p95:.3} ms, max {:.3} ms",
        resident as f64 / 1e6,
        load_peak as f64 / 1e6,
        times[times.len() / 2],
        times[times.len() - 1]
    );
    assert!(load_ms <= 50.0, "load {load_ms} ms");
    assert!(p95 <= 1.0, "generate p95 {p95} ms");
    assert!(resident <= 4_000_000, "resident {resident} bytes"); // within a 5 MB budget for the caller's whole input layer
    assert!(load_peak <= 8_000_000, "peak during load {load_peak} bytes");
}
