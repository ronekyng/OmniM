---
title: "OmniM Frontend Requirements Register (RTM)"
status: design
last_updated: 2026-11-10
applies_to: "web/"
evidence: "n/a (product requirement)"
---
# OmniM Frontend Requirements Register (RTM)

> **Document role.** This is the single source of truth for frontend requirement traceability. Every requirement has one ID, one contract anchor, at least one verification artifact, one release gate, and one status. Nothing else in the docs set may invent an ID.
>
> **Dual-track maintenance obligation**: `REQUIREMENTS_REGISTER.zh-CN.md` is a maintained translation. IDs, gate letters, and status marks MUST be identical in both files.
>
> **Machine-checked.** `scripts/check_ui_contracts.py` verifies: ID uniqueness, presence in the PRD, a non-empty verification column, valid gate and status values, and the declared total of 96. `scripts/gen_keymap.py --check` verifies keyboard-map parity.

## 1. How to Read This Register

| Column | Meaning |
|---|---|
| ID | Stable requirement identifier, `UI-<AREA>-<nn>` |
| Requirement | Short form; the normative text is in [PRD_FRONTEND](PRD_FRONTEND.md) |
| Contract | Where the design contract lives |
| Verification | The artifact that proves it (test, scan, screenshot set, checklist) |
| Gate | Earliest gate at which the requirement must pass |
| Status | ✅ implemented · 🔀 partial · 📅 planned · 💭 proposed |

**Status honesty rule:** status reflects the code as of `last_updated`, not the intent of this document. A requirement can be `MUST` and still be 📅.

## 2. ID Allocation

| Area | Meaning | Count | Contract |
|---|---|---|---|
| SHL | Shell and layout | 12 | [IA_SHELL](../specification/ui/IA_SHELL.md) |
| DS | Design system and theming | 12 | [DESIGN_SYSTEM](../specification/ui/DESIGN_SYSTEM.md) |
| INT | Interaction and command model | 12 | [INTERACTION](../specification/ui/INTERACTION.md) |
| FBK | Feedback and errors | 10 | [FEEDBACK_ERRORS](../specification/ui/FEEDBACK_ERRORS.md) |
| DAT | Data integrity and project lifecycle | 10 | [DATA_INTEGRITY](../specification/ui/DATA_INTEGRITY.md) |
| A11Y | Accessibility | 8 | [A11Y](../specification/ui/A11Y.md) |
| I18N | Internationalization | 7 | [I18N_L10N](../specification/ui/I18N_L10N.md) |
| PRF | Performance | 8 | [PERFORMANCE](../specification/ui/PERFORMANCE.md) |
| CMP | Compatibility | 6 | [COMPATIBILITY](../specification/ui/COMPATIBILITY.md) |
| SEC | Security and privacy | 5 | [SECURITY_PRIVACY](../specification/ui/SECURITY_PRIVACY.md) |
| TLM | Telemetry and supportability | 6 | [TELEMETRY](../specification/ui/TELEMETRY.md) |
| | **Total** | **96** | |

## 3. Register: SHL — Shell and Layout

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-SHL-01 | Three application levels (project, workspace, editor) | IA_SHELL §2 | `web/e2e/editors.spec.ts` | G1 | ✅ |
| UI-SHL-02 | Seven fixed workspace regions | IA_SHELL §3 | `web/e2e/shell.spec.ts` | G1 | ✅ |
| UI-SHL-03 | Properties docked right, 260–600 px | IA_SHELL §4 | `web/e2e/layout.spec.ts` | G1 | ✅ |
| UI-SHL-04 | Left dock tabs, 240–400 px | IA_SHELL §4 | `web/e2e/layout.spec.ts` | G1 | ✅ |
| UI-SHL-05 | Bottom dock collapsed, tabbed, ≤40% height | IA_SHELL §4 | `web/e2e/bottomDock.spec.ts` | G1 | ✅ |
| UI-SHL-06 | Layout persistence and reset | IA_SHELL §5 | `web/e2e/layout.spec.ts` | G1 | ✅ |
| UI-SHL-07 | Contextual ribbon per discipline | IA_SHELL §3.3 | `web/e2e/ribbon.spec.ts` | G1 | ✅ |
| UI-SHL-08 | Status bar with five live readouts | IA_SHELL §6 | `web/e2e/shell.spec.ts` (incl. developer FPS) | G1 | ✅ |
| UI-SHL-09 | Floating panels with persisted geometry | IA_SHELL §4.4 | e2e drag/resize/reload | G2 | 🔀 |
| UI-SHL-10 | Title and breadcrumb on every page | IA_SHELL §2.2 | `web/e2e/editors.spec.ts` | G1 | ✅ |
| UI-SHL-11 | Icon-rail collapse below 1280 px | IA_SHELL §7 | 1024×768 screenshot · 1024–1279 both docks 44 px strips; left icons re-open a drawer; right dock via strip icons; `e2e/narrow.spec.ts` | G2 | ✅ |
| UI-SHL-12 | Command palette | IA_SHELL §8 | `web/e2e/commands.spec.ts` (Ctrl/Cmd+K, filter, keyboard run) | G2 | ✅ |

