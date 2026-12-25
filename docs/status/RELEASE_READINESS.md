---
title: "OmniM Frontend Release Readiness"
status: current
last_updated: 2026-12-25
applies_to: "web/"
evidence: "2026-12-25 re-checked against REQUIREMENTS_REGISTER, release artifacts and tagged phase-9; includes the modeler UI/UX re-audit (G1 experience tier) scope note"
---
# OmniM Frontend Release Readiness

> **Document role.** This is the gate board. It states, per gate, what must be true, what is true today, and what blocks the next gate. It does not define the requirements themselves; those live in `docs/product/`.
>
> **Dual-track maintenance obligation**: `RELEASE_READINESS.zh-CN.md` is a maintained translation. Gate counts and status marks must match.
>
> **Update rule.** A gate item changes status only with a linked evidence artifact. Verbal sign-off is not evidence.

## 1. Purpose

A commercial release is a decision, not a date. This board makes the decision auditable: every gate has exit criteria, evidence, and a named owner.

## 2. Gate Model

| Gate | Name | Purpose | Exit owner |
|---|---|---|---|
| G0 | Contract ready | Design and requirements agreed before code | Product + Design |
| G1 | Alpha | Main workflow usable; no data-loss or white-screen class defects | Frontend lead |
| G2 | Beta | Product-quality UI: themes, i18n, a11y, performance, feedback | Product |
| G3 | GA | Supportable release: compatibility, security, telemetry, help | Product + Support |

Each gate has a hard rule: **a gate cannot be skipped because the previous one is "almost done"**.

## 3. G0 Contract Readiness

| Item | Required | Status | Evidence |
|---|---|---|---|
| Product vision and non-goals | Yes | 🔀 | [VISION_SCOPE](../product/VISION_SCOPE.md) drafted, review pending |
| Personas and journeys | Yes | 🔀 | [PERSONAS_JOURNEYS](../product/PERSONAS_JOURNEYS.md) drafted |
| PRD with 96 requirements | Yes | 🔀 | [PRD_FRONTEND](../product/PRD_FRONTEND.md) drafted |
| Requirement register (RTM) | Yes | 🔀 | [REQUIREMENTS_REGISTER](../product/REQUIREMENTS_REGISTER.md) drafted |
| Shell and IA contract | Yes | 🔀 | [IA_SHELL](../specification/ui/IA_SHELL.md) drafted |
| Design system contract | Yes | 🔀 | [DESIGN_SYSTEM](../specification/ui/DESIGN_SYSTEM.md) drafted |
| Interaction contract | Yes | 🔀 | [INTERACTION](../specification/ui/INTERACTION.md) drafted |
| Feedback/error contract | Yes | 🔀 | [FEEDBACK_ERRORS](../specification/ui/FEEDBACK_ERRORS.md) drafted |
| Data integrity contract | Yes | 🔀 | [DATA_INTEGRITY](../specification/ui/DATA_INTEGRITY.md) drafted |
| Non-functional contracts | Yes | 🔀 | A11Y, I18N, PERFORMANCE, COMPATIBILITY, SECURITY, TELEMETRY drafted |
| Document conventions and checks | Yes | ✅ | `check_ui_contracts.py` (0 failures) and `gen_keymap.py --check` run in the CI docs job |

**G0 verdict:** 🔀 **draft complete, review and sign-off pending.** Contract checks are automated and green; the remaining condition is the O1 decision recorded in the [G0 review](../process/G0_REVIEW_2026-10-29.md).

## 4. G1 Alpha Readiness

Complete list of the 25 G1 requirements (generated from the register, not a hand-picked subset).

