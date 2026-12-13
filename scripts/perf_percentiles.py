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
    by_metric: dict[str, list[float]] = defaultdict(list)
    dims = set()
    for sample in samples:
        dims.add((sample.get("gpu_class", "unknown"), sample.get("object_count_bucket", "unknown")))
        for metric in METRICS:
            value = sample.get(metric)
            if isinstance(value, (int, float)):
                by_metric[metric].append(float(value))

    report = {"samples": len(samples), "dimensions": sorted(map(list, dims)), "metrics": {}}
    print(f"samples: {len(samples)}  dimensions: {sorted(dims)}")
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
    return 0


if __name__ == "__main__":
    sys.exit(main())