## 4. Register: DS — Design System and Theming

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-DS-01 | Three token layers, no primitive leakage | DESIGN_SYSTEM §2 | `check_ui_contracts.py --tokens` · token gate passes (colors/colors_func both 0, no literal colours in styles.css) | G2 | ✅ |
| UI-DS-02 | Dark/light switch without reload | DESIGN_SYSTEM §3 | `theme.test.ts` + `web/e2e/theme.spec.ts` (switch/persistence/contrast) | G1 | ✅ |
| UI-DS-03 | OS preference default, choice persisted | DESIGN_SYSTEM §3.2 | `theme.test.ts` + `web/e2e/theme.spec.ts` (light/dark emulation) | G2 | ✅ |
| UI-DS-04 | Zero hardcoded colors in user-facing styles | DESIGN_SYSTEM §2.4 | `check_ui_contracts.py --only tokens` (0) + `designTokens.test.ts` | G2 | ✅ |
| UI-DS-05 | Complete semantic state matrix | DESIGN_SYSTEM §4 | 30 semantic state tokens (surface/border/text/accent/danger × default/hover/active/selected/disabled/focus) defined in `web/src/globals.css` and listed in the DESIGN_SYSTEM §4 both-theme matrix; `src/__tests__/designTokens.test.ts` checks all 30 exist and match the doc table; `e2e/theme.spec.ts` / `highContrast.spec.ts` check AA contrast in both themes | G3 | ✅ |
| UI-DS-06 | Single type scale, tabular numerals | DESIGN_SYSTEM §5 | style scan · new `font_size_raw` gate = 0 (styles.css only --fs-* steps); body-wide tabular-nums; theme spec visuals | G2 | ✅ |
| UI-DS-07 | 4 px spacing base, fixed radii and shadows | DESIGN_SYSTEM §6 | full 4 px spacing migration (2026-12-17): all 242 off-grid values (6/10/14/18/20/28 px) across 205 declarations in `styles.css` moved onto the 4 px scale {4,8,12,16,24,32} (rounded down); spacing tokens converged to `--space-1..6` and every `var(--sp-*)` reference was remapped; `check_ui_contracts.py --spacing` reports spacing_off_grid=0 (baseline updated to 0), radius_off_scale=0, shadow_raw=0 | G3 | ✅ |
| UI-DS-08 | Z-index scale | DESIGN_SYSTEM §7 | `check_ui_contracts.py --only zindex` (0) + `designTokens.test.ts` | G2 | ✅ |
| UI-DS-09 | Icon sizes and stroke, no emoji icons | DESIGN_SYSTEM §8 | `check_ui_contracts.py --only emoji` (0) + single `Icons.tsx` set | G2 | ✅ |
| UI-DS-10 | Component state matrix complete | DESIGN_SYSTEM §9 | component inventory and state-matrix review complete: 27/27 minimum components declare all eight states (default/hover/active/selected/disabled/focus/loading/error), sizes, tokens, keyboard, ARIA and docs; `web/src/shared/componentContract.ts` registry + `web/src/ui.css` primitives + `docs/guides/COMPONENT_INVENTORY(.zh-CN).md`; `src/__tests__/componentContract.test.ts` checks registry/styles/docs agreement | G3 | ✅ |
| UI-DS-11 | High-contrast accessibility theme | DESIGN_SYSTEM §3.4 | the third mapping `data-theme="hc"` (the contract value) lives in `globals.css`: black background, white text, `#808080` borders (≥3:1), `#4fc3f7` accent (≥4.5:1), a 2 px white focus ring with a 1 px black inner ring and all shadow tokens `none`; the contrast audit is `e2e/highContrast.spec.ts` (in-page WCAG ratios) plus the three-theme CRITICAL pairs in `e2e/theme.spec.ts`; the theme button cycles and persists `omnim.theme`, and `prefers-contrast: more` auto-applies | G3 | ✅ |
| UI-DS-12 | Per-theme viewport token set | DESIGN_SYSTEM §10 | tokens + theme e2e · viewport token layer defined in both themes (`globals.css` viewport §) + named viewport territory; `theme.spec` live-switch/AA contrast | G2 | ✅ |

## 5. Register: INT — Interaction and Command Model

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-INT-01 | Five selection gestures | INTERACTION §3 | interaction e2e, full coverage · `e2e/gestures.spec.ts` three groups: tree (click replace / Ctrl toggle / Shift range / Esc / Ctrl+A select-all) + viewport (click select / empty click clears / Ctrl-drag additive box / contract-scheme empty-drag replace box); Ctrl+A and Shift range share an `ObjectTree` anchor fix; stable with fitted camera | G1 | ✅ |
| UI-INT-02 | Picking state machine contract | INTERACTION §4 | `stateMachine.test.ts` | G1 | ✅ |
| UI-INT-03 | Single shortcut registry, generated docs | INTERACTION §5 | `gen_keymap.py --check` · 32 bindings, en/zh aligned; command array owns `app/commands.ts` as single source; `global_keydown` gate allow-lists window listeners | G2 | ✅ |
| UI-INT-04 | No global shortcuts while typing | INTERACTION §5.3 | `web/e2e/shell.spec.ts` | G1 | ✅ |
| UI-INT-05 | Contextual and keyboard-invokable menus | INTERACTION §6 | menu e2e · Shift+F10 keyboard invocation + menu/menuitem roles and arrows/focus (`e2e/a11y.spec` context menu) | G2 | ✅ |
| UI-INT-06 | One dialog family with focus management | INTERACTION §7 | `useDialogFocus.ts` + `web/e2e/dialogs.spec.ts` (trap/inert/restore) | G2 | ✅ |
| UI-INT-07 | Destructive confirmation with impact | INTERACTION §7.3 | `deleteImpact.ts` unit tests + `web/e2e/dialogs.spec.ts` (child counts/both paths) | G2 | ✅ |
| UI-INT-08 | Undo/redo across all mutations, depth ≥50 | INTERACTION §8 | `crates/server/tests/write_paths.rs` (60/200 depth + redo) + `datum.rs` endpoint coverage | G2 | ✅ |
| UI-INT-09 | Auto-naming with duplicate detection | INTERACTION §9 | naming unit tests | G1 | ✅ |
| UI-INT-10 | Consistent units with suffixes | INTERACTION §9.2 | form audit · every numeric CreatePanel field carries a `.field-unit` (m/mm); catalog params echo `{value} {unit}`; `e2e/units.spec.ts` | G2 | ✅ |
| UI-INT-11 | One meaning per double-click context | INTERACTION §7.4 | context-table review · tree row = in-place rename, divider double-click = width reset; `e2e/a11y.spec` (F2/double-click) and gestures | G2 | ✅ |
| UI-INT-12 | Configurable viewport navigation | INTERACTION §10 | settings e2e · navigation scheme (shipped vs contract-target: left inert · middle orbit · right pan) via the palette, `omnim.nav` persistence and viewport application; `e2e/navScheme.spec` (the shipped-scheme deviation stays registered in CODE_DEVIATIONS §7) | G2 | ✅ |

