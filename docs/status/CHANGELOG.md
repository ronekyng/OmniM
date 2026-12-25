---
title: "Changelog"
status: history
last_updated: 2026-12-25
applies_to: "repo"
evidence: "audited against code 2026-10-27"
---
# Changelog

All notable changes to the OmniM project are documented in this file. Substantive batch summaries only — this is not a commit log.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project does not currently use semantic versioning; entries are organized by roadmap batch.

**Last updated: 2026-12-25**

## Keep a Changelog legend

- **Added** — new capabilities
- **Changed** — changes to existing behavior
- **Fixed** — bug fixes / deviations resolved
- **Not implemented (known gaps)** — planned but absent capabilities, stated explicitly for honesty

---

## [2026-12-25] — Phase-9 release (batch-9 AI compilation baseline and domain slices)

- **Release flow**: `release/phase-9` merged into `main` with a Merge commit and annotated tag `phase-9`; code baseline `develop ae0b50c`, covering batch-9 AI compilation baseline (P9-S0..S6) and stage-8 slices 8-5, 8-4, 8-2-S1; 8-1, 8-3 and the rest of 8-2 stay frozen; the release branch passed full CI including the three-engine browser matrix.
- **Release artifacts**: added [RELEASE_NOTES_PHASE_9](../process/RELEASE_NOTES_PHASE_9.md) and [SUPPORT_RUNBOOK_PHASE_9](../process/SUPPORT_RUNBOOK_PHASE_9.md) (3 synthetic drills and KI-2026-01..04 register); `RELEASE_READINESS`, `ROADMAP` and `NEXT_STAGE_PLAN` carry the phase-9 release record; ACR/VPAT reuses the phase-8 draft with external sign-off tracked under KI-2026-01.
- **Compatibility notes**: project mode unchanged with no migration required; BOM `totals.total_volume_m3` is now the precise mesh-volume sum with the former bbox sum preserved as `total_bbox_volume_m3`; AI plans require preview and explicit Apply; new contour endpoint and `ContourLine` persistence.

## [2026-12-25] — 8-2-S1 terrain contour extraction and persistence

- **TIN contour kernel**: `crates/model/src/civil.rs` adds `TinModel::contours(interval, base_z)` and `ContourPolyline`: extracts levels `base_z + k×interval` strictly inside the TIN elevation range, linearly interpolates along triangle edges, stitches per-triangle segments across shared edges into open chains / closed loops, drops zero-length or degenerate segments, and sorts stably by first point. Invalid `interval`/`base_z` returns an error; it never re-triangulates or extrapolates outside the hull. Unit tests cover a plane, a hill and invalid parameters.
- **Server endpoint**: adds `POST /api/terrain/{id}/contours` (modeler) with `{interval, base_z?}`; response `{terrain_id, interval, base_z, elevations, contour_count, point_count, created}`; each polyline is persisted as a `ContourLine` object (type 502, thin guide-tube geometry at the contour elevation) with `terrain_id`/`elevation`/`interval`/`contour_index`/`closed`/`points`/`point_count` properties. Batch creation is one undo/redo step and persists by default; missing or non-terrain ids return 404, invalid parameters 400, and no levels in range return a 200 empty result. `ROUTE_TABLE` and the write-path allowlist are synced.
- **Tests and docs**: `crates/server/tests/civil.rs` covers extraction/properties/undo-redo/empty result/errors/persistence; DATA_MODEL §6.8, DOMAINS, ROADMAP (8-2-S1 delivered, Q7), NEXT_STAGE_PLAN and CHANGELOG are synced; 8-1, 8-3 and the rest of 8-2 stay frozen.

## [2026-12-24] — 8-4 precise takeoff/mass properties (BOM mesh volume, surface area and mass)

- **Precise geometric metrics**: `crates/model/src/geometry.rs` adds `mesh_metrics` (triangle-fan divergence-theorem volume + triangle area surface area, aligning face winding with vertex normals; invalid indices/empty meshes return None instead of fabricating), with unit tests.
- **BOM extension**: rows from `GET /api/objects/{id}/bom` add `volume_m3`, `surface_area_m2`, `material_id`/`material_name`, `density_kg_m3` and `mass_kg`; catalog Component mm geometry is consistently scaled ×0.001 (bbox estimate also corrected to m³); material resolution prefers `object.material_id`, else resolves `default_material` through `catalog_ref` by ID/name; totals add `total_bbox_volume_m3`, `total_surface_area_m2` and `total_mass_kg` (provided only when every row with volume also has mass; otherwise null).
- **Properties panel**: the BOM table adds a Mass kg column and shows precise volume/mass; the footer shows precise volume/mass versus the bbox estimate; `bbox_volume_m3` stays as a compatibility field.
- **Tests and docs**: metrics unit tests in `crates/model/src/geometry.rs`; `crates/server/tests/bom.rs` covers precise volume/area/default S355 mass and custom-material total mass; e2e `bom.spec.ts` updated with a real component and new column/total assertions; ASSEMBLY §8, ROADMAP (8-4 ✅, Q7), NEXT_STAGE_PLAN, MODELER_HANDBOOK and CHANGELOG synced.

## [2026-12-24] — Batch-9 closure review and 8-5 domain panel filters/domain-aware drag

- **Batch-9 closure review**: added [PHASE_9_CLOSURE_REVIEW](PHASE_9_CLOSURE_REVIEW.md) (zh/en) recording P9-S0..S6 delivery and verification, boundaries/non-goals and verdict; selectively unfroze the 8-5 domain-panel filters and domain-aware drag slice.
- **Domain panel filters (8-5)**: the built-in component list in `DomainPanels` gains text search (name/category/tags/standard reference/param names) and a category select (`shared/domainFilter.ts`), filtered/total count, a no-match empty state and Clear filters; controls carry `aria-label` and visible focus.
- **Domain-aware drag (8-5)**: `activeDomain` moved to the shared store and activated/toggled by ribbon switches; domain panel drag payloads carry `domain`; `ThreeViewer` accepts drops only for the current active domain, warns and creates nothing on mismatch (`shared/domainDrop.ts`); the `+` button remains the keyboard/touch alternative.
- **Tests and docs**: unit tests `web/src/__tests__/domainFilters.test.ts` (filter/category/drop guard), e2e `web/e2e/domainFilters.spec.ts` (filter/empty/clear and drop match/reject); IA_SHELL §3.6, ROADMAP (8-5 ✅, Q7 update), NEXT_STAGE_PLAN, MODELER_HANDBOOK and CHANGELOG synced.

## [2026-12-24] — P9-S6 multi-agent orchestration (batch-9 baseline complete)

- **Domain agent routing**: `Orchestrator::detect_domains` detects building/civil/plant/mechanical domains from English/Chinese keywords in fixed order; 0 or 1 domain keeps single-pass parsing, while multi-domain requests fan out to dedicated domain agents.
- **Scoped agent calls**: `PromptParser::parse_plan_for_agent` appends `[agent:<domain>]` plus domain instructions to the system prompt, returns only that domain's steps, and returns `{"steps":[]}` for an empty scope which is skipped during merging; the mock provider supports deterministic agent-scoped responses.
- **Attribution and merging**: the five-agent merge flow defined in `AMIR_SPEC §3.4` lands; `plan.steps[].agent` records `building`/`civil`/`plant`/`mechanical`/`general`; conflict detection, ordering, validation and reference repair run on the merged set; `AiPlanPreview` shows the localised agent attribution.
- **Tests and docs**: domain-detection tests in `orchestrator.rs`, agent-parse/empty-scope tests in `prompt_parser.rs`, cross-domain plan test in `crates/amir`, cross-domain execution assertions in `crates/server/tests/amir_plan.rs`, e2e `aiPlan.spec.ts` attribution; API/AMIR_SPEC/ROADMAP/NEXT_STAGE_PLAN/GETTING_STARTED/CHANGELOG synced (batch-9 baseline complete, closure review pending).

## [2026-12-24] — P9-S5 reference auto-repair and re-validation (batch 9)

- **Bounded deterministic reference repair**: before preview validation the server repairs references in AI plan commands (`crates/server/src/lib.rs`): `selected` resolves to `selected_ids[0]` for a single selection; reference fields (`object_id`/`parent_id`/`source_object_id`/`new_parent_id`/`target_object_id`/`from_id`/`to_id`/`child_id`) that are not existing IDs but uniquely match an object name (case-insensitive) resolve to that object ID; multiple selections or ambiguous names stay untouched and keep their issue.
- **`plan.repairs[]` and re-validation**: records `{step, field, from, to, reason}` (`selected_ref` / `name_match`); the Omcom Validator runs again after repairs, and `can_apply` still requires zero issues; legacy `commands` are synced with the repaired references.
- **Client selection context and notes**: `OmniPanel`/`AiChat` send current `selectedIds`; `AiPlanPreview` renders an accessible "References auto-corrected" section (localised reason + step/field/from→to) while keeping explicit Apply confirmation.
- **Tests and docs**: `crates/server/tests/amir_plan.rs` covers selection resolution, unique-name match and multi-select no-guess; e2e `aiPlan.spec.ts` checks the UI repair note; AMIR_SPEC §3.5/§3.6, API reference, ROADMAP, NEXT_STAGE_PLAN and CHANGELOG synced (only multi-agent remains in batch 9).

## [2026-12-24] — Q7 freeze decision and P9-S4 local guidance retrieval citations (batch 9)

- **Q7 decision recorded**: stage-8 remainder (8-1 to 8-5) stays frozen until the batch-9 closure review, with only security/data-loss/regression fixes excepted; afterwards unfreeze slices by business value, evaluating 8-5 first. Synced `ROADMAP §5/§7.2/§7.3/§10` and `NEXT_STAGE_PLAN D1/D2`.
- **Local guidance retrieval (P9-S4)**: added `fixtures/standards/omnim-engineering-guidance.md` (project-authored non-normative guidance, no external standard text) and `crates/amir/src/rag.rs`: deterministic in-process BM25-style lexical search (ASCII + Chinese keyword tokens, top 3, minimum score 2.0), no network or embedding service; matched clauses are injected into the prompt context as `[ID] title`; `AMIR_RAG=0|false|off` disables it.
- **Citations and privacy boundary**: `AmirPlan.sources[]` returns `{id, title, source, snippet}`; `AiPlanPreview` adds an expandable Sources section labelled as non-normative local guidance; text is rendered escaped as untrusted content; no new telemetry or logs; `AMIR_RAG` documented in BUILDING/API/AMIR_SPEC §4.3.
- **Tests**: `crates/amir/src/rag.rs` unit tests (English/CJK keywords, unrelated empty results, deterministic order, prompt context), AMIR RAG toggle test, `crates/server/tests/amir_plan.rs` server citation assertions, e2e `aiPlan.spec.ts` RAG citation/no auto-apply and `axe.spec.ts` light/dark audits.

