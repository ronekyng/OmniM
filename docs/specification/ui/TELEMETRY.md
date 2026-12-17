---
title: "OmniM UI Telemetry and Supportability"
status: design
last_updated: 2026-10-29
applies_to: "web/, crates/server"
evidence: "n/a (design contract)"
---
# OmniM UI Telemetry and Supportability

> **Contract scope.** This document fixes the event dictionary, funnels, error events, performance metrics, diagnostics export, and help surfaces. It is the normative source for requirements `UI-TLM-01` … `UI-TLM-06`.
>
> **Dual-track maintenance obligation**: `TELEMETRY.zh-CN.md` is a maintained translation. Keep section numbering, event names, and requirement IDs aligned in the same change.
>
> **Status.** Design contract. There is no telemetry pipeline today; if none is funded, the fallback in §6 is the delivery model.

## 1. Purpose

Telemetry exists to answer three questions without asking users: does the product work, where do users fail, and what should we fix first. It is not surveillance and it is not a substitute for usability testing.

**Honesty rule:** do not document events that no collector receives. If there is no endpoint, this document specifies the local buffer and export path only.

## 2. Event Dictionary

| Rule | Value |
|---|---|
| Naming | `omnim.<area>.<object>.<action>`, lower_snake for multiword |
| Version | `schema_version` integer on every event |
| Properties | Typed, enumerated, documented here |
| PII | Prohibited: no names, paths, geometry, or free text |
| Stability | Renaming requires a schema version bump and a transition period |

Baseline events:

| Event | Trigger | Properties |
|---|---|---|
| `omnim.app.start` | Client boot | app_version, locale, theme |
| `omnim.project.create` | New project committed | template_id, unit_system |
| `omnim.project.open` | Project opened | source (recent/file/sample), load_ms, object_count_bucket |
| `omnim.project.save` | Explicit save | result, duration_ms, object_count_bucket |
| `omnim.project.recover` | Recovery prompt shown | offered (bool), accepted (bool) |
| `omnim.object.create` | Creation succeeded | object_type, method (ribbon/palette/console) |
| `omnim.object.delete` | Deletion confirmed | object_type, child_count_bucket |
| `omnim.selection.change` | Selection settled 500 ms | count_bucket, source (viewport/tree) |
| `omnim.panel.switch` | Dock tab change | dock, tab_id |
| `omnim.theme.change` | Theme switched | from, to |
| `omnim.locale.change` | Locale switched | from, to |
| `omnim.error.shown` | Any coded error surfaced | code, severity, area |
| `omnim.diagnostics.export` | Bundle exported | trigger (user/error_boundary) |

Requirement: UI-TLM-01.

**Delivered (2026-11-27, UI-TLM-01 ✅):** the `EVENT_DEFINITIONS` in `shared/telemetry.ts` are compared event-by-event with this document's table (the unit test reads this file): all 12 baseline events are registered with `schema_version` 1 and typed, allowlisted properties. Instrumented today: `app.start`, `project.create/open/save`, `theme.change`, `locale.change`, `diagnostics.export`; the rest await the TLM-02/03 instrumentation batch.

## 3. Funnels

**Onboarding funnel:** `app.start` → `project.create|open` → `object.create` → `project.save` → `project.open (reopen)`.

| Step | Success definition | Target |
|---|---|---|
| Start | App shell interactive | ≥98% of sessions |
| Project ready | A project is open | ≥95% |
| First object | At least one object created | ≥80% of new users |
| First save | Explicit save succeeded | ≥75% |
| Reopen | Same project opened again within 7 days | ≥40% |

Rules: funnel events carry a `session_id` (random, non-persistent) and no user identifier; drop-off is analyzed by step, never by person.

Requirement: UI-TLM-02.

**Delivered (2026-11-27, UI-TLM-02 ✅):** all five funnel steps are instrumented (app.start, project.create/open, object.create, project.save, project.open reopen) with a random per-session `session_id` envelope field (sessionStorage, never cross-session, never a person id); unit tests verify the order and a single session id, and e2e walks "sample project → palette storey → Ctrl+S" to confirm four steps in the buffer.

## 4. Error Events

| Rule | Value |
|---|---|
| Required fields | `code`, `severity`, `area`, `operation`, `result`, `app_version` |
| Prohibited | Object names, file paths, geometry, stack traces in telemetry |
| Correlation | `correlation_id` shared with the local diagnostic log |
| Sampling | 100% for blocking, 25% for recoverable, 0% for validation |
| Requirement | UI-TLM-03 |

