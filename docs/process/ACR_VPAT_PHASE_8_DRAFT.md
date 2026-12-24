---
title: "OmniM phase-8 Accessibility Conformance Report (ACR/VPAT draft)"
status: design
last_updated: 2026-12-24
applies_to: "web/"
evidence: "A11Y-01..08 evidence; axe 0 serious on critical paths; manual screen-reader sign-off 10/10 on 2026-12-23"
---
# OmniM phase-8 ACR/VPAT Draft

> **Status: Draft.** This document organises existing automated and manual evidence in the VPAT 2.5 / WCAG 2.2 AA structure for product/legal and external review sign-off; it is **not a finalized legal conformance statement**. Before signing a formal ACR, complete [RELEASE_CHECKLIST](RELEASE_CHECKLIST.md) §7 and external review (ROADMAP Q2).

## 1. Product and Scope

| Item | Value |
|---|---|
| Product | OmniM web workspace (local React + Rust service) |
| Version / build | phase-8 / `b0bfb5f` (tag `phase-8`) |
| Evaluation date | 2026-12-24 |
| Methods | Playwright + axe-core automated audit, keyboard/screen-reader manual kit, contrast token audit, high-contrast/reduced-motion tests |
| Languages | zh-CN, en-US |
| Target standard | WCAG 2.2 Level AA |

## 2. Test Environment

| Environment | Notes |
|---|---|
| Automated rules | Chromium (Playwright), `e2e/axe.spec.ts`: 0 serious/critical violations on critical paths |
| Keyboard/semantics | `e2e/a11y.spec.ts`, `e2e/focus.spec.ts`, `e2e/dialogs.spec.ts` |
| Visual/themes | Dark/light AA contrast, high-contrast `data-theme="hc"`, `e2e/theme.spec.ts`, `e2e/highContrast.spec.ts` |
| Motion | `e2e/reducedMotion.spec.ts` (`prefers-reduced-motion` degradation) |
| Responsive/DPI | `e2e/dpiMatrix.spec.ts`, `e2e/narrow.spec.ts` |
| Manual screen reader | Reviewer ronekyng signed 10/10 scenarios on 2026-12-23 (NVDA/VoiceOver-capable environment) |
| Browser matrix | Chromium 156 / Firefox 157 / WebKit 27.2 (`e2e/compatMatrix.spec.ts` 3/3) |

## 3. WCAG 2.2 AA Summary