## [2026-12-24] — P9-S1..S3 AI plan preview, validation and human-in-the-loop (batch 9)

- **Multi-step plan and preview (P9-S1)**: AMIR parses `{"steps":[...]}` multi-step LLM responses; each step carries summary, explanation, confidence, risk and commands; `/api/amir/translate` and `/api/amir/chat` return `plan` (`steps/confidence/risk/can_apply/requires_confirmation/warnings`); the mock provider now matches longest keys first and prefers the latest user input, with multi-step/low-confidence/missing-target fixtures; new Rust unit tests and `crates/server/tests/amir_plan.rs`.
- **Preview-time validation (P9-S2)**: the server runs the Omcom Validator against the current project before responding and maps raw errors to stable issue codes (`not_found`, `unsupported_intent`, etc.) plus the original message; any issue sets `can_apply=false`; preview never mutates the model.
- **Trusted apply and human-in-the-loop (P9-S3)**: added `web/src/shared/aiPlan.ts` and `AiPlanPreview`: AI responses no longer auto-execute and first show steps/risk/confidence/validation issues/warnings; after explicit confirmation, Apply plan posts commands to `/api/omcom` in order and aggregates warnings, with discard/applied/error states and zh/en dictionaries; `AiChat` synced; 4 unit tests + e2e `aiPlan.spec.ts`; the AI plan preview passes `axe.spec.ts` in both light and dark themes.
- **Contract and docs**: AMIR_SPEC §3.1/3.2/3.5/§3.6 and the API reference updated; roadmap batch 9 status synced; next-stage mainline set to batch 9 AI compilation while the stage-8 remainder stays frozen under Q7.

## [2026-12-24] — Phase 8 release close-out, release artifacts and next-stage preparation (G1 25/25 · G2 37/37 · G3 34/34)

- **Phase-8 release and repository close-out**: `main b0bfb5f` merged `release/phase-8` and annotated tag `phase-8` was created/pushed; CI fixes synced to `develop` via PR #4 (`943b0aa`); merged task branches and the remote `release/phase-8` were deleted.
- **Release-process artifacts**: per `RELEASE_CHECKLIST`, delivered the [phase-8 release notes](../process/RELEASE_NOTES_PHASE_8.md) (schema unchanged, no migration), [support runbook](../process/SUPPORT_RUNBOOK_PHASE_8.md) (3 synthetic drills and KI-2026-01..04 register) and [ACR/VPAT draft](../process/ACR_VPAT_PHASE_8_DRAFT.md); `RELEASE_READINESS` §6 marks the three artifacts ✅ with links, while external ACR/VPAT sign-off remains pending (KI-2026-01).
- **Roadmap and next-stage preparation**: `ROADMAP` synced 7b ✅ and G1–G3 gate state, keeping the stage-8 remainder 🔀 and frozen pending decision (Q7); added [NEXT_STAGE_PLAN](NEXT_STAGE_PLAN.md) proposal listing carry-over items, candidate mainlines (suggesting batch 9 AI compilation closure, pending confirmation), initial candidate slices and decision list; no new code started.
- **Doc cleanup**: removed entries already closed in phase-8 from the technical-debt ledger (hard-coded colours, hard-coded English scan, accessibility semantics, unemitted error codes, performance budgets missing from CI, no e2e/visual/performance baseline).

## [2026-11-27] — G1 close-out: selection gestures and leave guard (UI-INT-01 ✅ · UI-DAT-06 ✅ · G1 25/25)

- **Manual screen-reader review signed off (UI-A11Y-05 ✅; G2 37/37 passed)**: reviewer ronekyng signed off 10/10 scenarios with no blocking issues on 2026-12-23, build `1d14aa1` (`agent/g2-batch4`) per the 10-scenario manual kit; register/kit/A11Y §6/readiness synced, G2 gate fully passed.

- **Hardware-GPU frame-rate re-test (UI-PRF-03 ✅; G2 36/37)**: optional fixture `e2e/perfHardware.spec.ts` + `playwright.hardware.config.ts` (CDP to Windows Chrome 158 headless / NVIDIA RTX 3050 / D3D11 / i5-12500H): 500-object orbit 60.2 fps (≥45), 2000-object orbit 60.1 fps (≥30), 2000-object static 60.8 fps (≥30), 5000-object static with storey filter 22.0 fps (≥20 floor; below 30 target), max frame 17.3 ms; skipped automatically in CI without a hardware GPU.

- **8-hour memory soak passed (UI-PRF-05 ✅; G3 34/34)**: the fourth 8 h run (478 × 60 s samples, CDP forced GC) measured 35.6 MB baseline/peak/final with 0% growth (budget ≤10%) and bounded 500-op undo/redo churn; fixed idle heap churn from `ViewCube3D` unconditional 100 ms setState and repeated external-file-check state writes; soak data/log moved to persistent `/root/.cache`.

- **Screen-reader pre-check coverage (UI-A11Y-05 progress)**: `e2e/a11ySnapshot.spec.ts` now captures ARIA snapshots for all 10 manual scenarios (home / workspace enter / tree keyboard / viewport description / Describe scene notification / properties / create form / leave guard / save success+failure announcements / zh-CN switch) into `/tmp/opencode/a11y-snapshots.json`; human screen-reader sign-off is still pending; Playwright dev server uses `--bypass-lock` to run alongside the 8 h soak.

- **G3 closure sprint (DS-05/10, A11Y-08, CMP-01, SEC-02, PRF-08 ✅; G3 33/34)**:
  - **DS-05**: 30 `--state-<role>-<state>` six-state tokens + doc matrix + unit test; **DS-10**: 27-component eight-state inventory, `ui.css` primitives, contract registry and unit test.
  - **A11Y-08**: dedicated polite/assertive live regions, event coalescing and 2 s progress throttle, wired for create/select/save success+failure; unit + e2e.
  - **CMP-01**: `npm run test:matrix` passes on Chromium 156 / Firefox 157 / WebKit 27.2, 3/3; CI adds a matrix job.
  - **SEC-02**: `OMNIM_ROLE=viewer|modeler|admin` server middleware enforces the capability matrix (403 `OMNI-AUTH-0001`) + command registry `requiredRole` hidden before render + shortcuts ignored; Rust/unit/e2e.
  - **PRF-08**: baseline committed and ±10% regression gate active (p95 within budgets); fixed the ThreeViewer resize echo loop (idle busy=0) and immediate properties-panel frame + skeleton (p95 56.2 ms); PRF-05 soak harness delivered and smoke-tested (8 h run pending).

- **Full 4 px spacing migration (UI-DS-07 ✅)**: all 242 off-grid spacing values (6/10/14/18/20/28 px across 205 declarations in `styles.css`) moved onto the 4 px scale (rounded down); tokens converged to `--space-1..6` (4/8/12/16/24/32) and 74 `var(--sp-*)` references were remapped; scan spacing_off_grid 242→0 with `--baseline` set to 0, while radius/shadow remain 0 off-scale.
- **i18n key-naming cleanup (UI-I18N-06 ✅)**: all 247 legacy-prefixed keys (17 prefixes) mechanically renamed into contract areas (panel/left/crumb/storey/grid/toolbar/viewer/nav/domain→shell.*, quick/layer/assy/pick→create.*, mat→lib.mat, avail→catalog.avail, feature→props.feature, catp→catalog.catp); 3 unused keys removed (unused=0); `check_i18n_keys.py` now makes off-area names a hard gate, with 0 missing/parity/naming violations; CODE_DEVIATIONS §7.14 closed. G3 27/34, remaining items are external/review dependencies.

- **5000-node tree virtualization (UI-PRF-07 ✅)**: the object tree is now a fixed 48 px virtual scroll list — `.object-tree-scroll` scrolls a total-height canvas that mounts only the visible window ±24 overscan rows absolutely positioned; expansion state lifted, and collapse/search/roving keyboard (flat `aria-level`)/Shift range selection/drag dispatch use visible row indices; e2e `treePerf.spec.ts` with a 5000-node fixture shows 38 rows initially, reaches the last row, and measures 60.4 fps over a 12,000 px/s 2 s sweep (≥50); the a11y case was adapted to flat-row semantics. G3 25/34.

- **Destructive-operation snapshots (UI-DAT-10 ✅)**: named snapshots stored next to the project in `.omnim.snapshots/` (label/time/object count/command ID); replace imports, >20-object property batches and failed feature rebuilds snapshot automatically; `GET /api/project/snapshots` lists them and `POST /api/project/snapshots/{id}/restore` restores as one undoable ReplaceProject; project settings lists snapshots and restore always offers Save-as first. Data-integrity domain ✅ 3/3.

- **Dependency report at open (UI-DAT-09 ✅)**: `GET /api/project/dependencies` resolves each object's `catalog_ref` series/component definition and checks standalone external series files; the UI groups missing series/definitions/files with counts and affected objects, “Locate…” reloads a `.omnimseries` and retargets the external ref, and “Continue read-only” only dismisses the report; a fully resolved project is silent; Rust fixture tests plus the full e2e flow. Data-integrity domain 🔀 2/3.

- **External modification detection and read-only mode (UI-DAT-08 ✅)**: server `FileState` (path/mtime/hash) with `/api/project/file-check`; a pre-save conflict returns 409 + `OMNI-IO-0008`, and save-as re-tracks the new file; the client checks on focus/every 30 s → read-only banner (Reload / Save as…) with Save and the palette Save command disabled; a deleted file reports missing; a Rust mtime-conflict test plus the full e2e flow. Data-integrity domain 🔀 1/3.

- **Coded four-part errors (UI-FBK-04 ✅)**: `notify.error(title, {code, reason, recovery, details})` renders title/reason/recovery/expandable details (catalogue code + technical text + copy details) in the toast; wired to save/open/create/IFC-import failures; the `--only errors` catalogue comparison stays enforced (0 violations); `e2e/errorDetails.spec.ts` forces a 500 and verifies the four parts plus copy.

- **Perf regression-gate mechanism (UI-PRF-08 🔀)**: `perf_percentiles.py` reads `web/tests/perf/baseline.json` and fails when any p95 exceeds +10%; the baseline awaits the reference machine (B9) and a missing baseline prints gate-inactive explicitly; wired into the CI perf job.