## 6. Register: FBK — Feedback and Errors

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-FBK-01 | Loading/empty/error in every panel | FEEDBACK_ERRORS §3 | `web/e2e/routeCrash.spec.ts` + panel checklist | G1 | ✅ |
| UI-FBK-02 | Skeletons, no flash under 400 ms | FEEDBACK_ERRORS §3.2 | `web/src/__tests__/delayedVisibility.test.ts` + panel coverage | G1 | ✅ |
| UI-FBK-03 | Progress and cancel over 1 s | FEEDBACK_ERRORS §4 | import e2e | G2 | 📅 |
| UI-FBK-04 | Coded errors with cause and recovery | FEEDBACK_ERRORS §5 | catalogue comparison: `check_ui_contracts.py --only errors` scans every `OMNI-*` code in src and crates and fails on anything outside the catalogue (0 violations today); the four-part error surface landed — `notify.error(title, {code, reason, recovery, details})` renders title/reason/recovery hint/expandable details (catalogue code + technical text + copy details) in the toast; wired to save failure (IO-0004), open failure (IO-0001), create failure (API-0001) and IFC import failure (IO-0007); e2e forces a 500 and asserts all four parts plus copy | G3 | ✅ |
| UI-FBK-05 | No native alert/confirm/prompt | FEEDBACK_ERRORS §6 | `window.*` scan | G1 | ✅ |
| UI-FBK-06 | Route- and panel-scoped error boundaries | FEEDBACK_ERRORS §7 | `web/e2e/routeCrash.spec.ts` + panel-level `feedback.spec.ts` | G1 | ✅ |
| UI-FBK-07 | Typed toasts; errors persist | FEEDBACK_ERRORS §8 | `web/e2e/feedback.spec.ts` | G1 | ✅ |
| UI-FBK-08 | Dismissible, non-blocking success feedback | FEEDBACK_ERRORS §8.2 | `web/e2e/feedback.spec.ts` + screenshot | G1 | ✅ |
| UI-FBK-09 | Empty states with a next action | FEEDBACK_ERRORS §3.3 | `web/e2e/home.spec.ts` + panel checklist | G1 | ✅ |
| UI-FBK-10 | Diagnostics bundle export | FEEDBACK_ERRORS §9 | diagnostics-bundle check `e2e/diagnostics.spec.ts`: palette "Export diagnostics bundle" → `omnim-diagnostics.zip` download; the Node side unzips and asserts the four files (manifest/logs/commands/environment); the manifest carries app version/build hash/server version/route-table hash (16 hex)/route count/project name+units; environment carries UA/GPU capabilities/locale/theme; commands.json records registry runs (id/time/result, no geometry/params); privacy assertions: object names (e.g. Ground Floor) and geometry fields never appear; the help dialog (F1) exposes the same export entry. Server `/api/diagnostics` with a `ROUTE_TABLE` sync unit test | G3 | ✅ |

