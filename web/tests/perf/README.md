# Perf baseline (UI-PRF-08)

`baseline.json` is committed here **after the reference-machine (B9) run**, per
PERFORMANCE §8. Until it exists, `scripts/perf_percentiles.py` reports that the
regression gate is inactive instead of silently passing.

Shape:

```json
{ "metrics": { "fcp_ms": { "p95": 400 }, "palette_open_ms": { "p95": 120 } } }
```

CI runs the fixture five times, discards the first warm-up sample in review, and
fails when any committed p95 grows beyond +10%.
