# cursory-rs

Human mouse trajectories with timings, in Rust: a port of [Cursory](https://github.com/Vinyzu/cursory)
2.0.1 by way of [cursory-js](https://github.com/JWriter20/cursory-js) 2.0.2. Each movement replays one of
2356 recordings of real people, morphed onto the requested endpoints, with the recording's own timing.

For a given seed it returns what `pip install cursory==2.0.1` returns: see [Parity](#parity).

## Rust

```rust
use cursory::{default_db, generate, Options, Point};

let t = generate(default_db(), Point { x: 100.0, y: 200.0 }, Point { x: 900.0, y: 500.0 },
                 &Options { seed: 7, ..Options::default() })?;
// t.points: Vec<Point>, t.timings_ms: Vec<i64> (from the first point), ends exactly on the target.
```

`Options`: `frequency_hz` (fractional allowed; above 0 and at most 10 000), `frequency_randomizer_ms` (0 to 1000),
`seed`, `directness` (0..=1) as in Cursory, plus `selection_bias`: an optional per-record weight multiplier applied
to the final pick (`None` is the original). Invalid input (NaN, infinities, options outside these ranges) is an
`Error`, never a panic; the bounds are `MAX_FREQUENCY_HZ` and `MAX_FREQUENCY_RANDOMIZER_MS`.

## C ABI and replacing the library

`include/cursory.h` (option ranges, ownership and thread safety are documented there). The `cdylib` exports
`cursory_abi_version`, `cursory_version`, `cursory_record_count`, `cursory_generate` and `cursory_trajectory_free`;
no panic crosses the boundary, and `out` is zeroed on every failure.

Applications are expected to load it at run time (`dlopen`/`LoadLibrary`) and check
`cursory_abi_version() == CURSORY_ABI_VERSION`. To use a modified version, build it with
`cargo build --release` and put `target/release/libcursory.{dylib,so}` / `cursory.dll` in place of the
copy the application ships; any build that keeps the ABI version and the header works.

## Parity

`cargo test --release` checks the port against output recorded from Python Cursory 2.0.1 / numpy 2.3.5:

- random streams for 12 seeds (PCG64, SeedSequence, doubles, ziggurat normals incl. a 200 000-draw hash,
  Lemire integers, uniforms, weighted choice), `np.sum`, `math.hypot`, `round`: bit for bit;
- 874 trajectories (149 from cursory-js, 725 from `scripts/generate_fixtures.py`, including fractional
  frequencies, 30-240 Hz, fractional `frequency_randomizer`, 64-bit seeds, degenerate moves): timings
  identical in every case; coordinates within 1e-9 px in at least 99 % of cases and within 1e-6 px in all.

The coordinate residue comes from `exp`, `atan2`, `sin`, `cos` and BLAS rounding the last bit differently,
amplified next to an endpoint, where `knot_trajectory`'s signed square root sees offsets near 1e-14
(measured: 873 of 874 cases within 1e-9 px, worst 9.4e-9 px). Cases in which two recordings score exactly
the same are not recorded: numpy orders them with an unstable, CPU-dispatched sort, the port by index.

The bundled dataset loads in ~10 ms with a peak of ~6 MB and a live heap of ~3.5 MB afterwards; one trajectory
takes ~0.1 ms (`cargo test --release --test budget -- --ignored --nocapture`).

## Licence

LGPL-3.0-or-later (`LICENSE`, with the GPL-3.0 it supplements in `COPYING`). Origins of the code and data:
`NOTICE`; pinned upstream versions: `UPSTREAM`.