| Requirement | Status | Evidence / blocker |
|---|---|---|
| UI-SHL-01 Three application levels | ✅ | `editors.spec.ts` covers the project/workspace/three-editor route matrix |
| UI-SHL-02 Seven fixed regions | ✅ | `web/e2e/shell.spec.ts` asserts left/title/toolbar/viewport/right/bottom/status |
| UI-SHL-03 Properties docked right | ✅ | Docked 260–600 px; `layout.spec.ts` resize + reload persistence |
| UI-SHL-04 Left dock tabs | ✅ | Objects / Grids / Catalog tabs; `layout.spec.ts` asserts 240–400 px |
| UI-SHL-05 Bottom dock collapsed and tabbed | ✅ | Collapsed by default, Console/AI tabs; `bottomDock.spec.ts` asserts ≤40% height |
| UI-SHL-06 Layout persistence and reset | ✅ | `layout.spec.ts`: resize → reload restores → Reset layout back to 340 px |
| UI-SHL-07 Contextual ribbon | ✅ | Four disciplines swap the command row only (`ribbon.spec.ts`) + current-tool indicator + group label |
| UI-SHL-08 Status bar readouts | ✅ | `web/e2e/shell.spec.ts` asserts coordinates/selection/units/save; FPS under developer mode |
| UI-SHL-10 Title and breadcrumb | ✅ | Workspace breadcrumb + editor-layer `PageBreadcrumb`; `editors.spec.ts` covers Series/Library back links |
| UI-DS-02 Dark/light switch | ✅ | `data-theme` + `localStorage` + OS default; `theme.spec.ts` covers reload-free switch, persistence and WCAG AA contrast in both themes |
| UI-INT-01 Five selection gestures | 🔀 | Click / Ctrl-click / box select exist; Esc clears tool first |
| UI-INT-02 Picking state machine | ✅ | `stateMachine.test.ts` |
| UI-INT-04 No shortcuts while typing | ✅ | `web/e2e/shell.spec.ts` presses Delete in the name input and the object survives; registry unification is UI-INT-03 |
| UI-INT-09 Auto-naming | ✅ | `naming.ts` + 4 unit tests; wired to create/quick-create/child/duplicate |
| UI-FBK-01 Panel three states | ✅ | Properties/catalog/domain panels + console empty + AI empty/loading/error (`routeCrash.spec.ts`) |
| UI-FBK-02 Skeleton timing | ✅ | 400 ms threshold unit test; properties/catalog/domain panels wired (console/AI use inline loading) |
| UI-FBK-05 No native dialogs | ✅ | `ConfirmDialog` + `notify`; `check_ui_contracts` dialogs = 0 |
| UI-FBK-06 Error boundaries | ✅ | Panel- and route-level crash tests landed (`feedback.spec.ts`, `routeCrash.spec.ts`) |
| UI-FBK-07 Typed toasts, errors persist | ✅ | Errors persist, success auto-dismisses (4 s); `feedback.spec.ts` asserts persistence and the ≤3 overflow count |
| UI-FBK-08 Dismissible, non-blocking feedback | ✅ | 320–420 px, above the status bar, ≤3 with overflow counter; `feedback.spec.ts` asserts placement and dismissal |
| UI-FBK-09 Empty states with action | ✅ | Object tree / domain / properties / catalog empty states carry guided next actions (`home.spec.ts` + panel checklist) |
| UI-DAT-01 Project home | ✅ | `home.spec.ts` covers sample → workspace → Save → recent list → new project |
| UI-DAT-02 Explicit save | ✅ | `data.spec.ts` covers Save / Save-as / a 500 escalation with retry |
| UI-DAT-03 Dirty state | ✅ | `data.spec.ts` asserts dirty copy and clean after Save |
| UI-DAT-06 Unsaved interception | 🔀 | `data.spec.ts` covers dirty→Stay, dirty→Leave, clean→leave; refresh/new-project and beforeunload branches pending |

**G1 verdict:** ✅ **passed.** All 25 complete: `UI-SHL-01/02/03/04/05/06/07/08/10`, `UI-DS-02`, `UI-INT-01/02/04/09` (seven selection gestures in e2e: tree replace/Ctrl/Shift range/Ctrl+A + viewport click/empty-click/box replace+add), `UI-FBK-01/02/05/06/07/08/09`, `UI-DAT-01/02/03/06` (three-way leave guard: save-and-leave/discard/cancel + project name/last-saved time + Esc/Enter).

> **Acceptance record (2026-10-30, scope note).** The modeler UI/UX re-audit ([MODELER_UIUX_REAUDIT_2026-10-30](MODELER_UIUX_REAUDIT_2026-10-30.zh-CN.md)) formally releases the **G1-tier UI/UX dimension**: both P0-UX findings (false save alarm, unit trap) are closed. This does not change the per-requirement gate status above — the 25 rows still follow `REQUIREMENTS_REGISTER` verification evidence; an experience acceptance does not upgrade a gate.

## 5. G2 Beta Readiness

| Area | Required | Status |
|---|---|---|
| Design system (12) | Tokens, themes, icons, viewport palette; 3 completeness items deferred to G3 | 🔀 5/12 (DS-02/03/04/08/09 done) |
| Accessibility (8) | WCAG 2.2 AA on critical paths; motion and live-region items deferred to G3 | 🔀 6/8 (A11Y-01/02/03/04/06/07 done; screen-reader review follows A11Y-05, live-region results follow A11Y-08) |
| Internationalization (7) | 100% externalized and switchable; pseudo-locale deferred to G3 | 📅 |
| Performance (8) | All budgets enforced in CI | 📅 |
| Feedback (remaining) | Progress, coded errors, toasts | 🔀 |
| Data integrity (remaining) | Autosave, recovery, metadata | 📅 |
| Interaction (remaining) | Command registry (undo history, dialogs and focus management are closed) | 🔀 |

