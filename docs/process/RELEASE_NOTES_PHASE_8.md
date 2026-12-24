---
title: "OmniM phase-8 Release Notes"
status: current
last_updated: 2026-12-24
applies_to: "repo"
evidence: "main b0bfb5f / tag phase-8; G1 25/25, G2 37/37, G3 34/34"
---
# OmniM phase-8 (2026-12-24)

> Written from the [RELEASE_CHECKLIST §2](RELEASE_CHECKLIST.md) template for `main` merge commit `b0bfb5f` and tag `phase-8`.

## Highlights

- **Frontend productisation closed (7b)**: project lifecycle, product shell, themes/i18n, accessibility, error feedback, data integrity and performance budgets all pass their gates; **G1 25/25, G2 37/37, G3 34/34**.
- **Measured, regression-gated performance**: render-on-demand, virtualized 5000-node tree, CI percentile gate with ±10% baseline; 8-hour memory soak at 35.6 MB baseline with 0% growth.
- **Domain baseline (batch 8)**: production catalog/material data, storeys/grids/openings, assemblies and BOM, N-point pipe routing with connectors, domain panel slices.

## Added

- Project home and lifecycle: new/open/recent/sample, save/save-as, three-way unsaved guard, project metadata (UI-DAT-01/02/03/06/07)
- External-change read-only recovery, dependency report at open, named snapshots for destructive operations (UI-DAT-08/09/10)
- Product shell and design system: semantic tokens, dark/light/high-contrast themes, AA contrast, 30 six-state tokens, 27-component eight-state inventory (UI-DS-02/03/04/05/07/10/11)
- Internationalisation: zh-CN/en-US dictionaries and instant switch, pseudo-locale diagnostics, hardcoded-string sweep, key-naming audit, RTL structure readiness (UI-I18N-01..07)
- Accessibility: tree/table/tab/menu/dialog semantics and keyboard, focus management, high contrast, reduced motion, dedicated live regions and manual screen-reader sign-off (UI-A11Y-01..08)
- Feedback and help: coded four-part errors, toast levels, F1 shortcut reference, `?` context help, sanitized diagnostics export (UI-FBK-04/10, UI-TLM-05/06)
- Security and privacy: loopback-only notice, `OMNIM_ROLE=viewer|modeler|admin` role gate, allowed-root/symlink boundaries, CSP/security headers, telemetry consent (UI-SEC-01..05)
- Performance: virtualized 5000-node tree, palette/properties interaction budgets, runtime perf fixtures and CI gate, 8-hour soak (UI-PRF-01..08)
- Compatibility: WebGL2 capability gate, DPI/zoom matrix, 3D mouse policy, offline degradation, Chromium/Firefox/WebKit matrix (UI-CMP-01..06)

## Changed

- The single-user local service defaults to role `admin`; `OMNIM_ROLE` can lower it to `modeler`/`viewer` and hide/reject operations by the capability matrix
- Spacing tokens moved to the 4 px scale (`--space-1..6`); radii and shadows use tokens only
- The object tree mounts only the visible window at 5000 nodes; expansion state lives in the tree
- The properties panel paints its frame and skeleton immediately on selection
- Task branches are deleted after merge; `main` only advances through `release/*` merge commits

## Fixed

- Rust build compatibility: CI installs `protoc`, pins `CFLAGS=-std=gnu11`, patches slvs 0.6.0 bindgen for clang 18
- Stability: BOM integration test no longer depends on unordered catalog first entry; E2E CI allows one retry for known timing flakes
- Memory: removed idle 8-hour heap growth from unconditional `ViewCube3D` 100 ms `setState` and duplicate external-file-check state writes
- `ThreeViewer` resize feedback loop removed; idle CPU busy is 0
- Performance gate: first warm-up sample discarded, CI-envelope baseline calibrated, failure metrics annotated

## Known Issues

- See [Support Runbook §4](SUPPORT_RUNBOOK_PHASE_8.md): `KI-2026-01` external ACR/VPAT sign-off pending; `KI-2026-02` 5000-object static is 22 fps (≥20 contract floor, below the 30 target); remaining stage-8 domain scope is in [ROADMAP §5.2](../status/ROADMAP.md).

## Compatibility

- Project schema version: `1` (unchanged, no breaking schema change)
- Server API: paired with this tag; new read-only/role endpoints are backward compatible
- Browser matrix: Chromium (primary), Firefox and WebKit pass the local matrix ([COMPATIBILITY §2](../specification/ui/COMPATIBILITY.md))
- Accessibility statement: see [ACR/VPAT draft](ACR_VPAT_PHASE_8_DRAFT.md) (external sign-off pending)

## Upgrade Notes

- **No migration required**: the project file schema is unchanged; old projects open directly.
- If using `OMNIM_ROLE`, configure it per the capability matrix; leaving it unset preserves the `admin` behaviour.
- Perf baseline/CI commands are in `web/tests/perf/README.md`; the 8-hour soak is documented in `docs/specification/ui/PERFORMANCE.md` §5.
