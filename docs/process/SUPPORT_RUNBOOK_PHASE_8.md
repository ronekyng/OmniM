---
title: "OmniM phase-8 Support Runbook"
status: current
last_updated: 2026-12-24
applies_to: "web/, crates/server"
evidence: "RELEASE_CHECKLIST §4–§5; phase-8 release (main b0bfb5f / tag phase-8)"
---
# OmniM phase-8 Support Runbook

> Written from [RELEASE_CHECKLIST §4](RELEASE_CHECKLIST.md) and §5; paired with [RELEASE_NOTES_PHASE_8](RELEASE_NOTES_PHASE_8.md).

## 1. Required Ticket Fields

| Field | Source |
|---|---|
| App version / build hash | Settings → About (`__APP_VERSION__` / `__BUILD_HASH__`) |
| Server version | Settings → About / `GET /api/health` |
| OS, browser, GPU renderer | Settings → About / `environment.json` |
| Error code | Error dialog / diagnostics `commands.json`/`logs.txt` |
| Project object count and dependency report | Status bar / `GET /api/project/dependencies` |

> Rule: do not request project files without user consent and only when non-confidential; prefer the sanitized diagnostics bundle.

## 2. Scenario Handling

| Scenario | First Step | Escalation |
|---|---|---|
| App cannot start | Check `GET /api/health`, `OMNIM_PORT`, `OMNIM_PROJECTS_DIR`, `OMNIM_PROJECT` | Request diagnostics bundle; check port conflict and non-loopback warning |
| Model fails to load | Check `mode_version=1`, dependency report, `.omnim.snapshots/` | Request project copy + dependency list; back up `<name>.omnim.bak` first |
| Save fails | Read code: `OMNI-IO-0008` external change, `OMNI-IO-0005` path root, `OMNI-IO-0004` write error; check permissions/disk | Request diagnostics + server logs; use Reload or Save as… for external change |
| Crash or blank screen | Identify panel/route error boundary; record last action | Request diagnostics and sanitized logs; reproduce with sample project |
| Rendering issue | Check WebGL2 capability, GPU renderer, software warning | Use [COMPATIBILITY §2](../specification/ui/COMPATIBILITY.md); note 3D mouse/mobile unsupported |
| Performance regression | Ask object count (>5000?), browser, GPU class, software rendering | Compare `web/tests/perf/README.md`, `scripts/perf_percentiles.py`; run soak/hardware fixture if needed |
| Permission denied (403) | Check `OMNIM_ROLE` (`viewer/modeler/admin`) vs required role | Adjust role/account environment; code `OMNI-AUTH-0001` |
| Telemetry/privacy question | Check Settings → General consent state (off by default) | Turning off clears buffers; diagnostics never contain geometry/object names |

## 3. Synthetic Ticket Drill Record

| Date | Scenario | Input | Result |
|---|---|---|---|
| 2026-12-24 | Save failure + external-change recovery | Intercept `/api/project/save` with 500; modify project file to trigger read-only banner | Four-part error `OMNI-IO-0004` shown; external change → Reload / Save as… recovers (`e2e/errorDetails.spec.ts`, `e2e/externalChange.spec.ts`) |
| 2026-12-24 | Panel crash boundary | Inject `omnim.crashTest=panel` | Error boundary shows localized fallback, moves focus to heading, announces via `role=alert` + assertive live region; rest of shell usable (`e2e/focus.spec.ts`, `e2e/liveAnnouncements.spec.ts`) |
| 2026-12-24 | Missing dependencies and locate | Build project with missing series/def/external file | Dependency banner groups items; Locate loads `.omnimseries` and relinks; report refreshes; resolved project is silent (`e2e/dependencies.spec.ts`) |

## 4. Known Issues Register (KI)

| ID | Summary | Impact | Versions | Workaround | Target fix | Owner |
|---|---|---|---|---|---|---|
| KI-2026-01 | External ACR/VPAT accessibility sign-off incomplete (draft delivered) | No workaround needed for daily use | phase-8 | Use [ACR/VPAT draft](ACR_VPAT_PHASE_8_DRAFT.md) and manual screen-reader record | Complete product/legal sign-off before next minor | Product / Accessibility |
| KI-2026-02 | 5000-object static runs at 22 fps (≥20 contract floor, below 30 target) | Yes (large-scene frame rate) | phase-8 | Use storey filter to reduce visible objects; use a hardware GPU | Instancing/render-batch optimisation | Frontend |
| KI-2026-03 | Remaining stage-8 domain scope (full IFC/MEP/quantities, route/profile persistence and contours, fitting templates/P&ID, exact quantities/mass) not delivered | No (use delivered scope per capability matrix) | phase-8 | See delivered slices in [ROADMAP §5.2](../status/ROADMAP.md) | Schedule in next stage per Q7 decision | Backend / Product |
| KI-2026-04 | Perf baseline captured on CI software-rendering environment (hardware GPU Windows Chrome confirmed frame rate only) | Yes (headroom varies by machine) | phase-8 | See budgets/matrix in [PERFORMANCE §4/§8](../specification/ui/PERFORMANCE.md) | Update baseline during unified B9 reference-machine run | Frontend |

## 5. Support Boundaries and Escalation

1. The local single-user service has no authentication; never bind `OMNIM_HOST` to a non-loopback address; non-loopback shows a persistent security banner.
2. Every mutating endpoint is enforced by the server role matrix and allowed roots; UI hiding is usability only, not a security boundary.
3. Diagnostics sanitisation is defined in [TELEMETRY §7](../specification/ui/TELEMETRY.md); geometry/object names must never be included.
4. Before closing a ticket confirm: version, environment, error code, reproduction steps, backups (`<name>.omnim.bak` or `.omnim.snapshots/`).