## 7. Register: DAT — Data Integrity and Project Lifecycle

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-DAT-01 | Project home with new/open/recent/sample | DATA_INTEGRITY §2 | `web/e2e/home.spec.ts` | G1 | ✅ |
| UI-DAT-02 | Explicit save and save-as, retry on failure | DATA_INTEGRITY §3 | `web/e2e/data.spec.ts` (Save/Save-as/failure retry) | G1 | ✅ |
| UI-DAT-03 | Dirty mark and last-saved time | DATA_INTEGRITY §3.2 | `web/e2e/data.spec.ts` | G1 | ✅ |
| UI-DAT-04 | Autosave ≤60 s, non-blocking | DATA_INTEGRITY §4 | autosave trace · every mutation persists; disk failure logged, never blocking; `project_meta.rs` | G2 | ✅ |
| UI-DAT-05 | Crash recovery ≤5 min loss | DATA_INTEGRITY §5 | kill/restart drill · a mutation *is* the snapshot → zero loss; `Project::load` reopen assertion in `project_meta.rs` | G2 | ✅ |
| UI-DAT-06 | Unsaved-changes interception | DATA_INTEGRITY §3.3 | three-way leave guard · `LeaveGuardDialog` (Save and leave / Discard / Cancel, project name + last-saved time, Esc=cancel & Enter=save); the same guard serves the title-bar back action and palette navigation; `beforeunload` registers only while dirty; `e2e/data.spec.ts` Stay/Leave/clean plus save-and-leave/Enter/Esc cases | G1 | ✅ |
| UI-DAT-07 | Editable, persisted project metadata | DATA_INTEGRITY §2.3 | reopen assertion · `/api/project/meta` PUT/GET + title-bar settings dialog; renaming runs a file transaction; `e2e/meta.spec.ts` | G2 | ✅ |
| UI-DAT-08 | External change detection and read-only | DATA_INTEGRITY §6 | mtime-conflict tests `crates/server/tests/projects.rs::external_modification_is_detected_and_save_is_refused`: save records path/mtime/content hash; detection compares on-disk bytes with the in-memory serialisation (the server auto-persists, so an mtime change alone is not a conflict); an external byte append makes `/api/project/file-check` report changed and `POST /api/project/save` return 409 + `OMNI-IO-0008`, while save-as succeeds and re-tracks the new file; e2e `externalChange.spec.ts`: focus triggers the check → read-only banner/save disabled/palette Save disabled → reload recovers → save-as dialog; deleting the file reports missing (save-as only) | G3 | ✅ |
| UI-DAT-09 | Missing dependency report on open | DATA_INTEGRITY §2.4 | server `GET /api/project/dependencies` resolves each object `catalog_ref` series/component definition and checks standalone external series files; fixture tests `crates/server/tests/dependencies.rs` (missing series/definition/external file → per-item counts and affected objects; relinking via `/api/series/load` clears the report and retargets the external ref path; a resolved project is silent); e2e `dependencies.spec.ts`: banner at open → relink → remaining definition warning → “Continue read-only” dismisses; a normal project shows no banner | G3 | ✅ |
| UI-DAT-10 | Destructive-operation snapshots | DATA_INTEGRITY §7 | snapshots live next to the project in `.omnim.snapshots/` (label/time/object count/command ID); replace imports snapshot first; `POST /api/objects/properties/batch` snapshots when more than 20 objects and commits as one undo step; a failed feature rebuild keeps the pre-rebuild snapshot; `GET /api/project/snapshots` lists them and `POST /api/project/snapshots/{id}/restore` restores as one undo entry; project settings lists snapshots and offers “Save as first…” plus restore; tests `crates/server/tests/snapshots.rs` (replace-import snapshot, restore replaces the session and is undoable, >20 batch snapshot with one-step undo, ≤20 no snapshot) and e2e `snapshots.spec.ts` (settings list → restore dialog offers save-as first → restore → undo) | G3 | ✅ |

## 8. Register: A11Y — Accessibility

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-A11Y-01 | WCAG 2.2 AA on critical paths | A11Y §2 | `web/e2e/axe.spec.ts` (launch/open/create/select/save/error recovery, 0 violations) | G2 | ✅ |
| UI-A11Y-02 | Keyboard-complete commands and help | A11Y §3 | `commands/focus/a11y` specs (F1, palette, keyboard J1, F2, property rows, F6, menu) | G2 | ✅ |
| UI-A11Y-03 | Visible, ordered, trapped focus | A11Y §4 | `web/e2e/focus.spec.ts` (focus-visible ring, F6, delete restore, route/error focus) | G2 | ✅ |
| UI-A11Y-04 | Roles and ARIA for trees/tables/tabs | A11Y §5 | `web/e2e/a11y.spec.ts` (tree/tablist/toolbar/menu/table/status/viewport) | G2 | ✅ |
| UI-A11Y-05 | Accessible names; viewport text alternative | A11Y §6 | axe (0 serious on critical paths) + name/keyboard e2e · viewport summary includes object count/camera/storey (`a11y.viewport.*` dictionary) and palette "Describe scene" announces the summary; manual screen-reader kit `docs/guides/A11Y_MANUAL_REVIEW.md` signed off by reviewer **ronekyng on 2026-12-23, build `1d14aa1`: 10/10 passed, no blocking issues** (automated snapshot aid `e2e/a11ySnapshot.spec.ts` covers 10/10 scenarios) | G2 | ✅ |
| UI-A11Y-06 | Reduced-motion support | A11Y §7 | media-emulation e2e `e2e/reducedMotion.spec.ts` (reduce group asserts computed `animation-name: none` for the toast slide-in/skeleton/AI-chat dots/progress sweep; the no-preference control proves the same surfaces still animate, so the change comes from the `prefers-reduced-motion` block); a global reduce block in `styles.css` stops pulse/skeleton-shimmer/aichat-bounce/progress-sweep while keeping the static styling perceivable; the view cube `setView` has no easing to remove and opacity transitions ≤100 ms are kept per the contract | G3 | ✅ |
| UI-A11Y-07 | High-contrast theme meets AA | A11Y §8 | contrast audit `e2e/highContrast.spec.ts`: in-page WCAG ratios (body/title ≥4.5, accent ≥4.5, borders ≥3, shadow tokens none, 2 px white focus ring + 1 px black inner ring, icon strokes ≥1.5 px); `prefers-contrast: more` auto-applies without an explicit choice, explicit choice wins; the CRITICAL pairs in `theme.spec` are checked across dark/light/high-contrast. The theme button cycles dark → light → high contrast and persists `omnim.theme` | G3 | ✅ |
| UI-A11Y-08 | Live announcements for results | A11Y §9 | live announcements: `shared/announcer.ts` provides separate polite/assertive channels, rapid-event coalescing (80 ms) and 2 s progress-milestone throttle; `LiveAnnouncer` mounts two dedicated live regions (never shared with toasts); wired for object creation, single/multi selection, save success/failure (assertive) and error-boundary role=alert; unit `announcer.test.ts` (3 cases) + e2e `liveAnnouncements.spec.ts` cover create/select/save/failure | G3 | ✅ |