- **Funnel / error events / percentiles (UI-TLM-02/03/04 ✅, telemetry domain 6/6)**: all five funnel steps instrumented with a per-session random session_id (unit + e2e); `recordError()` validates catalogue codes, fixes a six-field payload, samples blocking 100%/recoverable 25%/validation 0% and mirrors the correlation id into the local log — wired to save/open/import failures and session drops; the perf fixture appends dimensioned samples, `perf_percentiles.py` aggregates p50/p95, and a CI perf job runs five repeats plus artifact upload.

- **RTL readiness closed (UI-I18N-07 ✅)**: directional icons (undo/redo/import/export/chevrons) carry the `data-dir="ltr"` hook and mirror automatically under `[dir='rtl']`; numeric readouts such as status coordinates/fps use `.num` (`direction: ltr; unicode-bidi: isolate; tabular-nums`); the `--rtl` scan now enforces both hooks; `e2e/rtlReadiness.spec.ts` verifies under `dir=rtl`. Only 2 G3 items remain 🔀.

- **Pseudo-locale pass + hardcoded strings cleared (UI-I18N-05 ✅)**: swept 112 accessible-name/placeholder literals (English defaults unchanged, full zh translations), shell JSX copy (only language self-names exempt), 23 command titles + 5 scopes (`titleKey`/`scopeKey`) and every toast/confirm string; the pseudo-locale e2e asserts no English leftovers and no overflow with a screenshot; dictionary at 899 keys with zero out-of-area keys.

- **Telemetry consent + versioned event dictionary (UI-SEC-05 ✅ / UI-TLM-01 ✅)**: `shared/telemetry.ts` event allowlist (12 baseline events, schema_version=1, typed props), off by default with explicit revocable consent, buffer cleared on refusal, counts bucketed, path-like/long/unauthorised values dropped; local buffering only, no collector and zero outbound requests; plain-language copy in Settings; unit tests read the TELEMETRY §2 doc for the dictionary comparison plus 6 PII-audit cases; e2e covers the consent gate and payload audit; instrumented app.start/project.create/open/save/theme/locale/diagnostics.export. Security domain 🔀 4/5, telemetry & support 🔀 3/6.

- **Pseudo-locale diagnostics (UI-I18N-05 🔀)**: `Locale` gains `pseudo` (storage-only, `<html lang="en-XA">`), `pseudoize()` adds ⟦⟧ + accents while keeping `{placeholder}`; `e2e/pseudoLocale.spec.ts` asserts a fully pseudoized settings dialog with no leaks or overflow plus a screenshot; it exposes the remaining hardcoded strings: 23 command titles and 61 accessible-name/placeholder literals (sweep batch pending).

- **DPI and zoom screenshot matrix (UI-CMP-03 ✅)**: `e2e/dpiMatrix.spec.ts` covers four DPI levels, three viewports and two zoom proxies (80%/200%), asserting no horizontal overflow, zero clipped title-bar buttons, non-overlapping docks, canvas tracking its host and a matching DPR, with a screenshot per cell; compatibility domain 🔀 4/6.

- **3D mice explicitly unsupported (UI-CMP-04 ✅)**: ADR-0013 decision record; the About dialog always states the policy and appends "detected but unsupported" when WebHID/WebUSB is granted and a 3Dconnexion vendor is visible; `inputDevices.ts` does best-effort detection (4 unit cases); compatibility domain 🔀 3/6.

- **RTL logical properties (UI-I18N-07 🔀)**: the `--rtl` scan (metric in the baseline) reports 64→0 physical layout properties (margin/padding/border sides, left/right positioning, text-align all logicalised); the `data-dir` icon hook and numeric bidi isolation remain (RTL is not delivered this round).

