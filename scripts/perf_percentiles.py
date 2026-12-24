#!/usr/bin/env python3
"""TELEMETRY §5 (UI-TLM-04): aggregate p50/p95 interaction and load metrics
from the perf fixture samples (one JSONL line per run).

Input : /tmp/opencode/perf-samples.jsonl (written by web/e2e/perf.spec.ts)
Output: /tmp/opencode/perf-percentiles.json + a printed table
"""
from __future__ import annotations

import json
import sys
from collections import defaultdict
from pathlib import Path

SAMPLES = Path("/tmp/opencode/perf-samples.jsonl")
OUT = Path("/tmp/opencode/perf-percentiles.json")
BASELINE = Path(__file__).resolve().parent.parent / "web/tests/perf/baseline.json"
TOLERANCE = 0.10  # PERFORMANCE §8: p95 ±10%

METRICS = {
    "fcp_ms": "first contentful paint",
    "shell_ready_ms": "workspace ready",
    "palette_open_ms": "command palette open",
    "props_render_ms": "properties render",
    "reopen_ms": "re-open same session",
    "fps_sample": "fps (sample scene)",
    "fps_100_parts": "fps (100 parts)",
}


def percentile(values: list[float], p: float) -> float:
    """Nearest-rank percentile (small-sample friendly)."""
    if not values:
        return float("nan")
    ordered = sorted(values)
    rank = max(0, min(len(ordered) - 1, round((p / 100) * (len(ordered) - 1))))
    return ordered[rank]


def main() -> int:
    if not SAMPLES.exists():
        print(f"no samples at {SAMPLES}; run: npx playwright test e2e/perf.spec.ts --repeat-each=5")
        return 0
    samples = [json.loads(line) for line in SAMPLES.read_text().splitlines() if line.strip()]
    # PERFORMANCE §8 noise control: the first run is a warm-up and is discarded.
    warmup_discarded = 0
    if len(samples) >= 2:
        samples = samples[1:]
        warmup_discarded = 1
    by_metric: dict[str, list[float]] = defaultdict(list)
    dims = set()
    for sample in samples:
        dims.add((sample.get("gpu_class", "unknown"), sample.get("object_count_bucket", "unknown")))
        for metric in METRICS:
            value = sample.get(metric)
            if isinstance(value, (int, float)):
                by_metric[metric].append(float(value))

    report = {
        "samples": len(samples),
        "warmup_discarded": warmup_discarded,
        "dimensions": sorted(map(list, dims)),
        "metrics": {},
    }
    print(f"samples: {len(samples)} (warm-up discarded: {warmup_discarded})  dimensions: {sorted(dims)}")
    print(f"{'metric':32} {'n':>3} {'p50':>9} {'p95':>9}")
    for metric, label in METRICS.items():
        values = by_metric.get(metric, [])
        if not values:
            continue
        p50 = percentile(values, 50)
        p95 = percentile(values, 95)
        report["metrics"][metric] = {"n": len(values), "p50": p50, "p95": p95, "label": label}
        print(f"{metric:32} {len(values):>3} {p50:>9.1f} {p95:>9.1f}")
    OUT.write_text(json.dumps(report, indent=2))
    print(f"written: {OUT}")

    # PERFORMANCE §8 (UI-PRF-08): fail when a p95 regresses beyond +10%.
    # The baseline is committed only after the reference-machine run; until
    # then the gate stays inert and says so (no silent pass).
    if not BASELINE.exists():
        print(f"no baseline at {BASELINE}; regression gate inactive (reference machine pending)")
        return 0
    baseline = json.loads(BASELINE.read_text())
    failures = []
    for metric, limits in baseline.get("metrics", {}).items():
        got = report["metrics"].get(metric, {}).get("p95")
        limit = limits.get("p95")
        if got is None or limit is None:
            continue
        if got > limit * (1 + TOLERANCE):
            failures.append(f"{metric}: p95 {got:.1f} > {limit:.1f} +10%")
    if failures:
        print("REGRESSION:")
        for line in failures:
            print(f"  - {line}")
            # Surface the metric/values as a GitHub Actions annotation.
            print(f"::error title=perf regression::{line}")
        return 1
    print("regression gate: ok (p95 within +10% of baseline)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
