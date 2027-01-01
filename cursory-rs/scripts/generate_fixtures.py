"""Record what Python Cursory produces, for tests/parity.rs.

    python3.11 -m venv .venv-fixtures
    .venv-fixtures/bin/pip install "cursory==2.0.1" "numpy==2.3.5"
    .venv-fixtures/bin/python scripts/generate_fixtures.py [--cases 600]

Writes tests/fixtures/parity-extended.json. Adapted from cursory-js
scripts/generate-parity-fixtures.py: cases where two recordings score exactly the same are
skipped, because numpy orders them with an unstable, CPU-dispatched introsort; the port breaks
such ties by index instead. On top of cursory-js's cases this covers fractional frequencies
(callers that rescale a movement's duration regenerate with the same seed at frequency * scale),
frequency 30-240, fractional frequency_randomizer 0-3, 64-bit seeds, and degenerate moves.
"""

from __future__ import annotations

import argparse
import importlib.metadata
import json
import math
import random
from pathlib import Path

import numpy as np

import cursory.trajectory_selection as selection
from cursory import generate_trajectory

OUT = Path(__file__).resolve().parent.parent / "tests" / "fixtures" / "parity-extended.json"


class TieDetector:
    """Flags queries whose top-5 cut contains equal scores (numpy cannot order them stably)."""

    def __init__(self) -> None:
        self.original = selection.find_nearest_trajectory
        self.tie_seen = False

    def __enter__(self) -> "TieDetector":
        selection.find_nearest_trajectory = self._wrapper
        return self

    def __exit__(self, *_exc: object) -> None:
        selection.find_nearest_trajectory = self.original

    def _wrapper(self, target_start, target_end, direction_weight=0.8, length_weight=0.2, top_n=5):
        dx = target_end[0] - target_start[0]
        dy = target_end[1] - target_start[1]
        length = math.hypot(dx, dy)
        if length != 0:
            d = selection.TRAJECTORIES_DISPLACEMENTS
            ndx = np.divide(selection.TRAJECTORIES_DX, d, out=np.zeros_like(selection.TRAJECTORIES_DX, dtype=float), where=d != 0)
            ndy = np.divide(selection.TRAJECTORIES_DY, d, out=np.zeros_like(selection.TRAJECTORIES_DY, dtype=float), where=d != 0)
            scores = direction_weight * (1 - (ndx * (dx / length) + ndy * (dy / length))) + length_weight * (
                np.abs(d - length) / max(length, 1)
            )
        else:
            scores = np.array([t["length"] for t in selection.LOADED_TRAJECTORIES])
        cut = np.sort(scores)[: top_n + 1]
        if len(set(cut.tolist())) < len(cut):
            self.tie_seen = True
        return self.original(target_start, target_end, direction_weight, length_weight, top_n)


def fixed_cases() -> list[dict]:
    def case(start, end, frequency=60, fr=1, seed=1, directness=0.65):
        return {"start": list(start), "end": list(end), "frequency": frequency, "frequencyRandomizer": fr, "seed": seed, "directness": directness}

    cases = [
        case((100, 100), (100, 100), seed=11),
        case((3.25, 7.5), (3.25, 7.5), seed=12),
        case((0, 0), (1920, 1080), frequency=240, fr=3, seed=2**64 - 1, directness=1.0),
        case((-3000, 0), (3000, 0), frequency=30, fr=0, seed=2**63, directness=0.0),
        case((0, 0), (5000, 3000), frequency=60, fr=0.5, seed=13),
    ]
    for distance in (1, 2, 3, 5, 10, 20):
        for dx, dy in ((1, 0), (0, 1), (-1, 0), (0, -1), (0.6, 0.8)):
            cases.append(case((500, 400), (500 + dx * distance, 400 + dy * distance), seed=100 + distance, fr=1.37))
    # Duration scaling: one seed at the natural rate and at frequency * scale.
    for seed in range(200, 220):
        for frequency in (60, 60 * 0.731, 60 * 1.6, 59.94, 119.88):
            cases.append(case((200, 700), (1400, 150), frequency=frequency, fr=1, seed=seed))
    return cases


def random_cases(count: int) -> list[dict]:
    rng = random.Random(20261006)
    out = []
    for _ in range(count):
        out.append({
            "start": [rng.uniform(-200, 2200), rng.uniform(-200, 1300)],
            "end": [rng.uniform(-200, 2200), rng.uniform(-200, 1300)],
            "frequency": rng.choice([30, 60, 75, 120, 144, 240, round(rng.uniform(30, 240), 3)]),
            "frequencyRandomizer": rng.choice([0, 1, 2, 3, round(rng.uniform(0, 3), 3)]),
            "seed": rng.randrange(0, 2**64),
            "directness": rng.choice([0.0, 0.4, 0.65, 0.9, 1.0, round(rng.uniform(0, 1), 3)]),
        })
    return out


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cases", type=int, default=600, help="random cases on top of the fixed ones")
    args = parser.parse_args()
    recorded, skipped = [], 0
    for case in fixed_cases() + random_cases(args.cases):
        with TieDetector() as ties:
            points, timings = generate_trajectory(
                tuple(case["start"]), tuple(case["end"]),
                frequency=case["frequency"], frequency_randomizer=case["frequencyRandomizer"],
                seed=case["seed"], directness=case["directness"],
            )
        if ties.tie_seen:
            skipped += 1
            continue
        recorded.append({"case": case, "timings": [int(t) for t in timings], "points": [[float(x), float(y)] for x, y in points]})
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps({
        "source": "https://pypi.org/project/cursory/2.0.1/",
        "cursoryVersion": importlib.metadata.version("cursory"),
        "numpyVersion": np.__version__,
        "skippedTiedCases": skipped,
        "trajectories": recorded,
    }, separators=(",", ":"), sort_keys=True) + "\n")
    print(f"wrote {OUT}: {len(recorded)} trajectories, {skipped} tied cases skipped")


if __name__ == "__main__":
    main()