- **High-contrast semantic mapping (UI-DS-11 ✅)**: the §3.4 `data-theme="hc"` attribute is now honoured (the persisted value stays `high-contrast`, mapped by `themeAttribute()`); §3.4 gains the token mapping table (black surfaces/white text/#808080 borders/#4fc3f7 accent/no shadows/dual focus ring); the contrast audit reuses `highContrast.spec` plus the three-theme CRITICAL pairs in `theme.spec`.

- **Offline/degraded network (UI-CMP-06 ✅) and path-traversal tests (UI-SEC-03 ✅)**: connectivity monitoring (startup probe failure → blocking screen + retry; session drop → persistent banner, Save/Save-as and palette Save disabled, 1→2→4→8→15→30 s backoff retry; recovery announced); no offline queue; `e2e/offline.spec.ts`. Path-traversal tests now cover multi-level `..` and an in-root symlink pointing outside (unix); the existing canonicalise guard rejects them all with 400.

- **CSP and client hardening (UI-SEC-04 ✅)**: axum security headers on every response (contract CSP, nosniff, no-referrer); `--hardening` scan hard-gates (dangerouslySetInnerHTML only in the `&<>`-escaping console highlighter, `javascript:` URLs 0, post-install 0) and reports object-URL pairing 3/3; CI gains `npm audit --omit=dev --audit-level=high`, and `npm audit fix` clears six high advisories (vite/react-router patch-level) to 0; `e2e/securityHeaders.spec.ts` asserts the headers. Security domain 🔀 2/5.

- **`?` context help (UI-TLM-06 ✅)**: the left/right docks, bottom panel, viewport and title bar carry `data-help` markers; pressing `?` while focused announces the region description via `role=status` (`help.context.*`); in the palette, `?` explains the focused command — disabled commands give the reason (undo/redo/delete/select-all), enabled ones announce "title (scope)"; `?` in text fields is not hijacked; `e2e/contextHelp.spec.ts` with 3 cases; TLM-06 closed ✅, telemetry & support 2/6.

- **Local-only notice (UI-SEC-01 ✅) and help/about (UI-TLM-06 🔀)**: server `/api/system` (host/port/loopback/auth/data_dir) and `/api/changelog` (compile-time-embedded CHANGELOG); a first-launch security banner (dismissible, persisted) that becomes a permanent warning on non-loopback bindings; a new settings/about dialog (title-bar info button + palette) with a Security tab (bind/auth/data dir + copy diagnostics summary + export) and an About tab (version/build/server version/GPU/license/release notes), plus General (theme/language); `e2e/securityNotice.spec.ts` with 4 cases. SEC-01 ✅; TLM-06 🔀 (remaining `?` context help).

- **Diagnostics bundle export (UI-FBK-10 + UI-TLM-05 ✅)**: triggered from the palette Help group and the F1 help dialog; a dependency-free STORE writer produces `omnim-diagnostics.zip` (manifest/logs/commands/environment); the manifest carries app version/build hash/server version/route-table hash/project name+units; logs keep a 500-line ring buffer with `<root>/…` path sanitization; commands record the last 100 registry executions (id/time/result); environment carries UA/GPU capabilities/locale/theme; no geometry or object names, nothing uploads. The server gains `/api/diagnostics` plus a `ROUTE_TABLE` sync unit test; `e2e/diagnostics.spec.ts` + `diagnostics.test.ts` cover the format and privacy boundary.

- **High-contrast theme (UI-A11Y-07 ✅)**: the `data-theme="high-contrast"` token block (black surfaces/white text/saturated accent/≥3:1 borders/no shadows/1.5 px icons) with a 2 px white focus ring plus a 1 px black inner ring; the theme button cycles dark → light → high contrast; `prefers-contrast: more` auto-applies with no explicit choice; new `--button-fill*` tokens keep button text ≥4.5:1 in this theme; `e2e/highContrast.spec.ts` runs an in-page WCAG contrast audit and `theme.spec` checks the CRITICAL pairs across all three themes; register ✅, accessibility domain 🔀 6/8.

- **DS-07 style scan (UI-DS-07 🔀)**: `check_ui_contracts.py --spacing` now measures the drift — radius literals off the {2,4,6,8} set are zero, raw shadows zero, and 242 spacing values sit off the 4 px scale (2 px subgrid; the full 4 px migration needs a visual batch); `styles.css` also collapsed the odd 3/5/7/9 px spacing values and 3/5/10/12 px radii; the new metrics are guarded by `--baseline`.

- **WebGL2 detection and blocking (UI-CMP-02 ✅)**: `gpuCapabilities.ts` detects before the first scene build and caches per session; a missing WebGL2 context renders the blocking surface (requirement/GPU string/diagnostic JSON/export download, never a silent 2D fallback); missing EXT_color_buffer_float → NoToneMapping, MAX_TEXTURE_SIZE<4096 → 1024 shadow map, software rasteriser warns once per session; `e2e/webgl2Block.spec.ts` forced-failure + control, `gpuCapabilities.test.ts` 5 cases; register ✅, RELEASE_READINESS compatibility domain 🔀 1/6.

- **i18n key lint (UI-I18N-06 progress)**: `scripts/check_i18n_keys.py` landed and wired into `test-all.sh` — missing-key/zh-en-parity hard gates (0 violations; plural categories and tPlural base refs exempted), unused keys reported per version (3), duplicate values reported (51 groups); the legacy key-prefix deviation is recorded as CODE_DEVIATIONS §7.14; I18N_L10N §7 notes in both languages.

- **Reduced-motion support (UI-A11Y-06 ✅, first completed G3 item)**: a global reduce block in `styles.css` stops the pulse/skeleton-shimmer/aichat-bounce/progress-sweep animations and the toast slide-in while keeping static styling perceivable; the view cube has no easing and ≤100 ms opacity transitions stay; verified by `e2e/reducedMotion.spec.ts` (reduce + control groups under media emulation); register ✅, RELEASE_READINESS completeness tiers 🔀 1/6, accessibility domain 🔀 5/8.

- **Right-button gesture fix (INT §2)**: the canvas suppresses `contextmenu` unconditionally and right `pointerdown` is prevented, so the browser menu/back gesture no longer hijacks the viewport; right-drag orbits under `current` and pans under `contract` end to end, with the area-measure finalize path preserved; `e2e/navScheme.spec.ts` gains a right-drag pixel-diff + `defaultPrevented` assertion across both schemes.

- **Command-palette methodology fix + re-render path cleanup (PRF-02 progress)**: with `e2e/perf.spec.ts` reworked to long-task settle + in-page keydown→portal timing, palette open measures **7-8 ms** (≤120 ms ✓); the old 634-836 ms readings were a fixture artifact (the preceding interaction's mesh-build long-task tail and Playwright overhead were charged to the palette). Code side: `App` moved from a whole-store subscription to per-slice selectors (a `cursorWorld` write on pointer move no longer re-renders the workspace), the palette open flag moved to an isolated `paletteStore` (Ctrl/Cmd+K re-renders nothing outside the palette), the doubled perf-report JSON fix; PRF-01/02 register 📅→🔀.

- **Screen-reader review kit (UI-A11Y-05 progress)**: the viewport text alternative now includes the storey and is dictionary-backed (`a11y.viewport.*` with count/camera/storey), plus a palette **Describe scene** action that announces the summary through `role=status`; `docs/guides/A11Y_MANUAL_REVIEW(.zh-CN).md` ships the 10-scenario manual checklist and sign-off criteria; `e2e/a11ySnapshot.spec.ts` writes `/tmp/opencode/a11y-snapshots.json` for reviewer comparison; `a11y.spec` gains a storey-description assertion. Machine side: axe 0 serious violations; A11Y-05 moves 📅→🔀 pending reviewer sign-off.

### Added
- **Seven selection gestures (UI-INT-01 ✅)**: tree Shift+click range select (new anchor so focus does not race it) + `Ctrl/Cmd+A` selects every currently listed tree object; viewport box select now matches the contract — plain empty-space drag replaces the selection (left is otherwise inert under the contract nav scheme), `Ctrl/Cmd+`drag adds the hits; empty click clears and Esc cancels; `e2e/gestures.spec.ts` adds tree/viewport groups with a two-wall fixture (`/api/genrule`).
- **Three-way leave guard (UI-DAT-06 ✅)**: `LeaveGuardDialog` (Save and leave / Discard / Cancel) listing the project name and last-saved time; `Esc`=cancel and `Enter`=save (form submit = safe default); the title-bar back action and palette navigation share the same guard (`App.requestNavigate`); `beforeunload` still registers only while dirty; `e2e/data.spec.ts` gains the Save/Enter/Esc path.

### Changed
- Gate board: **G1 25/25 ✅ passed** (was 23✅/2🔀); delivery notes added to `INTERACTION §3` / `DATA_INTEGRITY §3.3` in both languages.

## [2026-11-10] — I18N-01 full externalisation close-out (UI-I18N-01 ✅ · CJK 988→51)

### Changed
- **Two real perf fixes (UI-PRF-01..04)**: the ~3.5 s re-mount stall was attributed to SwiftShader first-frame rendering (PCFSoft shadow maps + PMREM environment rendered by an always-on rAF loop); `ThreeViewer` now detects software rasterisers (disables shadows/env) and renders on demand (camera delta / scene mutation / interactive tool, mutators call `invalidate()`); the fixture gained a re-open measurement, a workspace_mount time-origin fix and replaced the broken idle probe (wall-clock, always 1) with Long Tasks — measured open/re-open 0.5-0.64 s (budget 3 s ✓), command palette 0.63-0.84 s (budget 0.12 s ✗, p95 re-run pending), idle main thread 0; PERFORMANCE contract notes and register updated.
- **UI-I18N-01 ✅**: every UI string now goes through `t()`/dictionary. This close-out batch clears the last high-frequency surfaces: `LibraryManagerPage` (full), `SeriesManagerPage` (full), `CreatePanel` remainder, `AddFeatureDialog` (14 parameter fields), `ComponentEditorPage` (role keys/failure toasts/constraint names), `EditorToolbar`, `AssemblyPanel` remainder, `AvailableComponentsPanel`, `FeaturePanel`, `GridPanel` (full), `MaterialBrowser` (full), `DomainPanels`/`CatalogParams`/`MainToolbar`/`ThreeViewer`, the creation pick-hint set (`pick.*`), `validateForm` strings (`create.err.*`), `catalog.ts` keyification (`DOMAIN_GROUPS` labelKey/labelKeys → `nav.group.*`/`nav.type.*`; `objectTypeLabelKey` + kernel `hasMessage`), `MATERIAL_CATEGORY_KEYS` (`mat.cat.*`), and panel-registry `titleKey`. Residual machine-scanned CJK: **51 runs** = layer templates / default material names 50 runs (model data per I18N §1) + language self-name 1 run (§3 "中文").
- Dictionaries gained ~260 new keys (`create.*`, `layer.*`, `mat.*`, `library.*`, `series.*`, `assy.*`, `toolbar.*`, `catp.*`, `viewer.*`, `avail.*`, `feature.*`, `grid.*`, `pick.*`, `create.err.*`, …); zh/en share keys by unit test; multiple specs force zh-CN.
- Gate board updated: **G2 32/37** (I18N-01 🔀→✅); the debt-ledger entry "UI strings not externalized (31 files)" is replaced by "hard-coded English JSX not yet scanned" (📅 follow-up).

## [2026-11-04] — G2 closing batch II (SHL-09/11 · FBK-03 · DS-01/06/12 · INT-05/10/11 · CMP-05)

### Added
- **Single shortcut registry (UI-INT-03 ✅)**: `app/commands.ts` `buildWorkspaceCommands` is the single producer of the command array; the new `global_keydown` gate collapses window keyboard listeners to an allow-list; the component editor attaches its page keys to the shell container.
- **Configurable viewport navigation (UI-INT-12 ✅)**: registry command `view.nav` toggles shipped/contract schemes (contract: left inert = selection-only, middle orbit, right pan), `omnim.nav` persistence + `applyNavScheme`; the SHIFT+middle mapping and contract-default stay in CODE_DEVIATIONS §7.
- **Project metadata & auto-save semantics (UI-DAT-04/05/07 ✅)**: `GET/PUT /api/project/meta` (file rename transaction); title-bar Project settings; every mutation persists, disk failure logged non-blocking, zero-loss reopen (`project_meta.rs` / `e2e/meta.spec.ts`).
- **i18n kernel & language switcher (I18N-02/03/04 ✅, I18N-01 🔀)**: `shared/i18n.ts` + dictionaries, title-bar switcher with instant switching/`<html lang>` sync; status bar & save-state copy externalised; `e2e/language.spec.ts`.
- **Unit suffixes everywhere (UI-INT-10 ✅)**: all numeric CreatePanel inputs carry a `.field-unit` (m/mm layers: elevations/offsets/sections/primitives/linear coordinates) and catalog params echo `{value} {unit}`; `e2e/units.spec.ts`.
- **1280×720 walkthrough (UI-CMP-05 ✅)**: the CMP-05 block in `e2e/narrow.spec` (full layout usable, no folding/blocking notice).
- **Context-menu keyboard invocation confirmed (UI-INT-05 ✅)**: Shift+F10 menu with menu/menuitem roles, arrows and Esc (`e2e/a11y.spec`), contract §6 annotation added.
- **Viewport token pair (UI-DS-12 ✅)**: `--viewport-label-*` fully defined in both themes; theme.spec covers live switching/AA contrast; contract §10 annotation.
- **Token gate confirmation (UI-DS-01 ✅)**: `--tokens` runs colors/colors_func = 0 (the existing gate is the evidence).
- **Single type scale & tabular numerals (UI-DS-06 ✅)**: every `font-size` in styles.css is on `--fs-*` (new subtitle/title/display steps); the new `font_size_raw` gate = 0; body-wide `tabular-nums`.
- **Double-click semantics closed (UI-INT-11 ✅)**: divider double-click resets the width; INTERACTION §7.4's context table matches the code (tree row = in-place rename).
- **Narrow-band folding (UI-SHL-11 ✅)**: 1024–1279 px folds both docks to 44 px icon strips (left icons re-open a drawer, right dock via per-panel strip icons, ≥1280 restores, <1024 blocking notice wins); `e2e/narrow.spec.ts`.
- **Floating panel drag / resize / position persistence (UI-SHL-09 ✅)**: drag strip + corner resize; `clampFloating` (32 px margins / 260×180 min); `omnim.layout.v1.floating[]` per panel id, restored on reload; `e2e/floating.spec.ts`.
- **Import progress past 1 s and cancellation (UI-FBK-03 ✅)**: indeterminate progress (role=progressbar) + elapsed time; cancellation via AbortController; a server-side cancel endpoint is backlog; `e2e/importProgress.spec.ts`.

## [2026-11-03] — Phase 8-1/2/3/4 and the first 8-5 slice: domain delivery batch

### Added
- **i18n kernel & language switcher (G2 · I18N-02/03/04 ✅)**: `shared/i18n.ts` (`t()`/`tPlural()`/`useI18n()`; detection order stored choice → navigator intersection → zh-CN; missing keys fall back to en-US; `Intl.PluralRules` plurals; coordinate/grouped-count/short-date/clock/angle formatters), `i18n/{zh-CN,en-US}.ts` dictionaries, a title-bar switcher that applies instantly without reload, persists to `omnim.locale` and syncs `<html lang>`; 19 unit tests + `e2e/language.spec.ts`. Title bar / leave-confirm / save-as strings externalised (I18N-01 🔀).
- **Domain panel content (first 8-5 slice)**: the ribbon domain switches also open the matching right-dock panel (mechanical = motion-joint list queried by selection via `?object_id`; building = grouped door/window schedule with refresh). Explicit empty states, retry on load failure; panels ride PanelRegistration/token styles with no new literals.
- **Opening panel variants**: door/window requests accept `leaf_count` (doors 1–2 / windows 1–4 with mullions), `with_sill` (outward sill slab) and `with_lintel` (spanning beam); objects record the frame-variant properties.
- **Door/window schedule**: `GET /api/schedules/openings?root_id=` groups Door/Window objects over the root's subtree (or the whole project) by (type, opening size [mm], frame variants).
- **Terrain TIN fitting**: `genrule: terrain` fits a Bowyer–Watson triangulation from ≥3 survey points (`ObjectType::TerrainModel` surface mesh + survey/stats properties); duplicate XY keeps the first elevation, collinear surveys are refused.
- **Elevation query & earthwork**: `GET /api/terrain/{id}/elevation?x=&y=` barycentric lookup (404 outside the hull); `POST /api/earthwork` (inline points or a terrain object + design_z/cell) integrates grid cut/fill/net; outside-hull cells are counted, not extrapolated.
- **Bridges/tunnels follow the full alignment**: new `genrule: bridge` (layered deck, bridge × linear) and `genrule: tunnel` (circular lining tube swept along the full polyline via the pipe kernel) — replacing the first→last-point-only construction.
- **Branched piping**: pipe requests support `branch_of`/`branch_point`/`target` — the branch point snaps onto the host route (tolerance 0.1 m), creating a tee fitting + a routed branch pipe (Pipe-Path instantiation) in one undo step.
- **Motion joints**: `/api/joints` (revolute/prismatic/fixed/spherical) — axis normalization, paired-limit validation (radians/metres), unordered-pair same-kind dedup; deleting an endpoint object cascades the touching joints and one undo step restores the object and the joint.
- **BOM/quantity endpoint**: `GET /api/objects/{id}/bom` returns **all descendants** of a container (kind=component/part/proxy, catalog source, bbox volume in m³) with `totals`; a leaf returns itself; unknown id 404. The properties panel renders the table for selected Assembly containers (with a "bbox estimate" total).
- **Tree row grid layout fix**: nested subtrees used to be flex siblings that squeezed the row label to zero width (clicking an assembly row selected a child); rows are now grid.

### Added
- **Terrain TIN fitting**: `genrule: terrain` fits a Bowyer–Watson triangulation from ≥3 survey points (`ObjectType::TerrainModel` surface mesh + survey/stats properties); duplicate XY keeps the first elevation, collinear surveys are refused.
- **Elevation query & earthwork**: `GET /api/terrain/{id}/elevation?x=&y=` barycentric lookup (404 outside the hull); `POST /api/earthwork` (inline points or a terrain object + design_z/cell) integrates grid cut/fill/net; outside-hull cells are counted, not extrapolated.
- **Bridges/tunnels follow the full alignment**: new `genrule: bridge` (layered deck, bridge × linear) and `genrule: tunnel` (circular lining tube swept along the full polyline via the pipe kernel) — replacing the first→last-point-only construction.
- **Branched piping**: pipe requests support `branch_of`/`branch_point`/`target` — the branch point snaps onto the host route (tolerance 0.1 m), creating a tee fitting + a routed branch pipe (Pipe-Path instantiation) in one undo step.
- **Motion joints**: `/api/joints` (revolute/prismatic/fixed/spherical) — axis normalization, paired-limit validation (radians/metres), unordered-pair same-kind dedup; deleting an endpoint object cascades the touching joints and one undo step restores the object and the joint.
- **BOM/quantity endpoint**: `GET /api/objects/{id}/bom` returns **all descendants** of a container (kind=component/part/proxy, catalog source, bbox volume in m³) with `totals`; a leaf returns itself; unknown id 404. The properties panel renders the table for selected Assembly containers (with a "bbox estimate" total).
- **Tree row grid layout fix**: nested subtrees used to be flex siblings that squeezed the row label to zero width (clicking an assembly row selected a child); rows are now grid.

## [2026-11-02] — G2 design-system / accessibility slice

### Added
- **Semantic tokens and dual themes**: `globals.css` is the single token source with surface/border/text/accent/status/button/syntax/viewport layers; the light theme overrides every colour token and `theme.spec.ts` covers reload-free switching, persistence and AA contrast in both themes.
- **Z-index scale**: §7 `--z-*` tokens replace every magic number; a `zindex` contract check prevents regressions.
- **Single icon set**: title bar, tree, tabs, library/series managers, sketch features and domain quick actions now use 16×16 monochrome SVGs; emoji/pictographic icons are at zero.
- **Dialog and focus contract**: `useDialogFocus` centralizes the focus trap, inert background, Esc and focus restore; destructive confirms default to Cancel.
- **Destructive impact**: deletes state container descendants by type, promoted children for non-containers, and undo; the tree context-menu path now uses the same confirmation.
- **ARIA and keyboard**: object tree `tree/treeitem` with roving Tab/arrows/Enter/Home/End; `tablist/tab/tabpanel`; toolbar, menu, property table, toast and viewport semantics; `F6` region cycling plus route-heading and error-fallback focus.
- **axe audit**: launch, open, create, select, failed save and error fallback are covered by `axe.spec.ts` with 0 violations; run it with `npm run test:a11y`.
- **Undo/redo regression**: 60-step depth, 200-command cap, redo replay and grid-update endpoint now have explicit assertions.
- **Command surface**: `Ctrl/Cmd+K` palette (filter, arrows, Enter), `F1` shortcut help and global undo/redo shortcuts; a keyboard-only J1 (create storey + save) walkthrough is now covered.
- **Inline rename**: tree rows enter an input on F2/double-click, commit on Enter/blur, cancel on Esc; property rows navigate with ↑↓/Home/End.

### Fixed
- **Duplicate tokens and build failure**: removed the duplicated `:root` block in `styles.css`; repaired the dangling toast `max-width` that broke `vite build`.
- **Sample-project 409**: the project home could race an empty list or an orphaned slug; it now waits for the list, dedupes by display name and file slug, and retries a 409 with a suffix.
- **Tree keyboard double-move**: nested `treeitem` keydown bubbling moved focus twice; only the event-source row acts now.

## [2026-10-30] — Creation display & orientation fixes

### Fixed
- **New walls/slabs/roofs/floors were invisible**: PathSweep/genrule domain objects carry metre-scale geometry, but `/api/mesh` scaled every object with a `catalog_ref` by 0.001 as if it were millimetres (a 5 m wall became 5 mm). Only genuine catalog `Component` instances (template geometry authored in mm) are scaled now; domain objects render in metres.
- **Beams/pipes/ducts were created vertical**: catalog templates extrude along local +Z, and the old placement only sent a Z yaw, which cannot lay the length axis onto the picked segment. `InstantiateCatalogOperation` now accepts an optional `rotation` quaternion (applied before the position translation); the UI derives it from local +Z → picked direction and anchors the part at the segment start. The duplicate midpoint translation after catalog linear creation was also removed.

## [2026-10-30] — Assembly container + parts

### Added
- **`POST /api/assemblies`**: creates an `Assembly` **container** whose direct children are ordinary objects — catalog `Component` parts (`catalog_ref`, feature-tree geometry, params in mm, pose in m) or primitive `Part` bodies (box/cylinder/sphere/cone, baked pose). Creation is one `Command::CreateBatch` (including instantiation sketches), so it is a single undo step.
- **Subtree delete**: `DELETE /api/objects/{id}?cascade_children=true` (the default for containers) removes every descendant and snapshots the subtree in `DeleteCascade.deleted_children`; one undo restores the whole subtree.
- **Cascading transform**: `PUT /api/objects/{container}/transform` applies the matrix to every direct child and records one grouped undo entry (`Command::Batch`).
- New OMCOM surface: `ASSEMBLY_CREATE` (130) with `CreateAssemblyOperation`, `DELETE_OBJECT_SUBTREE` (131); the AssemblyPanel now supports catalog parts with parameter editing plus primitive parts and pose inputs.

### Changed
- An `Assembly` object is now a structural container (no geometry of its own) instead of an opaque merged mesh. The legacy `POST /api/genrule` `type: "assembly"` path remains for scripts and the built-in equipment types (`Stair`, `AHU`, `Chiller`, `Transformer`, `Reactor`) that reuse `AssemblyGen`.
- Route table: 87 unique paths / 88 registrations.

### Not implemented (known gaps)
- Per-part live placement (poses are baked), BOM/quantity endpoint, kinematic joints and nested assemblies — tracked in [ROADMAP](ROADMAP.md) and the [ASSEMBLY](../specification/ASSEMBLY.md) contract.

## [2026-10-30] — Audit remediation cycle (code / docs / UI-UX)

### Fixed
- **Model P0/P1**: `remove_containment` deleted from the vector and rebuilt both indexes; stirrup `z` now spreads along the rebar cage; `resolve_param` honours operator precedence (`1+2*3 = 7`); `set_parent` is atomic with a cycle guard; `CatalogStore.by_category` is rebuilt on deserialize; object deletion cascades (children promoted, relations/lifecycle/breakdown cleaned) with one-step undo (`DeleteCascade`); create-time `ifc_class`/`tags` writes are recorded as `ModifyObject`.
- **Fake success (omcom/amir)**: unknown sketch-constraint codes and out-of-range entity/constraint indexes now fail with rollback; array fan-out capped at 10k; AMIR `amir-undo`/`amir-redo` sentinels routed to the real `Executor::undo/redo`; failed sketch solves no longer write back coordinates; approximate boolean/chamfer/fillet now surface `warnings` (new `ExecutionResult.warnings` field, consumed by the console and AI panel).
- **IFC**: statement splitting is a string-literal-aware state machine (names with `;` survive), `''` escaping fixed, recursion depth caps on `parse_value`/`convert_ifc_item`/placement chains.
- **Server**: unauthenticated API now binds loopback by default (`OMNIM_HOST` to publish); import endpoints confined to allowed roots (traversal + symlink escapes rejected, including `/api/omcom` `LoadSeries`); export artifacts moved to `~/.omnim/exports` with nanosecond suffixes; 100 MB body limit scoped to IFC import; failed auto-save surfaces `persist_failed` in the response.
- **Web**: all 31 `api.ts` methods funnel through `request`/`requestVoid` (non-ok throws) with contract tests; 17 swallowed `.catch(() => {})` sites now report; Assembly/LayerEditor/catalog panels carry unit labels; the "Unsaved changes" false alarm now reads "Auto-saved server-side · Ctrl+S to snapshot"; grid spans use a semantic toggle; default object names dropped timestamps for `<prefix>-<nnn>`; constraint toolbar has titles/aria labels; sketch canvas adopted the shell graphite palette.

### Changed
- CI: `clippy --all-targets` (failures now visible) and `web` typecheck step; `check_write_paths.py` refuses to pass when it scans fewer than 20 handlers.
- Measured: 467 Rust tests (was 454), 100 web tests (was 94), 0 clippy errors under `--all-targets` (was a compile failure), `check_docs.py --strict-parity` green with no permanent exemptions.

### Not implemented (known gaps)
- G2/G3 frontend items: full token migration (712 hard-coded colours), i18n, A11Y, editor visual unification, icon-system rework.
- Structural debt tracked in the audit progress notes: server auth middleware/`TimeoutLayer`, persist off the write lock, omcom file split + `Result` executor, real CSG kernel, `App.tsx` selector granularity, react-query hooks enable-or-remove, clippy warning backlog ratchet.

## [2026-10-30] — Workspace shell re-layout (P9-S3)

### Changed
- **Toolbar is a real ribbon row**: the floating centered pill is gone; the command bar spans the workspace, groups Create/Modify/History/Exchange/Editors/Disciplines with separators, never shrinks labels into vertical text, and scrolls horizontally only when needed.
- **Left dock tabs**: Objects and Grids are separate tabs (object count badge) instead of stacked panels; the redundant "OmniM Editor" heading is removed and the tree gets the full dock height.
- **Grid editor**: the cramped inline form is replaced by labelled Label/Direction/Coordinate/From/To fields with full-width actions and a scrollable line list.
- **Viewport chrome**: the view tool strip is a 42 px edge rail; the storey selector moved to a top-left viewport control; the shortcut hint is a compact bottom-right chip.
- **Title bar**: duplicate project name in the breadcrumb removed, clean-state save text hidden, Save/Save-as/Reset grouped; the default tool is now "none" instead of an always-active Transform.
- **Bottom dock**: collapsed Console/AI tabs sit on the viewport edge without the previous empty strip.
- **Polish**: the grid form follows its list instead of being pinned to the bottom; the shortcut hint is a compact chip with the full list in its tooltip; the Component action has a stable width and group separators have more air.

### Not implemented (known gaps)
- No visual/e2e regression test for this re-layout; requirement statuses stay partial until the screenshot/e2e evidence exists.

## [2026-10-29] — G1 project home (P9-S2)

### Added
- **`/projects` home**: new project name, sample project, current session card, recent/available table with size, modified time and missing-file badge. Recent entries live in `localStorage` (`omnim.recent.projects.v1`, max 10) and never in the project file.
- **Project session API**: `GET /api/projects` (existing `.omnim` files with name/size/modified), `GET /api/projects/current` (`open` flag survives only while the server session does), `POST /api/projects/new` (unique slug, optional sample seed, writes the file, clears undo), `POST /api/projects/open` (loads, retargets saves, clears undo).
- **Sample project**: two storeys (0 / 3.9 m) and a four-line grid (A/B, 1/2), geometry-free so it opens instantly.
- **Workspace gating**: after a server restart the workspace redirects to `/projects` until the user opens/creates a project; the title-bar project name also returns to the home with an unsaved-changes prompt.
- **Allowed-root enforcement**: relative paths resolve under `OMNIM_PROJECTS_DIR` (default `~/.omnim/projects`, or the current project's parent); `..`, outside absolute paths, non-`.omnim` names and symlink escapes are rejected with `400` for open and save-as (`UI-SEC-03`).

### Changed
- Routes: 86 unique paths / 87 registrations (+4 project-session endpoints).
- Frontend tests: 9 files / 94 tests; Rust 454.
- Default project file moves to the project root instead of the server working directory.

### Not implemented (known gaps)
- Project metadata editing (`UI-DAT-07`), dependency report (`UI-DAT-09`), autosave/recovery (`UI-DAT-04/05`), missing-file "locate…", in-app navigation guard and theme/loading-state work.

## [2026-10-29] — G1 alpha shell and reliability (P9-S1)

### Added
- **Docked workspace shell**: properties dock on the right by default (260–600 px), width and dock mode persist in `localStorage` under `omnim.layout.v1`, and **Reset layout** restores the documented defaults. A blocking notice appears below 1024 px.
- **Title bar and status bar**: project name with dirty mark, breadcrumb (`Project / Workspace / tool`), explicit **Save** / **Save as…**, and a read-only status bar with cursor coordinates, selection, units and save state (FPS only in developer mode).
- **Error isolation**: application-, workspace- and panel-scoped `ErrorBoundary`; a crashing panel keeps the shell usable and offers Retry.
- **Shared dialog + notification layer**: `ConfirmDialog` (Escape cancels, Enter confirms) replaces every native dialog; `notify` lets non-hook modules raise typed toasts. Error toasts now persist until dismissed.
- **Explicit save state machine**: `saveState.ts` (clean/dirty/saving/failed, last-saved clock), `Ctrl/Cmd+S`, `beforeunload` interception while dirty, and `POST /api/project/save-as` (validates `.omnim`, retargets the session).
- **Auto-naming**: `naming.ts` implements `Type-nnn` with lowest-free reuse and duplicate suffixes, wired to creation, quick-create, child objects, duplication and drag-instantiation.

### Changed
- Routes: 82 unique paths / 83 registrations (added `/api/project/save-as`).
- Frontend tests: 8 files / 91 tests; Rust 450. UI contract scan: native dialogs 0.

### Fixed
- Removed the parallel-test race behind the intermittent `test_find_and_rebuild_catalog_instances` failure: tests that may re-seed the global `LIBRARY` now serialize through `LIBRARY_TEST_LOCK`.

### Not implemented (known gaps)
- Project home (`/projects`) and open/new endpoints (`UI-DAT-01`); in-app navigation guard for unsaved changes (`UI-DAT-06` is `beforeunload` only); dark/light theme (`UI-DS-02`); loading/empty states and editor breadcrumbs.

## [2026-10-29] — Frontend documentation baseline (G0)

### Added
- **Product layer** (`docs/product/`): vision and scope, personas and five journeys, a 96-requirement PRD, and a requirements traceability register (RTM).
- **UI contracts** (`docs/specification/ui/`): shell/IA, design system, interaction, feedback and errors, data integrity, accessibility, i18n, performance, compatibility, security, telemetry — 11 bilingual pairs.
- **Truth layer**: `WEB_ARCHITECTURE` (current state with measured debt), `FRONTEND_MATURITY` (ISO/IEC 25010 scorecard, 1.7/5), `FRONTEND_BASELINE`, `RELEASE_READINESS` (G0–G3).
- **Process layer**: definition of done, design operations, release and support checklist, and the G0 independent review record.
- **Reference**: keyboard map and a stable `OMNI-*` error-code catalogue.
- **Tooling**: `scripts/check_ui_contracts.py` (requirement IDs, keymap conflicts, error codes, debt metrics with `--strict`), `scripts/gen_keymap.py --check`; both plus `npm test` are now in CI. `check_docs.py` also validates front matter.

### Changed
- **Gate rebalance (O1):** six completeness requirements moved from G2 to G3 (`UI-DS-05/07/10`, `UI-A11Y-06/08`, `UI-I18N-05`); `UI-DS-08` retained at G2. Gate totals are now G1 25 · G2 37 · G3 34. Status totals remain ✅1 · 🔀17 · 📅78.
- **Corrected claims**: 81 unique REST paths (was 79/83/"~120"), 731 hex + 61 rgb/hsl colour literals, 858 CJK runs across 31 files, 63 emoji occurrences, minimum supported width 1280×720 with 1024–1279 degraded, `FCP ≤1.2 s` separated from `FMP ≤2.5 s`.
- **Fixed stale references**: `OmcomConsole.tsx` → `OmniPanel.tsx`, `CatalogBrowser.tsx` → `AvailableComponentsPanel.tsx`; `test-all.sh` no longer runs web tests twice.

### Not implemented (known gaps)
- Visual baseline screenshots, the performance reference machine, e2e/visual/a11y/perf suites, and English-literal detection in the string scan. Tracked as O3–O6 in the G0 review record.

## [2026-10-29] — Storey view + section link (P8-S4c)

### Added
- **Storey view selector** in the viewer toolbar: "全部楼层" plus one entry per `BuildingStorey` (labelled with its elevation). Selecting a storey filters the viewport to objects associated with it (`level_id`, falling back to `bottom_level_id`; unassigned geometry stays visible) and enables a plan section cut 1.2 m above the storey datum. Clearing the selection restores everything and disables the storey-driven section.
- **`/api/mesh` carries storey association** (`level_id`, `bottom_level_id`, `elevation`) so the filter is client-side; the mesh endpoint shape is otherwise unchanged.

## [2026-10-29] — Pipe instance connectors + elbow fittings (P8-S4b)

### Added
- **`OmniObject.instance_connectors`** (serde default): physical attach points with position, outward unit direction, bore (m) and an optional connection type code. Routed pipes create `start`/`end` connectors (bore = 2·radius).
- **Connector binding in `connect()`**: the nearest connector pair is selected, `from_point`/`to_point` are recorded (previously always empty) and `connection_detail` names the pair (`from:end;to:start`). Bore mismatch (> 1.5 mm) and type-code mismatch → `400`. Objects without instance connectors behave as before.
- **Elbow fittings**: each internal bend of a routed pipe creates a `Fitting` object (object type 307, parented to the pipe, `fitting_type: "elbow"`, bore) — placeholder sphere at 1.15× radius until real mitered/arc geometry lands.
- `Command::CreateBatch`: a routed pipe and its fittings are created as **one undo step** (`record_create_batch`), instead of N separate entries.

## [2026-10-29] — Pipe routing on the feature-tree path (P8-S4a)

### Added
- **`PathSweepSection`** (`Layered` | `Circular { radius }`) on `PathSweepParams` (serde default keeps old projects loading) and a `Circular` template step kind.
- **`Pipe-Path`** seeded ComponentDef + feature-tree template; routed `genrule: "pipe"` now instantiates it (`PathSweep` circular section) instead of building a loose mesh — the route remains recorded (`route_points`/`pipe_radius`/`route_length`), and the mesh is byte-identical to the `gen_rule::pipe_route` kernel (parity test).
- Straight pipes (no path) keep the legacy mesh builder; level-driven extent height adjustments only apply to layered sections.

## [2026-10-29] — Pipe routing (P8-S3c)

### Added
- **Routed pipes** (`POST /api/genrule`, `genrule: "pipe"` + `path`): a circular section is swept along the picked N-point polyline through the LinearComponent kernel — bends are continuous/mitered rather than disjoint cylinders. The route is recorded on the object (`route_points` JSON, `pipe_radius`, `route_length`), the object type is `PipePlant`.
- Validation: `< 2` points, a closed path, zero-length segments and `radius ≤ 0` all return `400` **before** the object is created (no orphans), and a series-selected routed pipe no longer falls into the straight catalog path.
- Legacy `pipe` (no path, `length` + `radius`) is unchanged.

### Still open
- Branches, fitting/elbow objects and a feature-tree pipe template remain out of scope; the routed pipe is a mesh-based Linear-family path (recorded transitional in CODE_DEVIATIONS §6.3).

## [2026-10-29] — Standalone openings (P8-S3b)

### Added
- **`ObjectType::Opening` (116)** mapped to `IfcOpeningElement` (import + export): a host-relative **void volume** created through `POST /api/genrule` (`genrule: "opening"`) with `wall_id`, `opening_width`, `opening_height`, `position_x/z`. The host must be an existing `Wall` (404/400 otherwise); the opening is parented to it and records `host_wall_id`. Created/deleted through the single write path (undo/redo covered).
- Web: `opening` appears in the building type list and reuses the door/window host form (target wall + opening size + offsets).

### Still open
- The host wall mesh is **not** re-cut (feature-tree geometry stays authoritative; same transitional behaviour as doors/windows). Recorded in the capability matrix.

## [2026-10-29] — Grid datum UI + viewport (P8-S3a)

### Added
- **轴网 panel** (left dock): list/add/edit/delete grid lines (`label`, axis family, coordinate, extents), wired to `/api/grids`; mutations trigger a scene reload.
- **Viewport rendering**: datum grid lines are drawn as coloured axis lines (numbered vs lettered families) with tag sprites at the extents; 0/0 extents render as a bounded ±20 m span. Purely a datum overlay — never part of picking or the mesh sync.

## [2026-10-29] — Level UI + IFC elevation export (P8-S3)

### Added
- **Level selectors in the creation panel**: walls/slabs/floors/roofs offer bottom/top storey selects (options from `GET /api/objects`, sorted by elevation, labelled with metres). Values flow into the `layered` genrule and the generic `POST /api/objects` body; the pair is client-validated (both-or-neither, distinct) and server-validated (ordering).
- **IFC elevation export**: `IFCBUILDINGSTOREY` is written schema-shaped (10 attributes) so the native `Elevation` attribute carries `OmniObject.elevation` (`$` when unset); export stays importable.

### Still open
- Catalog `Component` (Extrude-feature) placements are not re-evaluated from level constraints; plain box geometry still gets the datum only.

## [2026-10-29] — Level-driven vertical extent (P8-S2)

### Added
- **`bottom_level_id` / `top_level_id`** on `OmniObject` (both-or-neither): the base resolves to the bottom storey's elevation and, for path-driven (`PathSweep`) geometry, the path base shifts onto that level and the sweep height becomes `top − bottom`. Top must be above bottom; a storey without an elevation counts as 0 m.
- **Storey-elevation cascade**: changing a storey's `elevation` re-resolves every constrained object inside **one undo step** (`Command::ModifyObject.cascade` carries before/after images; redo is symmetric).
- API: `POST`/`PUT /api/objects` accept the extent refs; the `layered` genrule variant validates them **before** instantiating (no orphan objects on rejection).
- Deleting a storey still referenced by `level_id`/`bottom_level_id`/`top_level_id` is rejected with **400** ("detach them first").

### Fixed
- **Layered genrule + selected series** no longer 400s with "series not supported for this type": the layered family always takes the path-driven template route and carries the series id as metadata.

### Still open
- Plain-geometry objects receive the `elevation` datum only (mesh not rewritten); catalog `Component` (Extrude-feature) placements are not re-evaluated from level constraints yet. IFC export of the elevation value remains planned.

## [2026-10-29] — Building datum: storey elevation & grid (P8-S1)

### Added
- **Storey datum elevation**: `OmniObject.elevation` (optional, metres, IfcBuildingStorey.Elevation) on create/update; the web CreatePanel takes an elevation input for `storey` (negatives allowed for basements).
- **Level attachment**: `OmniObject.level_id` — objects can attach to an existing `BuildingStorey`; the omcom validator rejects unknown ids and non-storey targets (400 with the reason). `top_level_id`/`bottom_level_id` auto-adjust remains planned (DATA_MODEL §5.8 note).
- **Grid datum** (`Project.grids`, new `crates/model/src/grid.rs`): grid lines are datum annotations, not objects — `POST/GET /api/grids`, `PUT/DELETE /api/grids/{id}`, labels unique per axis family (`along_x` numbered / `along_y` lettered), sorted listing, undo/redo via three new ops (omcom oneof 74–76, actions 231–233) and persistence with the project (serde default keeps old `.omnim` files loading).
- **Web**: storey elevation field + validation; `createInitialForm('storey')` now defaults `IfcBuildingStorey` (was `IfcWall`) and elevation `0`.

### Fixed
- **`ModifyObject` undo now covers every modifiable field** — a Wave 1 gap left `ifc_class`/`tags` edits unrestorable, and redo was a no-op; the command now carries an after-image and undo/redo are symmetric (P8 fields ride along).
- **`POST /api/objects` returns 400 with the validator's reason** on validation failure (previously a bare 500).
- Docs: capability matrix "78 routes" line was stale pre-Wave-1 — route counts now consistent at **83** (API.md, matrix, both languages).

## [2026-10-28] — Series & connection enforcement (Wave 4)

### Added
- **Series gate enforces specs** (audit P0-5): when a series is loaded and the component is reachable, the located `SpecComponent` enforces `ParamConstraint` (`fixed` equality, `min`/`max` bounds → 400 with the reason) and applies `SpecComponent.material` to the instance (id → case-insensitive name; unresolvable → 400 listing available materials).
- **`connect()` hardening**: rejects self-connections and duplicate pairs, accepts `?connection_type=` (structural default), and checks connector `connection_type_code` compatibility between catalog instances.
- **`ConnectorDef.up_x/y/z_expr`** (proto + model + `/api/catalog/{id}/connectors`): flange orientation fields, expression-resolved like position/direction.

### Fixed
- Seeded materials now include the stainless grades the seeded piping specs reference (`A312-TP304/TP316`) — the enforcement turned a latent seed gap into a hard failure, so the gap is fixed at the source.

### Still open
- Resolved-value orientation checks at connect time, `step` enforcement, `from_point`/`to_point` population (CODE_DEVIATIONS §6.4).

## [2026-10-28] — Geometry-path convergence (Wave 3, layered family)

### Added
- **`FeatureType::PathSweep`** feature + `gen_rule::path_sweep` façade over the LayerExtrusion kernel (the class-agnostic constant-section primitive, DATA_MODEL §1 governance 3). Exact-mesh parity tests against the legacy builders (straight, bent, closed).
- **Path-driven templates** (`Wall-Path` / `Slab-Path` / `Floor-Path` / `Roof-Path`): one `layered_path_sweep` step; the picked path and the LayerEditor layer stack arrive via `TemplateContext` (per-instance inputs a static profile template cannot express).
- **`Project::instantiate_domain_object`**: feature-tree instantiation that produces the **domain object type** (`Wall`/`Slab`/`Floor`/`Roof`) with `catalog_ref` + `param_values` — previously only `ObjectType::Component` was reachable from the tree.
- The genrule **layered** family now instantiates through those templates: same kernel, same type, same traceability from every entry point. Path validation errors (zero-length, degenerate area, self-intersection) fail the instantiation with the kernel reason.

### Still transitional (documented)
- GenRule rect quick-forms (`wall`/`slab` variants without a path), roof 2-point profiles, and the catalog's extrude-based pipe/road templates (LinearComponent convergence is a later slice).

## [2026-10-28] — Path contract & genesis-form authorization (Wave 2)

### Added
- **`path { points, closed }` contract** on `/api/genrule` (`layered`, `road`, `line`); legacy `path[]`/`boundary[]`/`alignment[]` aliases normalize with their historical closure; ambiguous double-spelling returns 400.
- **`(objectType, form)` authorization matrix** (`gen_rule::matrix`, DATA_MODEL §1 governance 4): authorized rows wall×panel/region, slab/floor/roof×region, roof×panel (2-point profile), road×linear, line×point; everything else returns 400 with the contract reason. Created objects record `genesis_class`/`genesis_form` properties.
- **Shared pure-geometry layer** (`gen_rule::path_geom`): `iter_segments` / `merge_collinear` / `validate_path` dispatch by open/closed — below classification, no class semantics (§6.4 boundary note is now a module-header contract on both engines).
- **Frontend**: `CreationForm.form` field (wall panel/region dropdown, roof sub-modes feed it), single `form → pickMode` lookup, `withGenesisForm` helper; unified `addPathPreview` (region → outline+fill, panel → layered ghost with miter, linear/point → guide outline).

### Tests
- `genrule_contract.rs` (9 seed cases: contract/alias/region/profile/matrix-400/closed-rejections/ambiguity/bowtie), `path_geom` + `matrix` unit tests, web `genesisForm.test.ts` (10 cases). Full suite: Rust 385, web 69.

## [2026-10-28] — Single write path & persistence (Wave 1)

### Changed
- **Single write path restored** (audit P0-2): every mutating REST handler now builds an `OmniCommand` and runs it through `Validator` + `Executor`, or delegates to `Executor` while holding the lock. Direct `Project` writes went **42 → 0**; new ops cover materials, sketch/component/catalog detail, series, lifecycle, measurements, administrative/breakdown, catalog instantiation and `load_series`.
- **Persistence defaults on** (audit P0-3): mutations save to `$OMNIM_PROJECT` (default `project.omnim`); `OMNIM_EPHEMERAL=1` disables writes. `Project::save` is atomic (`{path}.tmp` → rename, parent dir auto-created). New route `POST /api/project/save` (79 deduplicated routes).
- **Undo/redo coverage is complete**: endpoint-level tests in `crates/server/tests/write_paths.rs` and `crates/server/tests/instantiate_import.rs` cover objects/properties/materials, sketches, components, catalog definitions, series, lifecycle, measurements, administrative/breakdown, instantiation and IFC import. Fixed pre-existing broken undo/redo for connection delete, lifecycle records and record links.
- **IFC import is one transaction**: `Command::ReplaceProject { before, after }` — undo restores the pre-import project, redo re-applies. **Catalog preview is read-only** (built on a throwaway project), and catalog instantiation records the object plus generated sketches as one command.
- **CI guards**: `scripts/check_write_paths.py` (0 direct writes required) and `scripts/check_docs.py` run in CI; `scripts/test-all.sh` now runs both plus `cargo test` and web unit tests.

### Fixed
- Documented exceptions: `section_handler` (cache-only write lock), `import_ifc` (single whole-project command), `POST /api/catalog/import` (session-global `LIBRARY`, not project state). See [WRITE_PATHS](../architecture/WRITE_PATHS.md).

## [2026-10-28] — Git branching & workflow policy

### Added
- Branching policy: `main` (release baseline) + `develop` (staging, pushed to `origin/develop`); short-lived `<type>/<phase>-<slug>` branches; docs-first split (`docs/*` before `feat/*` for new specifications). See [BRANCHING](../guides/BRANCHING.md).
- Commit convention (Conventional Commits, scopes from crate/area names) and merge policy (squash into `develop`, merge-commit `release/*` → `main`, immediate `main` → `develop` back-merge after every release/hotfix).
- Phase-style annotated tags (`phase-7` baseline, `phase-8`, `phase-8.1`, `phase-8-rc.1`); the project still does not use SemVer.
- Tooling: `.github/workflows/ci.yml` (fmt/clippy/test/web build/docs check), PR base/head guard (`scripts/ci/branch_guard.py`), PR template, `.gitattributes`, local hooks (`.githooks/commit-msg`, `.githooks/pre-push`), commit template (`.gitmessage`), one-shot setup (`scripts/setup-git.sh`).

## [2026-10-27] — Documentation reorganization & dead-code cleanup

### Added
- Reorganized `docs/` into `architecture/`, `guides/`, `specification/`, `reference/`, `status/`, `RFC/` (bilingual en/zh per file), with a docs portal (`docs/README.md`).
- New reference: full REST API reference (`reference/API.md`, **78** deduplicated routes audited against `crates/server/src/lib.rs`).
- New specifications: Component Catalog & Series Library (`specification/CATALOG_SERIES.md`), Data Flow, Architecture Decision Records (6 seed ADRs).
- New guides: Getting Started, Building, Architecture Map, Testing.
- RFC-0001: Omcom Text DSL (Draft) — captures the former "text DSL" vision, now correctly framed as unimplemented.
- End-to-end CHANGELOG (this file).
- N-point picking geometry: preserved picked elevation in layered wall/slab generation (`base_z`), roof extrusion-profile builder, road polyline alignment (`Road.alignment`), bend-corner mitering, boundary validation (area/self-intersection/collinearity) with 400 errors, collinear-point merging; +9 kernel tests.
- Web interaction polish: Backspace removes the last picked point during picking, count-aware four-mode picking hints, polygon loop-close highlight segment; road creation submits picked alignment; +6 state-machine tests.
- Picking preview overhaul: whole-path layered wall ghost preview (per-segment boxes + bend miter matching the server kernel, correct mm→m scale — fixes a 20× thickness error), hover endpoint resolved through the same snap pipeline as clicks, lit translucent materials with no depth-write, invalid polygon footprints (self-intersecting/degenerate) preview in red; preview lifecycle split into confirmed markers/chain vs per-frame hover groups; +10 preview-geometry tests.

### Changed
- `PLATFORM_ARCH.md` rewritten from a cloud-first aspirational vision to an honest description of the current implementation (REST + JSON-file persistence, no WebSocket/DB/WASM/mobile).
- `FORMAT_COMPAT.md` corrected: IFC import/export is partial (hand-written parser); DXF/DWG/STEP-CAD/GIS/glTF are not implemented.
- `ROADMAP.md` statuses corrected (Phase 1 text-DSL claim restated as RFC-0001; evidence lines added per phase).
- `DATA_MODEL.md` audited against code: ~25 stale/false claims fixed (e.g. implemented Torus/Dish primitives, real FeatureType enum, prototype-vs-proto divergences marked 🗓 Planned).
- `OMCOM_REFERENCE.md` rewritten: was a reference for a fictional text DSL; now documents the real typed OmniCommand system (proto/omcom.proto + crates/omcom Validator/Executor).

### Removed
- `crates/renderer` — orphan wgpu/winit demo crate (no dependents); removed from the workspace. Rendering is three.js in the browser; a native viewer would be re-proposed via RFC.
- Unused dependencies: `prost-types` (core), `tower` (server), `omnim-omcom` (amir).
- Unimplemented Action enum values (~62/80/81/82) annotated as reserved in `proto/omcom.proto` (values kept, ids not reused).
- Dead frontend components: `CatalogBrowser.tsx`, `SeriesBrowser.tsx`, `OmcomConsole.tsx`, `ViewCube.tsx` (superseded by OmniPanel / ViewCube3D).
- Repo junk: stray web helper scripts (`fix_delim*.sh`, `test.sh`, committed `web/dist/`), stale `scripts/update_roadmap.py`, debug `eprintln!`/`console.log`.
- Repo-root test fixtures relocated to `fixtures/ifc/` (docs updated); `logo.png` moved to `docs/img/` and embedded in both READMEs.

### Fixed
- Compiler warnings reduced to zero across the workspace (unused vars/imports, needless `mut`).
- All intradocumentation links verified (0 broken).
- Audit remediation (docs/status/DOC_AUDIT_2026-10-27): quickstart commands corrected (real console syntax, `/api/undo`, raw-text IFC import) plus an explicit persistence warning; README vision/current-state separation; IFC_EXTENSION rewritten to match the partial-IFC reality; ADR-0006 marked "Accepted (target) — Partially implemented" with a deviation note; new `architecture/WRITE_PATHS.md`; route count corrected to 78; CODE_DEVIATIONS §6 records the audit P0s; Chinese DATA_MODEL aligned (+371 lines: §5.6, §5.7.1, §16.4, §16a, §17, renumbering, fence fixes); DOMAINS/GLOSSARY carry proto-status marks; new `CAPABILITY_MATRIX` and `MODELER_HANDBOOK`; front matter on all 71 docs; `scripts/check_docs.py` (links/fences/numbering/bilingual parity) added. Code-level P0s (single write path, save policy, geometry convergence, series enforcement) are recorded in the ROADMAP technical-debt backlog.

### Not implemented (known gaps)
- Unchanged: REST-only (no WebSocket/real-time collaboration), JSON-file persistence (no DB/version history), no WASM shared core, no desktop/mobile packaging (see `PLATFORM_ARCH` future-directions section).

---

> **About batch labels:** the historical entries below keep the commit labels used at the time. `P8-Sx` is a slice inside batch 8; `P9-Sx` is a slice inside the frontend-productization batch 7b (**not** Phase 9 / AMIR). Calendar targets are no longer maintained; see the [roadmap](ROADMAP.md) for current status, gates and dependencies.

## [Phase 8 — In Progress] (batch label)

### Added
- Production-grade catalog data: steel sections (IPE/HEA/HEB/CHS/SHS per EN 10365, GB/T 706), pipe schedules (CS150, SS300 / ASME B36.10), concrete wall/beam/column/slab templates, connector definitions with flange ratings.
- Material assignments mapped to real standards (EN 10025, GB/T 1591, ASTM A36); BRep correctness validation of component templates.

### Not implemented (known gaps)
- Domain operations (MEP, earthwork/alignment, pipe routing, joints), quantity take-off, domain-specific UI panels.

### Fixed
- See [CODE_DEVIATIONS.md §1/§2](CODE_DEVIATIONS.md): 4-class component taxonomy and mm-vs-metre catalog scaling — **both RESOLVED 2026-08-11**.

---

## [Phase 7 — User Interface] (batch label) — Completed

### Added
- Project Workspace: three.js viewer (orbit/pan/zoom, selection, section cuts, measurement, wireframe/shaded/x-ray/edge view modes), feature tree, Available Components Panel (series-filtered, sliders, drag-to-place), property panel, Omcom Console (syntax highlighting, history, tab completion), AI chat panel.
- Library Manager (`/library-manager`): ComponentDef tree, parameter editor, feature-template assignment, 3D preview, `.omnimlib` import/export.
- SeriesStore Manager (`/series-manager`): decision-tree editor, seed viewer, `.omnimseries` load/save, drag-to-map, constraint editor.
- UI architecture: Zustand, React Query, PanelRegistry, resizable AppLayout, CSS Modules.

### Not implemented (known gaps)
- N-point polygon/polyline in-scene picking (see CODE_DEVIATIONS §3/§5); AI command preview/accept workflow (deferred to Phase 9, partial).

---

## [Phase 6 / 6b — GenRule Refactor & Library Infrastructure] (batch label) — Completed

### Added
- Library ↔ SeriesStore ↔ Project three-way split; Library as session-level global static; project-private SeriesStore + `external_series_refs`.
- Series gate (`check_series_gate`), GenRule → catalog/series instantiation, `CatalogRef` on instances, default-template registry, parameter validation against catalog domains.
- `.omnimlib` / `.omnimseries` external file formats, series resolution priority, session auto-load.

### Changed
- `generate_geometry()` deprecated in favor of the feature engine; `POST /api/genrule` now routes through the catalog/series system.

---

## [Phase 5 — Catalog Component Modeling] (batch label) — Completed

### Added
- 20+ parameterized catalog components across structural (IPE/HEA/HEB/CHS/SHS/Angle), piping (pipe, elbow, tee, reducers, flange, valves), and building (concrete/door/window) families; series definitions CS150, SS300, Concrete-C30, Steel-Q355, Highway-GB.
- Profile section library, ASME B36.10M wall-thickness table, FeatureTemplate + FeatureTreeRegistry, instantiation pipeline, REST `/api/catalog/instantiate` and `/api/catalog/preview`.

---

## [Phase 4 — Component Catalog & Series Library] (batch label) — Completed

### Added
- PARAGON-style component catalog (ComponentDef/ParamDef/ConnectorDef, Category hierarchy) and SPECON-style series library (selector decision trees, SpecComponent constraints, numeric-range matching), selection engine, connector type-code compatibility, external file storage.

---

## [Phase 3 — Feature Engine & BRep Kernel] (batch label) — Completed

### Added
- Feature as first-class entity (cached MeshGeometry, dirty tracking, rebuild pipeline, rollback/suppression); 9 feature types (Extrude, Revolve, Sweep, Loft, Boolean, Chamfer, Fillet, Pattern, Shell).
- truck-BRep integration (solid extrude/revolve, sweep along path, loft, booleans on BRep solids), tessellation to meshes, parameter system with meval expressions.
- Revit-style Component Editor UI (feature panel/ribbon, auto-sketch workflow, drag-reorder, Rebuild All).

---

## [Phase 2 — Constraint Solver & Sketch] (batch label) — Completed

### Added
- Sketch data model (SketchPlane, entities, 11 constraint types, SketchStore); slvs-based constraint solver with DOF analysis and over/under-constraint reporting; sketch/feature/component commands with undo/redo; standalone Sketch Editor web page; `EXTRUDE_SKETCH` / `REVOLVE_SKETCH` to 3D meshes.

---

## [Phase 1 — Core Data Model & Command Layer — Partial] (batch label)

### Added
- Unified data model (OmniObject hierarchy, properties/property sets, materials, ObjectType across 4 domains), project lifecycle & breakdown structures, administrative-division hierarchy, relationship system.
- `OmniCommand` typed schema used purely as serde-JSON types (no protobuf wire runtime) and a complete typed command executor with full undo/redo.

### Not implemented (known gaps)
- **Omcom text DSL / nom parser** — the Web UI console executes JSON commands plus a few ad-hoc shortcuts. Text DSL is a draft RFC: [RFC-0001](../RFC/README.md).

---

## Baseline (current runtime)

- Axum REST server (**78** deduplicated routes) with JSON-file (`.omnim`) persistence; **no WebSocket/real-time collaboration, no database/version history/audit trail**.
- AMIR AI engine (OpenAI/Anthropic/Mock providers): NL→OmniCommand translation, chat, reverse model description.
- Hand-written IFC (2x3/4) import/export with **partial entity coverage**; no STEP/DXF/GIS/glTF support.
- Web UI: three.js-based workspace, sketch editor, component editor, series/library managers, AI chat, Omcom console.
