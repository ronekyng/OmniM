---
title: "OmniM phase-9 Release Notes"
status: current
last_updated: 2026-12-25
applies_to: "repo"
evidence: "tag phase-9; develop baseline ae0b50c; G1 25/25, G2 37/37, G3 34/34; release/phase-9 CI green"
---
# OmniM phase-9 (2026-12-25)

> Written from the [RELEASE_CHECKLIST §2](RELEASE_CHECKLIST.md) template for the `release/phase-9` → `main` merge commit and annotated tag `phase-9`, with code baseline `develop ae0b50c`. This release includes the batch-9 AI compilation baseline (P9-S0..S6) plus stage-8 slices delivered after phase-8: 8-5, 8-4 and 8-2-S1.

## Highlights

- **Batch-9 AI compilation baseline (P9-S0..S6)**: AMIR multi-step plans are validated against the current project by the server and shown in a preview with steps, confidence, risk and issues; the AI panel never auto-executes and requires explicit Apply; supports local engineering-guidance lexical retrieval with citations, deterministic reference repair/re-validation, and five-domain multi-agent attribution.
- **Stage-8 slice additions**: domain-panel component search/category filters and domain-aware drag (8-5); precise BOM mesh volume/surface area, material resolution and mass properties (8-4); TIN terrain contour extraction persisted as `ContourLine` (8-2-S1).
- **Gates remain passed**: G1 25/25, G2 37/37, G3 34/34; performance budgets and the 8-hour memory soak baseline do not regress; the release candidate branch passes full CI (including the browser matrix).

## Added

- **AI multi-step plans and preview (P9-S1..S3)**: `/api/amir/translate` and `/api/amir/chat` return `plan` (`steps/confidence/risk/can_apply/requires_confirmation/warnings`); preview-time validation returns stable issue codes; `AiPlanPreview` provides explicit Apply/Discard and blocks invalid plans.
- **Local engineering-guidance retrieval (P9-S4)**: `/api/amir/*` can include local citations in `plan.sources[]` (`fixtures/standards/omnim-engineering-guidance.md`, deterministic BM25-style lexical retrieval, no network); `AMIR_RAG=0|false|off` disables it.
- **Reference auto-repair and re-validation (P9-S5)**: single-selection `selected` and unique-name references are repaired before preview validation and recorded in `plan.repairs[]`, then re-validated; clients send current `selected_ids` and show repair notes.
- **Multi-agent orchestration (P9-S6)**: building/civil/plant/mechanical/general domain agents are dispatched by keyword detection; cross-domain requests merge steps in fixed order and mark `steps[].agent`; single-domain requests keep single-pass parsing.
- **Domain panel filters and domain-aware drag (8-5)**: the component list supports text search across name/category/tags/standard/parameters and a category filter with counts, empty state and clear; drag payloads carry a domain and drops are accepted only for the active domain, with a warning and no creation on mismatch.
- **Precise BOM takeoff and mass properties (8-4)**: rows from `GET /api/objects/{id}/bom` add `volume_m3`, `surface_area_m2`, `material_id`/`material_name`, `density_kg_m3` and `mass_kg`; catalog mm geometry is scaled to m; the properties panel shows precise volume/mass versus the bbox estimate.
- **Terrain contours (8-2-S1)**: adds `POST /api/terrain/{id}/contours` (`interval`, optional `base_z`) to extract contours from a `TerrainModel` TIN at elevation levels and persist them as `ContourLine` objects with `terrain_id`/`elevation`/`interval`/`contour_index`/`closed`/`points`/`point_count`, in one undo/redo step and persisted by default; contract in [DATA_MODEL §6.8](../specification/DATA_MODEL.md).

## Changed

- **AI responses are now "preview first, explicit Apply"**: `/api/amir/translate` and `/api/amir/chat` still return `commands` and the server-validated `plan`, but the client no longer auto-executes; applying submits each command via `POST /api/omcom` and aggregates warnings. Endpoints still return `501` when no AMIR provider is configured.
- **BOM totals semantics**: `totals.total_volume_m3` is now the precise mesh-volume sum, while the former bbox sum is preserved as `totals.total_bbox_volume_m3`; `totals.total_mass_kg` is provided only when every row with volume resolves a mass, otherwise `null`.
- **Domain drag gating**: `activeDomain` moved to the shared store; only drag payloads matching the active domain create objects, and the `+` button remains the keyboard/touch path.
- **Release scope note**: phase-9 includes all deliveries on current `develop ae0b50c`; 8-1, 8-3 and the rest of 8-2 stay frozen.