**Deferred to G3 on 2026-10-29** (O1 gate rebalance): `UI-DS-05`, `UI-DS-07`, `UI-DS-10`, `UI-A11Y-06`, `UI-A11Y-08`, `UI-I18N-05`. Rationale: G2 is the external-pilot gate; completeness tiers belong to GA. `UI-DS-08` stays at G2 because the z-index scale is a shell prerequisite and cheap to enforce.

**G2 verdict:** ✅ **passed.** All 37 complete (including `UI-A11Y-05` manual screen-reader review: ronekyng signed off 10/10 on 2026-12-23, build `1d14aa1`); latest `UI-PRF-01/02/03/04` completed (software p95 + Windows Chrome hardware GPU: 500 orbit 60.2 / 2000 orbit 60.1 / 2000 static 60.8 / 5000 static 22.0 fps).

## 6. G3 GA Readiness

| Area | Required | Status |
|---|---|---|
| Completeness tiers | DS-05/07/10, A11Y-06/08, I18N-05 (moved from G2) | ✅ 6/6 (DS-05/07/10, A11Y-06/08, I18N-05) |
| Compatibility (6) | Browser/GPU/DPI matrix | ✅ 6/6 (CMP-01..06) |
| Security (5) | Disclosure, path roots, CSP, consent | ✅ 5/5 (SEC-01/02/03/04/05) |
| Telemetry and support (6) | Event dictionary, diagnostics, help | ✅ 6/6 (TLM-01..06) |
| Data integrity (final) | Conflict handling, dependencies, snapshots | ✅ 3/3 (DAT-08/09/10 ✅) |
| Conformance artifact | ACR/VPAT draft | ✅ [phase-8 ACR/VPAT draft](../process/ACR_VPAT_PHASE_8_DRAFT.md) (reused for phase-9; external review and sign-off pending, KI-2026-01) |
| Release notes and migration | Template and process in [RELEASE_CHECKLIST](../process/RELEASE_CHECKLIST.md) | ✅ [phase-9 release notes](../process/RELEASE_NOTES_PHASE_9.md) (schema unchanged, no migration required; BOM totals semantics in Upgrade Notes) |
| Support runbook | Templates in [RELEASE_CHECKLIST](../process/RELEASE_CHECKLIST.md) §4–§5 | ✅ [phase-9 support runbook](../process/SUPPORT_RUNBOOK_PHASE_9.md) (3 synthetic drills and KI-2026-01..04 register) |

**Release record:** `develop ae0b50c` → `main` / annotated tag `phase-9` (2026-12-25); previous release phase-8 (`main b0bfb5f` / 2026-12-24).

**G3 verdict:** ✅ **34/34 requirements complete** (`UI-A11Y-06/07/08`, `UI-CMP-01..06`, `UI-DS-05/07/10/11`, `UI-FBK-04/10`, `UI-I18N-05/06/07`, `UI-SEC-01/02/03/04/05`, `UI-TLM-01..06`, `UI-DAT-08/09/10`, `UI-PRF-05/07/08`). Release-process artifacts are delivered and linked above; the ACR/VPAT remains a draft with external review and sign-off pending (KI-2026-01), and is not part of the 34 requirement rows.

## 7. Blocking Issues

As of the phase-9 release (2026-12-25, `tag phase-9`), G1–G3 have no open requirement-level blockers; historical blockers are closed:

| # | Issue | Gate | Owner | Requirement | Status / evidence |
|---|---|---|---|---|---|
| B7 | No i18n layer | G2 | Frontend | UI-I18N-01 | ✅ Closed (all i18n requirements pass; see REQUIREMENTS_REGISTER) |
| B8 | No accessibility semantics | G2 | Frontend | UI-A11Y-04 | ✅ Closed (all A11Y requirements pass, including manual screen-reader 10/10 sign-off) |
| B9 | Continuous render loop; no instancing | G2 | Frontend | UI-PRF-03/04 | ✅ Closed (render-on-demand and budgets pass; the 5000-object static 22 fps gap to target is tracked as KI-2026-02) |
| B10 | No compatibility or security disclosure policy | G3 | Product | UI-CMP-01, UI-SEC-01 | ✅ Closed (compatibility and security requirements all pass) |

## 8. Evidence Log