**Delivered (2026-11-27, UI-TLM-03 ✅):** `recordError()` validates catalogue codes (`OMNI-<AREA>-NNNN`) and fixes the payload to code/severity/area/operation/result/correlation_id, forbidding object names/paths/geometry/stacks; sampling is blocking 100%, recoverable 25%, validation 0% (injectable random); the correlation id is mirrored into the local diagnostics log. Wired to save/open/import failures and session drops; 4 unit cases plus an e2e drop assertion.

## 5. Performance Metrics

| Metric | Aggregation | Dimensions |
|---|---|---|
| First paint / workspace ready | p50, p95 | browser, gpu_class, object_count_bucket |
| Interaction latency | p50, p95 | command_id |
| Frame rate | p50, p05 | object_count_bucket, scene_state |
| Memory | p50, p95 | object_count_bucket |
| Save duration | p50, p95 | project_size_bucket |

Rules: buckets, never exact counts, when the count could identify a project; no per-frame events.

Requirement: UI-TLM-04.

**Delivered (2026-11-27, UI-TLM-04 ✅):** the perf fixture appends a sample per run to `/tmp/opencode/perf-samples.jsonl` (with gpu_class and object_count_bucket dimensions); `scripts/perf_percentiles.py` aggregates p50/p95 into `perf-percentiles.json`, and the CI `perf` job runs the fixture with `--repeat-each=5`, aggregates and uploads the artifact; local five-run result: FCP p50 328 / p95 352 ms, palette p50 8.2 / p95 8.7 ms, reopen p50 636 / p95 677 ms.

## 6. Diagnostics Export

| Item | Detail |
|---|---|
| Trigger | User action in Help/About or an error-boundary action |
| Format | `.zip` with manifest, logs, commands, environment |
| Contents | See [FEEDBACK_ERRORS](FEEDBACK_ERRORS.md) §9 |
| Redaction | Paths reduced to `<root>/…`; object names replaced with `<object>` |
| Retention | User-controlled; nothing uploaded automatically |
| Fallback | This export is the support channel when no collector exists |

**Delivered (2026-11-27, UI-TLM-05 ✅):** the export triggers are the palette Help group and the F1 help dialog; filesystem paths in logs are reduced to `<root>/…` by `sanitizeText` (POSIX/Windows unit tests), object names and geometry never enter the bundle; this export is the support channel — the product has no automatic upload endpoint.

Requirement: UI-TLM-05.

## 7. Help and Support Surfaces

| Surface | Content | Shortcut |
|---|---|---|
| Shortcut reference | Generated from the command registry | `F1` |
| Contextual help | Short explanation per panel and per disabled command | `?` on focus |
| Sample projects | At least one discipline sample, offline | Project home |
| About | Version, build, server version, GPU, data directory, licenses | Help menu |
| Diagnostics | Export bundle, copy summary | Help menu |
| Release notes | In-app link to CHANGELOG | About |

Rules: every help surface must work offline; no dead links; screenshots in help match the current theme.

Requirement: UI-TLM-06.

**Delivered (2026-11-27, UI-TLM-06 ✅):** the settings/about dialog carries the app version, build hash, server version, GPU, bind/auth/data directory, AGPL-3.0 and a release-notes link (`/api/changelog` serves the compile-time-embedded CHANGELOG, offline-safe); the F1 registry-generated shortcut reference, sample project and diagnostics export/summary copy are in place; and `?` context help shipped — panel/region `data-help` markers announce through `role=status` (left/right docks, bottom panel, viewport, title bar), while `?` in the palette explains the focused command including the disabled reason. Evidence: `e2e/contextHelp.spec.ts`, `e2e/securityNotice.spec.ts`.

**Delivered (2026-11-27, UI-TLM-06 🔀):** the settings/about dialog (title-bar info button plus palette `help.settings`/`help.about`) carries the app version, build hash, server version, GPU, bind/auth/data directory, the AGPL-3.0 license and a release-notes link (`/api/changelog` serves the compile-time-embedded CHANGELOG, offline-safe); the F1 shortcut reference, sample project and diagnostics export/summary copy are in place. Still outstanding: `?` context help for panels and disabled commands.

## 8. Non-Goals

1. Session recording or heatmaps.
2. User accounts or cross-device identity.
3. Real-time crash alerting.
4. A/B experimentation framework.

## 9. Open Questions

| # | Question | Owner | Needed by |
|---|---|---|---|
| Q1 | Is there a collector endpoint, or is this export-only for the first release? | Product / Backend | G3 |
| Q2 | Does the license agreement require a separate telemetry consent dialog? | Legal | G3 |
| Q3 | Which metrics are safe to report when the project name itself is sensitive? | Product / Security | G3 |