## Fixed

- No user-facing defect fixes in this cycle.
- **Test stability**: command-palette/nav-scheme e2e now wait for panel visibility, search focus and localStorage polling; domain drag e2e waits for the `/api/mesh` response and render settle before synthetic drops, reducing CI timing flakes (test paths only).

## Known Issues

- **KI-2026-01 (external ACR/VPAT sign-off pending)**: phase-9 reuses the phase-8 ACR/VPAT draft ([ACR_VPAT_PHASE_8_DRAFT](ACR_VPAT_PHASE_8_DRAFT.md)); external review and sign-off remain pending. The new AI plan preview is covered by light/dark axe audits (`axe.spec.ts`), while domain panels reuse phase-8 manual screen-reader evidence; per the 2026-12-25 release decision this remains tracked under KI-2026-01.
- **KI-2026-02 (performance target gap)**: 5000-object static runs at 22 fps, meeting the ≥20 contract floor but below the 30 target; workaround is to use the storey filter to reduce visible objects or use a hardware GPU.
- **KI-2026-03 (remaining stage-8 scope)**: 8-1 full IFC/MEP and host wall re-cut, 8-2 persistent alignment/profile objects, and 8-3 fitting templates/element sequence/P&ID are not delivered; 8-2-S1 contours are delivered. The remainder stays frozen under Q7.
- **KI-2026-04 (performance baseline environment)**: the performance baseline comes from the CI software-rendering environment; hardware GPU re-tests cover frame rate only, and the unified reference-machine re-test remains pending.
- **AI compilation boundaries**: the batch-9 baseline excludes general LLM rewrite/multi-turn auto-correction, vector RAG and external standard scraping; endpoints return `501` when `AMIR_PROVIDER`/`AMIR_API_KEY` are not configured.
- **Known contour behaviour**: repeated `POST /api/terrain/{id}/contours` calls append new `ContourLine` objects (no idempotent deduplication); a single undo removes that batch; this slice provides the API only, with no dedicated UI entry.

## Compatibility

- Project mode version: `1` (same as phase-8, no mode change, no migration required).
- Server API: phase-8 clients can keep using existing endpoints; BOM row and totals fields are additive extensions (`total_volume_m3` semantics change noted in Upgrade Notes); new AMIR `plan`, terrain contour and domain behaviours are additive capabilities.
- Browser matrix: Chromium (primary), Firefox and WebKit pass the three-engine matrix on the `release/phase-9` workflow (see [COMPATIBILITY §2](../specification/ui/COMPATIBILITY.md)).
- Accessibility: critical paths and the AI plan preview pass light/dark axe audits; the formal conformance statement still references the [ACR/VPAT draft](ACR_VPAT_PHASE_8_DRAFT.md) (external sign-off pending).

## Upgrade Notes

- **No migration required**: the project file mode is unchanged; old projects open directly.
- **BOM totals field adjustment**: if an existing integration relied on the old bbox estimate in `totals.total_volume_m3`, read `totals.total_bbox_volume_m3` instead; the precise volume sum remains in `total_volume_m3`.
- **AMIR configuration and safe apply**: configure `AMIR_PROVIDER`, `AMIR_API_KEY` and `AMIR_MODEL` as needed; AI plans execute only after explicit confirmation in the panel. Set `AMIR_RAG=0|false|off` to disable local guidance retrieval.
- **Contour API usage**: confirm the target is a `TerrainModel` and `interval` is positive before calling; an empty range with no levels returns an empty 200 result. To recompute, undo the previous batch or delete existing `ContourLine` objects to avoid accumulating duplicates.
- **Frozen scope**: 8-1, 8-3 and the rest of 8-2 are not included in phase-9 and remain tracked under Q7.