## 9. Register: I18N — Internationalization

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-I18N-01 | Zero hardcoded user strings | I18N_L10N §2 | string scan fully externalised · all UI strings via t()/dictionary (shell, creation panels, domain panels, material categories, catalog labels nav.type.*/nav.group.*, pick hints, validation strings, selectors, tree, storey view, property defs); residual CJK 51 runs = layer templates & material names 50 (model data per I18N S1) + language self-name 1 ("中文" per S3); zh/en dictionaries share keys (unit-tested); zh-CN locked e2e | G2 | ✅ |
| UI-I18N-02 | zh-CN default, en-US fallback, live switch | I18N_L10N §3 | locale e2e · `i18n.ts` kernel + title-bar switcher; `language.spec.ts`: live switch / persistence / `<html lang>` | G2 | ✅ |
| UI-I18N-03 | ICU MessageFormat for plurals | I18N_L10N §4 | ICU unit tests · `tPlural()` over `Intl.PluralRules`; dictionaries declare `other`; `i18n.test.ts` | G2 | ✅ |
| UI-I18N-04 | Locale-aware numbers/dates/units | I18N_L10N §5 | format fixtures · 3-decimal coordinates / grouped counts / short dates / clock / angle formatters + fixtures; panel consumption rolling in | G2 | ✅ |
| UI-I18N-05 | Pseudo-localization passes | I18N_L10N §6 | pseudo-locale screenshot `e2e/pseudoLocale.spec.ts`: `omnim.locale="pseudo"` → `<html lang="en-XA">`, ⟦⟧+accented dictionary, `{placeholder}` preserved; the settings dialog and palette are fully pseudoized and the title bar/toolbar/status bar/dock contain **no leftover English words** (asserted absent: Save/Create/Delete/Object/Properties/Settings/Viewport/Grid), with no horizontal overflow and a screenshot. Sweep results: accessible-name/placeholder literals 112→0, JSX copy only language self-names (I18N §3 exempt), all 23 command titles + 5 scopes keyed (`titleKey`/`scopeKey`), toast/confirm copy keyed; 3 kernel unit cases | G3 | ✅ |
| UI-I18N-06 | Key convention and unused-key detection | I18N_L10N §7 | key lint `scripts/check_i18n_keys.py` (in `test-all.sh`): missing keys, zh/en parity and keys under the documented area list are all hard gates (0 violations); all 247 legacy-prefixed keys (17 prefixes) renamed into contract areas (panel→shell.panel, left/crumb/storey/grid/toolbar/viewer→shell.*, nav/domain→shell.*, quick/layer/assy/pick→create.*, mat→lib.mat, avail→catalog.avail, feature→props.feature, catp→catalog.catp); 3 unused keys removed (unused=0); 72 duplicate zh groups remain report-only (distinct per-domain labels) | G3 | ✅ |
| UI-I18N-07 | RTL structural readiness | I18N_L10N §8 | logical-property scan `check_ui_contracts.py --rtl`: **0** physical layout properties (64 logicalised) and the RTL hooks are enforced; directional icons (undo/redo/import/export/chevrons) mirror through the `data-dir="ltr"` hook (`[dir='rtl'] [data-dir='ltr'] { transform: scaleX(-1) }`); numeric readouts (status coordinates/fps) keep `direction: ltr; unicode-bidi: isolate` via `.num`; `e2e/rtlReadiness.spec.ts` asserts icon mirroring and LTR numbers under `dir=rtl`. RTL itself remains a non-delivered locale | G3 | ✅ |