| Principle / criterion | Conformance | Evidence / notes |
|---|---|---|
| 1.1.1 Non-text Content (A) | Supports | `#viewport-description` gives object count/camera/storey; Describe scene command, icon button aria-labels, decorative icons `aria-hidden` |
| 1.3.1 Info and Relationships (A) | Supports | tree/treeitem, table/row/cell, tablist/tab/tabpanel, dialog/alertdialog, menu/menuitem, role=status/alert |
| 1.3.2 Meaningful Sequence (A) | Supports | Object-tree `aria-level`, focus order, panel/dialog order; e2e coverage |
| 1.3.4 Orientation (AA) | Supports | Layout/theme not orientation-dependent; logical CSS property scan `rtl_physical=0` |
| 1.3.5 Identify Input Purpose (AA) | Partially Supports | Form fields have accessible names and units; personal-data autocomplete attributes are not exhaustively annotated (local tool has no accounts) |
| 1.4.1 Use of Color (A) | Supports | Status not conveyed by colour alone (icon/text/aria-selected/aria-checked) |
| 1.4.3 / 1.4.6 Contrast (AA/AAA) | Supports (AA) | Key surfaces ≥4.5:1/3:1 in both themes; high contrast ≥3:1/4.5:1; `theme.spec.ts`/`highContrast.spec.ts` |
| 1.4.4 Resize Text (AA) | Supports | Type tokens and DPI matrix 100–200%, zoom 80–200% without clipping |
| 1.4.10 Reflow (AA) | Supports | 1024×768–1440×900 and narrow drawer layout without horizontal overflow (`dpiMatrix.spec.ts`, `narrow.spec.ts`) |
| 1.4.12 Text Spacing (AA) | Supports | 4 px spacing scale and flexible layouts; no fixed-height clipping of body text |
| 2.1.1 Keyboard (A) | Supports | All critical paths keyboard-operable; F6 region cycling, tree arrows, dialog focus trap/Esc |
| 2.1.2 No Keyboard Trap (A) | Supports | Dialog Esc closes and returns focus; Tab leaves inputs (`dialogs.spec.ts`, `focus.spec.ts`) |
| 2.1.4 Character Key Shortcuts (A) | Partially Supports | Viewport has single-key shortcuts (W/E/F/H/G/O/X etc.) disabled in inputs; no user remapping yet (known improvement) |
| 2.2.1 Timing Adjustable (A) | Supports | No forced time limits; auto-dismissing toasts never hold sole information (persistent coded errors remain expandable) |
| 2.3.1 Flashing (A) | Supports | No flashing content; reduced-motion/high-contrast disable animations |
| 2.4.1 Bypass Blocks (A) | Supports | Region focus (F6) and landmark roles; document title synchronized |
| 2.4.3 Focus Order (A) | Supports | Focus order matches visual order; route changes focus the heading |
| 2.4.4 Link Purpose (A) | Supports | Clear link labels (release notes/diagnostics); external links `rel=noopener noreferrer` |
| 2.4.6 Headings and Labels (AA) | Supports | Page h1, dialog aria-labelledby, dictionary-backed accessible names |
| 2.4.7 Focus Visible (AA) | Supports | 2 px `:focus-visible` ring; `focus.spec.ts` asserts outline 2px/offset 2px |
| 2.4.11 Focus Not Obscured (AA) | Supports | Overlays stay within viewport and take focus; background inert (`useDialogFocus`) |
| 2.5.1 Pointer Gestures (A) | Supports | Selection/drag have keyboard or menu alternatives; right-drag viewport gesture documented with keyboard alternatives |
| 2.5.3 Label in Name (A) | Supports | Visible labels match accessible names (manual suite scenarios 6/7) |
| 2.5.7 Dragging Movements (AA) | Partially Supports | Object-tree drag reparent is primarily pointer-driven; full keyboard alternative is an improvement item (§4) |
| 2.5.8 Target Size (AA) | Supports | Compact icon/panel buttons keep ≥24×24 hit targets; axe target-size passes |
| 3.1.1 Language of Page (A) | Supports | `<html lang>` follows zh-CN/en-US |
| 3.1.2 Language of Parts (AA) | Supports | Language switcher names each language natively; pseudo-locale is diagnostic only |
| 3.2.1 On Focus (A) | Supports | No unexpected context changes; dialog focus management explicit |
| 3.2.2 On Input (A) | Supports | No auto-navigation on input; validation errors are inline and readable |
| 3.3.1 Error Identification (A) | Supports | Coded four-part errors (title/reason/recovery/details); inline field validation |
| 3.3.2 Labels or Instructions (A) | Supports | Visible labels + units; dialog context and last-saved time |
| 3.3.4 Error Prevention (AA) | Supports | Destructive actions confirm/undo/snapshot; failed saves never clear dirty state |
| 4.1.2 Name, Role, Value (A) | Supports | axe critical paths 0 serious; roles/aria states asserted by e2e |
| 4.1.3 Status Messages (AA) | Supports | Dedicated polite/assertive live regions independent from toasts, 2 s progress throttle; manual screen-reader sign-off 10/10 |

## 4. Known Limitations and Follow-ups

1. **Formal sign-off pending**: this draft carries no legal/product signature and has not had an independent third-party audit; complete ROADMAP Q2 review.
2. **2.1.4 / 2.5.7**: single-key shortcuts are not user-remappable and tree drag-reparent lacks a complete keyboard alternative; candidate next-stage improvements.
3. **Screen-reader matrix**: manual sign-off covers the reviewer environment (2026-12-23); periodic sampling across NVDA/VoiceOver versions is still needed.
4. **3D viewport**: canvas-only content has text alternatives via viewport summary and properties panel; spatial manipulation itself is not fully equivalent for blind users.

## 5. Evidence References

- Register: `docs/product/REQUIREMENTS_REGISTER(.zh-CN).md` A11Y rows across G1/G2/G3
- Manual kit: `docs/guides/A11Y_MANUAL_REVIEW(.zh-CN).md` (includes sign-off record)
- Automated specs: `web/e2e/{axe,a11y,a11ySnapshot,focus,dialogs,theme,highContrast,reducedMotion,dpiMatrix,compatMatrix,liveAnnouncements}.spec.ts`
- Contracts: [A11Y](../specification/ui/A11Y.md), [COMPATIBILITY](../specification/ui/COMPATIBILITY.md)