| Date | Gate | Event | Evidence |
|---|---|---|---|
| 2026-10-29 | G0 | Contracts drafted (product + ui) | This document set |
| 2026-10-29 | — | Baseline measured | [FRONTEND_BASELINE](FRONTEND_BASELINE.md) |
| 2026-10-29 | G1 (partial) | Shell/reliability slice: docked properties, layout persistence, title/status bars, error boundaries, shared dialogs, explicit save/save-as, auto-naming | `web/src/__tests__/{layout,saveState,naming}.test.ts`; Rust `persistence::save_as_retargets_the_session_and_rejects_bad_paths` |
| 2026-10-29 | G1 (partial) | Project home: session gating, new/open/recent/sample, allowed-root enforcement | `crates/server/tests/projects.rs`; `web/src/__tests__/recentProjects.test.ts` |
| 2026-11-02 | G2 (partial) | Semantic token migration (UI-DS-04): single token source in `globals.css`, zero literal colours in components; unit tests for references and light overrides | `scripts/check_ui_contracts.py --only tokens`; `web/src/__tests__/designTokens.test.ts` |
| 2026-11-02 | G1/G2 (DS-02/03) | Dual-theme switch: reload-free, persisted, OS default, AA contrast in both themes | `web/e2e/theme.spec.ts` |
| 2026-11-02 | G2 (INT-06/07) | Dialog focus contract, inert background, focus restore; delete impact counted by child type | `web/e2e/dialogs.spec.ts`; `web/src/__tests__/deleteImpact.test.ts` |
| 2026-11-02 | G2 (DS-08) | Z-index collapsed onto the §7 scale tokens; component styles contain no magic numbers | `check_ui_contracts.py --only zindex`; `web/src/__tests__/designTokens.test.ts` |
| 2026-11-02 | G2 (DS-09) | Emoji/pictographic icons removed; single monochrome 16×16 SVG set (currentColor, 1.5 stroke) | `check_ui_contracts.py --only emoji` (0); `web/src/app/components/Icons.tsx` |
| 2026-11-02 | G2 (A11Y-04) | Object tree/dock tabs/bottom tabs/toolbar/menu/property table/toast/viewport semantics and keyboard behaviour | `web/e2e/a11y.spec.ts` |
| 2026-11-02 | G2 (A11Y-03) | `:focus-visible` 2 px ring, F6 region cycling, focus restore after deletion, route h1 and error fallback focus | `web/e2e/focus.spec.ts` |
| 2026-11-02 | G2 (A11Y-01) | axe audit of critical paths: launch, open, create, select, failed save, error fallback — 0 violations | `web/e2e/axe.spec.ts`; `npm run test:a11y` |
| 2026-11-02 | G2 (INT-08) | Undo/redo depth 60, cap 200, redo replay and grid update endpoint | `crates/server/tests/write_paths.rs`; `crates/server/tests/datum.rs` |
| 2026-11-02 | G2 (SHL-12/A11Y-02 partial) | Command palette, F1 shortcut help, keyboard-only J1 (create storey + save) | `web/e2e/commands.spec.ts` |
| 2026-11-03 | G2 (A11Y-02 close) | F2 inline rename, property-row arrows and Esc; tree double-click now renames | `web/e2e/a11y.spec.ts` |
| 2026-12-24 | G1–G3 | Phase-8 release close-out: G1 25/25, G2 37/37, G3 34/34; release notes, support runbook (3 drills) and ACR/VPAT draft delivered | `main b0bfb5f` / `tag phase-8`; [release notes](../process/RELEASE_NOTES_PHASE_8.md), [runbook](../process/SUPPORT_RUNBOOK_PHASE_8.md), [ACR/VPAT draft](../process/ACR_VPAT_PHASE_8_DRAFT.md) |
| 2026-12-25 | G1–G3 | Phase-9 release close-out: G1 25/25, G2 37/37, G3 34/34; batch-9 AI baseline plus 8-5/8-4/8-2-S1; release notes and support runbook (3 drills) delivered; ACR/VPAT phase-8 draft reused | `develop ae0b50c` → `main` / `tag phase-9`; [release notes](../process/RELEASE_NOTES_PHASE_9.md), [runbook](../process/SUPPORT_RUNBOOK_PHASE_9.md) |

## 9. Non-Goals

1. A public release calendar.
2. Marketing readiness.
3. Backend or IFC release gates (separate boards).

## 10. Open Questions

| # | Question | Owner | Needed by |
|---|---|---|---|
| Q1 | Is G1 a customer-visible milestone or internal only? | Product | G1 |
| Q2 | Does G3 require an external security review? | Product / Legal | G3 |
| Q3 | Which person signs G2 when design and engineering disagree? | Product | G2 |