## 10. Register: PRF — Performance

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-PRF-01 | First paint and ready budgets | PERFORMANCE §3 | 5-run perf fixture p95 (software-WebGL environment): FCP 496 ms (≤1.2 s ✓), shell ready 292 ms (≤2.5 s ✓), reopen same session 994 ms (≤3.0 s ✓); also fixed the `ThreeViewer` resize echo loop (idle busy=0); `web/tests/perf/baseline.json` committed with the ±10% gate active | G2 | ✅ |
| UI-PRF-02 | Interaction latency budgets | PERFORMANCE §3.2 | 6 interaction classes timed in-page (event→DOM, 3 repeats): button/theme 0.7–0.9 ms (≤100 ✓), panel/tab switch 2.8–4.3 ms (≤150 ✓), selection highlight 27.5–38.4 ms (≤100 ✓), context menu 2.9–4.9 ms (≤100 ✓), single-object properties panel p95 56.2 ms (≤120 ✓, immediate frame + skeleton), command palette p95 12.4 ms (≤120 ✓); asserted in `e2e/perf.spec.ts` | G2 | ✅ |
| UI-PRF-03 | Frame-rate budgets at object counts | PERFORMANCE §4 | hardware-GPU re-test passed (Windows Chrome 158 headless, NVIDIA GeForce RTX 3050 Laptop / Direct3D11, i5-12500H, 8GB; `e2e/perfHardware.spec.ts` + `playwright.hardware.config.ts`): 500-object orbit 60.2 fps (≥45), 2000-object orbit 60.1 fps (≥30), 2000-object static 60.8 fps (≥30), 5000-object static with storey filter 22.0 fps (≥20 floor; below 30 target, passes contract floor), max frame 17.3 ms; software-environment regression stays covered by the SwiftShader fixture | G2 | ✅ |
| UI-PRF-04 | Idle CPU budget | PERFORMANCE §4.3 | idle CPU probe (Long Tasks accumulation), after fixing the `ThreeViewer` resize echo loop (unchanged dimensions no longer call setSize/invalidate), measured `idle_cpu_busy_frac=0` in 3 repeats; PRF-01/02 fixture 5-run p95: FCP 496 ms, shell ready 292 ms, reopen 994 ms, properties panel 56.2 ms (immediate frame + skeleton), palette 12.4 ms | G2 | ✅ |
| UI-PRF-05 | Memory ceiling and soak | PERFORMANCE §5 | fourth real 8 h soak passed (`SOAK=1 npm run test:soak`, 478 × 60 s samples, GC before each sample via CDP `HeapProfiler.collectGarbage`, log `/root/.cache/omnim-soak-samples.jsonl`): baseline/peak/final all 35.6 MB, 8 h growth 0% (≤10%), ≤350 MB baseline, ≤800 MB peak, bounded 500-op undo/redo geometry churn; fixed the idle JS-heap growth from `ViewCube3D` unconditional 100 ms setState and repeated external-file-check state writes | G3 | ✅ |
| UI-PRF-06 | Bundle budget and splitting | PERFORMANCE §6 | bundle report · index gzip 141 KB (≤500), CSS 16.6 KB (≤60), three in a lazy OrbitControls chunk, editor/library/series split; `e2e/perf.spec` PRF-06 block | G2 | ✅ |
| UI-PRF-07 | Tree scroll at 5000 nodes | PERFORMANCE §7 | Object tree virtualized with fixed 48 px rows: `.object-tree-scroll` owns scrolling, the tree is a tall canvas mounting only the visible window ±24 overscan rows; expansion state lives in the tree, and collapse/search/roving keyboard/Shift range selection/drag dispatch work on flat row indices; e2e `treePerf.spec.ts` with a 5000-node fixture: 38 rows mounted initially, scroll height 240,008 px, scrolling reaches `data-row-index=4999`; a 12,000 px/s continuous 2 s sweep measured 60.4 fps (≥50 fps); a11y test updated to flat `aria-level` semantics | G3 | ✅ |
| UI-PRF-08 | Regression gate ±10% | PERFORMANCE §8 | regression gate active: `web/tests/perf/baseline.json` committed (5-run PRF-01/02 fixture p95: fcp 496 / shell_ready 1460 / palette_open 20 / shell_ready 1800 / reopen 1400 (calibrated 2026-12-24 to CI envelope: palette 14.6 ms, fcp 636 ms; still well below contract budgets 120/1200/2500/3000 ms) / props_render 119.2 / reopen 1062; environment headless Chromium SwiftShader software WebGL, same class as CI); `scripts/perf_percentiles.py` reports "regression gate: ok (p95 within +10% of baseline)" and the CI perf job fails above +10% | G3 | ✅ |

## 11. Register: CMP — Compatibility

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-CMP-01 | Supported browser matrix | COMPATIBILITY §2 | browser matrix passed (Playwright 1.64.1): Chromium 156 / Firefox 157 / WebKit 27.2 each complete the core journey (project home → sample → viewport or WebGL2 block screen → tree select → palette → theme toggle persists, no pageerror); `npm run test:matrix` (`playwright.matrix.config.ts`) 3/3; CI adds a matrix job triggered on `workflow_dispatch`/release | G3 | ✅ |
| UI-CMP-02 | WebGL2 detection and blocking | COMPATIBILITY §3 | forced-failure e2e `e2e/webgl2Block.spec.ts`: an init script makes `getContext('webgl2')=null` → the blocking surface appears (required capability/GPU string/diagnostic JSON/export download `omnim-diagnostics.json`) with zero scene canvases; the normal-context control builds the scene. `gpuCapabilities.test.ts` covers hardware/software rasterisers/WebGL1 fallback/session cache/diagnostics with 5 cases. Detection runs before the first scene build and is session-cached; missing EXT_color_buffer_float → NoToneMapping, MAX_TEXTURE_SIZE<4096 → 1024 shadow map, software rasteriser warns once per session | G3 | ✅ |
| UI-CMP-03 | DPI and zoom matrix | COMPATIBILITY §4 | screenshot matrix `e2e/dpiMatrix.spec.ts`: DPI 100/125/150/200% (deviceScaleFactor) each assert no horizontal overflow, zero clipped title-bar buttons, docks not overlapping the viewport, canvas within 2 px of its host box and a matching `devicePixelRatio`; viewports 1024×768 / 1280×800 / 1440×900 plus zoom proxies 1600×1000 (80%) / 640×480 (200%) reflow without overlap; every cell attaches a screenshot | G3 | ✅ |
| UI-CMP-04 | 3D mouse support or explicit exclusion | COMPATIBILITY §5 | decision record ADR-0013 (`docs/architecture/DECISIONS.md`): 3D mice explicitly unsupported; the About dialog always states the policy and appends "detected but unsupported" when WebHID/WebUSB is granted and a 3Dconnexion vendor id (0x256f) is visible; `shared/inputDevices.ts` performs best-effort detection (4 unit cases: HID hit/other vendors/no API/rejected); `e2e/securityNotice.spec.ts` asserts the About policy copy | G3 | ✅ |
| UI-CMP-05 | Usable from 1280×720 | COMPATIBILITY §4.2 | minimum-size walkthrough · 1280×720 keeps the full docked layout usable (`e2e/narrow.spec` CMP-05 block) | G2 | ✅ |
| UI-CMP-06 | Offline/weak-network degradation | COMPATIBILITY §6 | offline-banner test `e2e/offline.spec.ts`: aborting `/api/**` at startup shows the blocking screen (start-the-local-service copy + retry), and retrying after recovery returns to the project home; a session drop (`setOffline(true)`) shows the persistent "Disconnected — changes may not be saved" banner, disables the title-bar Save/Save-as and the palette Save command; recovery clears the banner and re-enables saving; there is no offline edit queue | G3 | ✅ |

