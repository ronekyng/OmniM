---
title: "Component Inventory and State Matrix (UI-DS-10)"
status: current
last_updated: 2026-12-17
applies_to: "web/"
evidence: "component contract registry + ui.css + unit test"
---
# Component Inventory and State Matrix

> DESIGN_SYSTEM §9 (UI-DS-10) minimum component inventory review. All 27 components declare the eight states (default / hover / active / selected / disabled / focus / loading / error); tokens come from DESIGN_SYSTEM §4 `--state-*`; primitives live in `web/src/ui.css`, contract data in `web/src/shared/componentContract.ts`, and `src/__tests__/componentContract.test.ts` checks the registry, docs and classes.

## 1. Component Matrix

| Component | Class | Sizes | Eight states | Keyboard | Accessibility |
|---|---|---|---|---|---|
| Button | `.ui-button` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Enter/Space | button, aria-busy, aria-invalid |
| IconButton | `.ui-icon-button` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Enter/Space | aria-label, 24 px target |
| SplitButton | `.ui-split-button` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Enter, ArrowDown | aria-haspopup, aria-expanded |
| Select | `.ui-select` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Arrow keys/Enter | combobox/listbox |
| Combobox | `.ui-combobox` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Arrow keys/Enter/Escape | aria-expanded, aria-activedescendant |
| NumberField | `.ui-number-field` | sm/md | default / hover / active / selected / disabled / focus / loading / error | ArrowUp/Down | aria-valuemin/max, unit in label |
| TextField | `.ui-text-field` | sm/md | default / hover / active / selected / disabled / focus / loading / error | text entry | label association, aria-invalid |
| Checkbox | `.ui-checkbox` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Space | aria-checked |
| Radio | `.ui-radio` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Arrow keys | radiogroup/radio, aria-checked |
| Switch | `.ui-switch` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Space | role=switch, aria-checked |
| Slider | `.ui-slider` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Arrow keys | role=slider, aria-valuenow |
| Tabs | `.ui-tabs` | sm/md | default / hover / active / selected / disabled / focus / loading / error | Arrows, Home/End | tablist/tab/tabpanel |
| Tree | `.ui-tree` | md | default / hover / active / selected / disabled / focus / loading / error | Arrows, Home/End, F2, ContextMenu | tree/treeitem, aria-level/expanded/selected |
| Table | `.ui-table` | md | default / hover / active / selected / disabled / focus / loading / error | Arrow navigation | table/row/columnheader/cell |
| Panel | `.ui-panel` | md/lg | default / hover / active / selected / disabled / focus / loading / error | Tab order | region, aria-label |
| Tooltip | `.ui-tooltip` | sm | default / hover / active / selected / disabled / focus / loading / error | Escape | aria-describedby |
| Popover | `.ui-popover` | md | default / hover / active / selected / disabled / focus / loading / error | Escape | dialog/region |
| ContextMenu | `.ui-context-menu` | md | default / hover / active / selected / disabled / focus / loading / error | Arrows, Enter, Escape | menu/menuitem, focus restore |
| Dialog | `.ui-dialog` | md/lg | default / hover / active / selected / disabled / focus / loading / error | Esc, Tab trap | dialog, aria-modal, aria-labelledby |
| ConfirmDialog | `.ui-confirm-dialog` | md | default / hover / active / selected / disabled / focus / loading / error | Esc/Enter | alertdialog, aria-describedby |
| Toast | `.ui-toast` | md | default / hover / active / selected / disabled / focus / loading / error | dismiss | status/alert, aria-live |
| Skeleton | `.ui-skeleton` | md | default / hover / active / selected / disabled / focus / loading / error | non-interactive | aria-hidden or aria-busy |
| EmptyState | `.ui-empty-state` | md | default / hover / active / selected / disabled / focus / loading / error | action | heading + text alternative |
| ProgressBar | `.ui-progress` | sm/md | default / hover / active / selected / disabled / focus / loading / error | non-interactive | progressbar, aria-valuenow/min/max |
| Banner | `.ui-banner` | md | default / hover / active / selected / disabled / focus / loading / error | action | status or alert |
| StatusBar | `.ui-status-bar` | md | default / hover / active / selected / disabled / focus / loading / error | non-interactive regions | status slots independently labelled |
| Badge | `.ui-badge` | sm | default / hover / active / selected / disabled / focus / loading / error | non-interactive | text alternative / aria-label |

## 2. Review Outcome

- 27/27 minimum components registered with complete eight-state fields (no gaps).
- Component styles consume semantic/state tokens only (`check_ui_contracts.py --tokens` and `designTokens.test.ts`).
- `web/src/ui.css` is the reusable primitive layer; feature panels consume the same token system (e.g. `.mode-toggle`/`.close-btn` hover/focus-visible/disabled and 24 px hit area).
- Review date: 2026-12-17; reviewer: frontend system audit (automated checks passing).
