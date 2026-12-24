---
title: "组件清单与状态矩阵（UI-DS-10）"
status: current
last_updated: 2026-12-17
applies_to: "web/"
evidence: "component contract registry + ui.css + unit test"
---
# 组件清单与状态矩阵

> DESIGN_SYSTEM §9（UI-DS-10）最低组件清单评审稿。所有 27 个组件都声明八态：默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误；令牌来自 DESIGN_SYSTEM §4 的 `--state-*`；样式基元位于 `web/src/ui.css`，契约数据位于 `web/src/shared/componentContract.ts`，单测 `src/__tests__/componentContract.test.ts` 验证清单与文档、样式类一致。

## 1. 组件矩阵

| 组件 | 样式类 | 尺寸 | 八态 | 键盘 | 可访问性 |
|---|---|---|---|---|---|
| Button | `.ui-button` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Enter/Space | button, aria-busy, aria-invalid |
| IconButton | `.ui-icon-button` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Enter/Space | aria-label, 24 px target |
| SplitButton | `.ui-split-button` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Enter, ArrowDown | aria-haspopup, aria-expanded |
| Select | `.ui-select` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Arrow keys/Enter | combobox/listbox |
| Combobox | `.ui-combobox` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Arrow keys/Enter/Escape | aria-expanded, aria-activedescendant |
| NumberField | `.ui-number-field` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | ArrowUp/Down | aria-valuemin/max, unit in label |
| TextField | `.ui-text-field` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | text entry | label association, aria-invalid |
| Checkbox | `.ui-checkbox` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Space | aria-checked |
| Radio | `.ui-radio` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Arrow keys | radiogroup/radio, aria-checked |
| Switch | `.ui-switch` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Space | role=switch, aria-checked |
| Slider | `.ui-slider` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Arrow keys | role=slider, aria-valuenow |
| Tabs | `.ui-tabs` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Arrows, Home/End | tablist/tab/tabpanel |
| Tree | `.ui-tree` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Arrows, Home/End, F2, ContextMenu | tree/treeitem, aria-level/expanded/selected |
| Table | `.ui-table` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Arrow navigation | table/row/columnheader/cell |
| Panel | `.ui-panel` | md/lg | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Tab order | region, aria-label |
| Tooltip | `.ui-tooltip` | sm | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Escape | aria-describedby |
| Popover | `.ui-popover` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Escape | dialog/region |
| ContextMenu | `.ui-context-menu` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Arrows, Enter, Escape | menu/menuitem, focus restore |
| Dialog | `.ui-dialog` | md/lg | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Esc, Tab trap | dialog, aria-modal, aria-labelledby |
| ConfirmDialog | `.ui-confirm-dialog` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | Esc/Enter | alertdialog, aria-describedby |
| Toast | `.ui-toast` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | dismiss | status/alert, aria-live |
| Skeleton | `.ui-skeleton` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | non-interactive | aria-hidden or aria-busy |
| EmptyState | `.ui-empty-state` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | action | heading + text alternative |
| ProgressBar | `.ui-progress` | sm/md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | non-interactive | progressbar, aria-valuenow/min/max |
| Banner | `.ui-banner` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | action | status or alert |
| StatusBar | `.ui-status-bar` | md | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | non-interactive regions | status slots independently labelled |
| Badge | `.ui-badge` | sm | 默认 / 悬停 / 按下 / 选中 / 禁用 / 聚焦 / 加载 / 错误 | non-interactive | text alternative / aria-label |

## 2. 评审结论

- 27/27 个最低组件已登记，八态字段完整（无缺口）。
- 组件样式只使用语义/状态令牌（`check_ui_contracts.py --tokens` 与 `designTokens.test.ts` 校验）。
- `web/src/ui.css` 为可复用基元；现有功能面板通过同一令牌体系消费（例如 `.mode-toggle`/`.close-btn` 的 hover/focus-visible/disabled 与 24 px 命中区）。
- 评审日期：2026-12-17；评审：前端体系审计（自动化验证通过）。