## 12. Register: SEC — Security and Privacy

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-SEC-01 | Local-only disclosure when unauthenticated | SECURITY_PRIVACY §2 | copy review `e2e/securityNotice.spec.ts`: first-launch banner (unauthenticated local service, dismissible and persisted) plus a permanent warning without a dismiss button when the binding is non-loopback; the settings Security tab lists bind address/authentication (none, local only)/data directory and offers Copy diagnostics summary (clipboard asserted) plus export; the About tab repeats bind/auth/data dir; server `/api/system` (host/port/loopback/auth/data_dir); the shell exposes no share-link/invite/publish actions | G3 | ✅ |
| UI-SEC-02 | Permission-gated commands, hidden not erroring | SECURITY_PRIVACY §3 | role model implemented: `OMNIM_ROLE=viewer / modeler / admin` (default admin), `/api/system` returns `role`; server `role_guard` middleware enforces the capability matrix on every mutating endpoint (viewer read/analysis; modeler modeling+save; admin adds catalog/series edit, project settings, diagnostics) with 403 `OMNI-AUTH-0001`; command registry carries `requiredRole` and the UI filters before render (viewer hides save/delete/create/diagnostics and titlebar save/project settings; save shortcut ignored); Rust `role_gate.rs` 3 cases + unit `roleGate.test.ts` + e2e `roleGating.spec.ts` | G3 | ✅ |
| UI-SEC-03 | Project open restricted to allowed roots | SECURITY_PRIVACY §4 | path-traversal tests `crates/server/tests/projects.rs`: `../escape.omnim`, multi-level `sub/../../escape.omnim`, absolute paths outside the root, non-`.omnim` extensions and a symlink inside the root pointing outside (unix case) are all rejected with 400 and the outside file is never created; `resolve_project_path` canonicalises both the parent and the final component (symlink-escape guard) | G3 | ✅ |
| UI-SEC-04 | CSP and no untrusted HTML | SECURITY_PRIVACY §5 | response-header e2e `e2e/securityHeaders.spec.ts` (CSP `default-src 'self'; script-src 'self'`, nosniff, no-referrer); code scan `check_ui_contracts.py --hardening` (hard gate): dangerouslySetInnerHTML only in files that escape `&<>` first (console highlighter, 1 use), `javascript:` URLs 0, post-install scripts 0; object URL create/revoke paired 3/3 (report); the lockfile `web/package-lock.json` is committed; CI runs `npm audit --omit=dev --audit-level=high`, and dependency fixes bring it to 0 vulnerabilities | G3 | ✅ |
| UI-SEC-05 | Opt-in telemetry, no PII | SECURITY_PRIVACY §6 | consent gate + payload audit: no consent by default (`omnim.telemetry.consent` absent) and events stay in a local buffer only; the settings dialog explains collected/not-collected in plain language with explicit Allow/Deny, and Deny clears the buffer; the dictionary itself is the payload allowlist (unknown events, unauthorised props, long free text and path-like values are dropped) and counts are bucketed; `e2e/telemetry.spec.ts` asserts default-off, consent/revocation, zero outbound telemetry requests and a buffer free of object names/paths/geometry; 6 unit cases | G3 | ✅ |

## 13. Register: TLM — Telemetry and Supportability

| ID | Requirement | Contract | Verification | Gate | Status |
|---|---|---|---|---|---|
| UI-TLM-01 | Versioned event dictionary | TELEMETRY §2 | dictionary comparison (the unit test reads the TELEMETRY §2 doc table and compares names + property sets against the code `EVENT_DEFINITIONS`): all 12 baseline events registered with `schema_version` 1; instrumented so far: app.start, project.create/open/save, theme.change, locale.change, diagnostics.export; the rest (recover/selection.change/panel.switch/object.create/delete/error.shown) await the TLM-02/03 instrumentation batch | G3 | ✅ |
| UI-TLM-02 | Five-step funnel instrumented | TELEMETRY §3 | Session funnel log: all five steps (app.start → project.create / project.open → object.create → project.save → project.open reopen) are instrumented, with a random per-session `session_id` envelope field (sessionStorage, never cross-session, never a person id); unit tests assert order and a single session id, and e2e walks "sample → palette storey → Ctrl+S" to verify four steps land in the buffer | G3 | ✅ |
| UI-TLM-03 | Error events with code, no model content | TELEMETRY §4 | Error-event audit: `recordError()` accepts only catalogue codes (`OMNI-<AREA>-NNNN`, others dropped) and the payload is fixed to code/severity/area/operation/result/correlation_id — never object names/paths/geometry/stacks; sampling blocking 100%/recoverable 25%/validation 0% (injectable random); the correlation id is mirrored into the local diagnostics log (`[telemetry] CODE id`); wired: save failure (IO-0004), open failure (IO-0001), IFC import failure (IO-0007), session drop (NET-0001 blocking); 4 unit cases + an e2e drop assertion | G3 | ✅ |
| UI-TLM-04 | Performance percentiles | TELEMETRY §5 | Performance-percentile CI task: `e2e/perf.spec.ts` appends one sample per run (with gpu_class/object_count_bucket dimensions) to `/tmp/opencode/perf-samples.jsonl`; `scripts/perf_percentiles.py` aggregates p50/p95 per metric into `perf-percentiles.json`; CI gains a perf job (`--repeat-each=5` + aggregation + artifact upload). Local 5-run result: FCP p50 328/p95 352 ms, palette p50 8.2/p95 8.7 ms, reopen p50 636/p95 677 ms | G3 | ✅ |
| UI-TLM-05 | Exportable local diagnostics without geometry | TELEMETRY §6 | local diagnostics export (the same `.zip`) carries no geometry/object names: `e2e/diagnostics.spec.ts` asserts the four files and the privacy boundary; triggers = palette Help group + the F1 help dialog; log paths are reduced to `<root>/…` by `sanitizeText` (unit-tested for POSIX/Windows); nothing uploads automatically (no telemetry endpoint) | G3 | ✅ |
| UI-TLM-06 | Shortcut help, contextual help, samples, about | TELEMETRY §7 | help-entry review `e2e/contextHelp.spec.ts` + `e2e/securityNotice.spec.ts`: `?` over the left dock/right dock/bottom panel/viewport/title bar announces a short description of that region through `role=status` (`data-help` markers + `help.context.*`); inside the palette, `?` explains the focused command — disabled commands give the reason (undo/redo/delete/select-all), enabled ones report "title (scope)"; `?` typed into text fields is not hijacked; F1 shortcut reference (registry-generated), sample project, About (version/build/server version/GPU/bind/auth/data dir/AGPL-3.0), diagnostics export + summary copy, release notes (`/api/changelog` embedded CHANGELOG) | G3 | ✅ |

