---
title: "OmniM phase-9 Support Runbook"
status: current
last_updated: 2026-12-25
applies_to: "web/, crates/server"
evidence: "RELEASE_CHECKLIST §4–§5; phase-9 release (develop ae0b50c / tag phase-9)"
---
# OmniM phase-9 Support Runbook

> Written from [RELEASE_CHECKLIST §4](RELEASE_CHECKLIST.md) and §5; paired with [RELEASE_NOTES_PHASE_9](RELEASE_NOTES_PHASE_9.md).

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
| Crash or blank screen | Identify panel/route error boundary; record last action; use `?` context help if needed | Request diagnostics and sanitized logs; reproduce with sample project |
| Rendering issue | Check WebGL2 capability, GPU renderer, software warning | Use [COMPATIBILITY §2](../specification/ui/COMPATIBILITY.md); note 3D mouse/mobile unsupported |
| Performance regression | Ask object count (>5000?), browser, GPU class, software rendering | Compare `web/tests/perf/README.md`, `scripts/perf_percentiles.py`; run soak/hardware fixture if needed |
| Permission denied (403) | Check `OMNIM_ROLE` (`viewer/modeler/admin`) vs required role | Adjust role/account environment; code `OMNI-AUTH-0001` |
| Telemetry/privacy question | Check Settings → General consent state (off by default) | Turning off clears buffers; diagnostics never contain geometry/object names |
| AI plan not executed or disabled | Confirm `AMIR_PROVIDER`/`AMIR_API_KEY`/`AMIR_MODEL` are configured (unconfigured returns `501`/`502`); inspect preview `issues`, `can_apply` and explicit Apply; check repairs in `repairs` | Request preview screenshot/error code and diagnostics bundle; for provider errors check the `502` detail; local retrieval can be disabled with `AMIR_RAG=0|false|off` |
| Contour extraction fails or is empty | Confirm the target id is a `TerrainModel` and `interval` is finite and positive; confirm the terrain elevation range contains a level (`POST /api/terrain/{id}/contours`) | `404` check the terrain object; `400` fix parameters; no levels in range returns an empty 200 result; repeated calls append objects, so undo once or delete existing `ContourLine` objects |
| BOM volume/mass is null or differs from old value | Check for surface-only objects (TerrainModel volume null), unresolved material density, and that `total_mass_kg` is provided only when all volume rows have mass; `total_volume_m3` is the precise mesh sum, the bbox sum is `total_bbox_volume_m3` | Request the BOM response and material config; confirm non-empty/non-degenerate mesh; explain the field semantics change to the user |

## 3. Synthetic Ticket Drill Record

| Date | Scenario | Input | Result |
|---|---|---|---|
| 2026-12-25 | Save failure + external-change recovery | Intercept `/api/project/save` with 500; modify project file to trigger read-only banner (release CI regression) | Four-part error `OMNI-IO-0004` shown; external change → Reload / Save as… recovers (`e2e/errorDetails.spec.ts`, `e2e/externalChange.spec.ts`) |
| 2026-12-25 | AI plan preview and human-in-the-loop | Sample project request "create wall and column", missing-target delete, low-confidence plan | Preview does not mutate; explicit Apply creates objects; missing target disables Apply with `not_found`; low-confidence warning and Discard; repairs/sources/agent attribution visible (`e2e/aiPlan.spec.ts`, `e2e/axe.spec.ts`) |
| 2026-12-25 | Contour extraction errors and undo | Hill terrain `interval=1`, terrain with no interior level, invalid `interval`, missing/non-terrain id, plus undo/redo | `ContourLine` properties complete; single undo removes the batch and redo restores it; empty result 200; invalid parameters 400; missing/non-terrain 404; default persistence round-trips (`crates/server/tests/civil.rs`, `crates/model/src/civil.rs`) |

## 4. Known Issues Register (KI)

| ID | Summary | Impact | Versions | Workaround | Target fix | Owner |
|---|---|---|---|---|---|---|
| KI-2026-01 | External ACR/VPAT accessibility sign-off incomplete (phase-9 reuses the phase-8 draft) | No workaround needed for daily use | phase-8, phase-9 | Use [ACR/VPAT draft](ACR_VPAT_PHASE_8_DRAFT.md) and manual screen-reader record; new AI preview is covered by light/dark axe audits | Complete product/legal sign-off before next minor | Product / Accessibility |
| KI-2026-02 | 5000-object static runs at 22 fps (≥20 contract floor, below 30 target) | Yes (large-scene frame rate) | phase-8, phase-9 | Use storey filter to reduce visible objects; use a hardware GPU | Instancing/render-batch optimisation | Frontend |
| KI-2026-03 | Remaining stage-8 domain scope: 8-1 full IFC/MEP and host wall re-cut, 8-2 persistent alignment/profile objects, 8-3 fitting templates/element sequence and P&ID not delivered (8-2-S1 contours delivered 2026-12-25) | No (use delivered scope per capability matrix) | phase-8, phase-9 | See delivered slices in [ROADMAP §5.2](../status/ROADMAP.md) | Schedule in next stage per Q7 decision | Backend / Product |
| KI-2026-04 | Perf baseline captured on CI software-rendering environment (hardware GPU Windows Chrome confirmed frame rate only) | Yes (headroom varies by machine) | phase-8, phase-9 | See budgets/matrix in [PERFORMANCE §4/§8](../specification/ui/PERFORMANCE.md) | Update baseline during unified B9 reference-machine run | Frontend |

## 5. Support Boundaries and Escalation

1. The local single-user service has no authentication; never bind `OMNIM_HOST` to a non-loopback address; non-loopback shows a persistent security banner.
2. Every mutating endpoint is enforced by the server role matrix and allowed roots; UI hiding is usability only, not a security boundary.
3. Diagnostics sanitisation is defined in [TELEMETRY §7](../specification/ui/TELEMETRY.md); geometry/object names must never be included.
4. Before closing a ticket confirm: version, environment, error code, reproduction steps, backups (`<name>.omnim.bak` or `.omnim.snapshots/`).