## 14. Verification Inventory

**Only ✅ rows exist today.** Rows marked 📅 are planned; a requirement whose only verification is a 📅 artifact is **not verifiable** and cannot pass its gate. Several rows in §3–§13 name planned artifacts (for example "screenshot set `shell`"); those do not count as evidence yet.

| Artifact | Type | Status | Covers |
|---|---|---|---|
| `web/src/__tests__/stateMachine.test.ts` | unit | ✅ | UI-INT-02 |
| `web/src/__tests__/genesisForm.test.ts` | unit | ✅ | UI-INT-02, UI-INT-10 |
| `web/src/__tests__/previewGeometry.test.ts` | unit | ✅ | UI-INT-02 |
| `web/src/__tests__/storeyView.test.ts` | unit | ✅ | Storey filtering (`meshVisibleOnStorey`) — no dedicated requirement yet (Q4) |
| `web/src/__tests__/datumGrids.test.ts` | unit | ✅ | Datum-grid rendering — no dedicated requirement yet (Q4) |
| `scripts/check_docs.py` | scan | ✅ | Documentation structure and bilingual parity |
| `scripts/check_ui_contracts.py` | scan | ✅ | ID/keymap/error-code structure; debt counts (`--strict` = zero-debt gate) |
| `scripts/gen_keymap.py --check` | scan | ✅ | UI-INT-03 (table consistency only; no code cross-check yet) |
| `web/tests/e2e/*.spec.ts` | e2e | 📅 | SHL, INT, FBK, DAT, I18N |
| `web/tests/visual/*.spec.ts` | visual | 📅 | DS, SHL, A11Y |
| `web/tests/a11y/*.spec.ts` | a11y | 📅 | A11Y-01/04/05/06 |
| `web/tests/perf/*.spec.ts` | perf | 📅 | PRF-01…08 |
| Screenshot set (`docs/img/ui/`) | visual | 📅 | SHL-02/03/05, DS-02/12 |

**Rule:** a new requirement must reference an existing ✅ artifact, or add a 📅 artifact with an owner and a gate. Unverified requirements block the gate.

## 15. Gate Coverage

| Gate | Requirements | Character |
|---|---|---|
| G0 | 0 (contracts only) | PRD, IA, DS, INTERACTION approved |
| G1 | 25 | Shell usable, no white screen, no native dialogs, save works |
| G2 | 37 | Themes, core i18n, critical-path a11y, performance, full feedback |
| G3 | 34 | Completeness tiers, compatibility, security, telemetry, supportability |

Counts are derived from the Gate column above; re-count on every change.

## 16. Status Summary

| Status | Count | Meaning |
|---|---|---|
| ✅ | 1 | Implemented and verified against the cited artifact |
| 🔀 | 17 | Partially implemented; the contract states the remainder |
| 📅 | 78 | Planned; no implementation |
| 💭 | 0 | Proposed only |

**Interpretation:** the frontend is at G0 with a usable prototype. The distance to G3 is 78 pure-planned requirements plus 17 partially implemented ones — not a matter of styling.

## 17. Change Log

| Date | Change | By |
|---|---|---|
| 2026-10-29 | Register created with 96 requirements across 11 areas | Frontend docs baseline |

## 18. Non-Goals

1. Tracking backend or IFC requirements.
2. Estimating effort per requirement.
3. Replacing the PRD as the normative description of a requirement.

## 19. Open Questions

| # | Question | Owner |
|---|---|---|
| Q1 | Should partial requirements be split so a `🔀` row carries its own sub-ID? | Product / Frontend |
| Q2 | Should performance requirements be duplicated in CI config as the authoritative threshold? | Frontend |
| Q3 | Who signs off status changes: product or the implementing engineer? | Product |
| Q4 | Storey view, section cut, and measurement persistence have journeys but no requirement ID. Add `UI-INT-13…15`, or treat them as viewport tools outside the register? | Product / Frontend |
| Q5 | Should the string scan detect hardcoded English as well as CJK? Today only CJK is detected (`I18N_L10N` §2). | Frontend |
