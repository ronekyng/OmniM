---
title: "OmniM UI Compatibility Matrix"
status: design
last_updated: 2026-10-29
applies_to: "web/"
evidence: "n/a (design contract)"
---
# OmniM UI Compatibility Matrix

> **Contract scope.** This document fixes supported browsers, WebGL capability gating, display and input matrix, 3D mouse policy, network degradation, and the test procedure. It is the normative source for requirements `UI-CMP-01` … `UI-CMP-06`.
>
> **Dual-track maintenance obligation**: `COMPATIBILITY.zh-CN.md` is a maintained translation. Keep section numbering, matrix rows, and requirement IDs aligned in the same change.
>
> **Status.** Design contract. No compatibility suite exists today.

## 1. Purpose

A commercial engineering application states exactly where it runs. "It works in my browser" is not a support policy.

## 2. Browser Matrix

| Browser | Versions | Tier | Notes |
|---|---|---|---|
| Chrome / Edge (Chromium) | Latest two stable | **Primary** | Reference browser for performance |
| Firefox | Latest two stable | Supported | Pointer lock and shadow quality verified |
| Safari (macOS) | Latest two major | Supported | WebGL2 required; no Windows Safari |
| Safari (iOS/iPadOS) | — | **Unsupported** | Not a target platform |
| Other Chromium builds | Same engine version | Best effort | No support commitment |

Rules:

1. "Latest two" means the current and previous major version at release time.
2. A browser drops out of support only with a release-note deprecation one minor version ahead.
3. Tests run on the primary browser every PR; the full matrix runs per release candidate.

Requirement: UI-CMP-01.

**Delivered (2026-12-17, UI-CMP-01 ✅):** full three-engine matrix — `playwright.matrix.config.ts` + `npm run test:matrix` run the core journey on Chromium 156, Firefox 157 and WebKit 27.2 (project home → sample → 3D viewport or WebGL2 block screen → tree select → command palette → theme toggle persists, no pageerror), 3/3 with screenshot artifacts; CI adds a `matrix` job (`workflow_dispatch` and `release/*` triggers; the primary Chromium suite still runs on every PR).

## 3. WebGL Capability

| Check | Action when missing |
|---|---|
| WebGL2 context | Block with a page explaining the requirement and how to enable hardware acceleration |
| `EXT_color_buffer_float` | Disable HDR-ish tone mapping fallback; continue |
| Instanced arrays | Disable instancing path; warn in diagnostics |
| Max texture size < 4096 | Reduce shadow map; continue |
| Software renderer detected | Warn once, allow entry, record a telemetry event |

Rules:

1. Capability detection happens before the first scene build and is cached for the session.
2. The blocking screen must not be a white page; it includes the required capability, the detected GPU string, and a diagnostics export.
3. The app never silently degrades to a 2D-only mode.

Requirement: UI-CMP-02.

**Delivered (2026-11-27, UI-CMP-02 ✅):** `web/src/shared/gpuCapabilities.ts` detects before the first scene build and **caches per session** (`sessionStorage['omnim.gpu.caps']`, in-memory in private mode): a missing WebGL2 context makes `ThreeViewer` render a blocking surface (`role=alert`, never a white screen) — the requirement, the detected GPU string, the diagnostic JSON and an Export diagnostics download (`omnim-diagnostics.json`) — and it never silently degrades to a 2D mode; a missing `EXT_color_buffer_float` falls back to `NoToneMapping`; `MAX_TEXTURE_SIZE < 4096` lowers the shadow map to 1024; a software rasteriser warns once per session and continues. Evidence: `e2e/webgl2Block.spec.ts` (forced `getContext('webgl2')=null` failure test plus the normal-build control) and `src/__tests__/gpuCapabilities.test.ts` (5 cases).## 4. Display and Input

### 4.1 DPI and zoom

| Setting | Requirement |
|---|---|
| DPI 100% / 125% / 150% / 200% | No clipped controls, no overlapping docks |
| Browser zoom 80% / 100% / 125% / 150% / 200% | Layout reflows; canvas resizes correctly |
| Mixed-DPI multi-monitor | Moving the window between monitors preserves layout |
| Color profile | sRGB assumed; no color management for model data |

**Delivered (2026-11-27, UI-CMP-03 ✅):** the display-matrix fixture — four DPI levels (100/125/150/200%) and three viewports (1024×768, 1280×800, 1440×900) plus zoom proxies (1600×1000 = 80%, 640×480 = 200%) assert no horizontal overflow, zero clipped title-bar buttons, docks not overlapping the viewport, the canvas within 2 px of its host box and a matching DPR; every cell attaches a screenshot to the report. Mixed-DPI multi-monitor and colour configuration still need manual device verification (the contract assumes sRGB and does no colour management). Evidence: `e2e/dpiMatrix.spec.ts`.

### 4.2 Minimum size

| Size | Behavior |
|---|---|
| ≥1920×1080 | Full layout |
| 1440×900 | Full layout, reference screenshot size |
| 1280×720 | **Minimum certified**; side docks collapse to icon rails |
| 1024×720 – 1279×720 | Degraded: icon rails only, not certified for support |

**Delivered (2026-11-04, G2 · CMP-05)**: a 1280×720 walkthrough is asserted — the full docked layout is usable (properties panel shows, right dock >260 px) with no folding classes and no blocking notice; the 1024–1279 band uses the folded form (see IA_SHELL §7). Evidence: `e2e/narrow.spec.ts` CMP-05 block.
| <1024×720 | Blocking notice with the minimum requirement |

Requirement: UI-CMP-03, UI-CMP-05.

## 5. 3D Mouse

| Rule | Value |
|---|---|
| Status | **Not supported in this release**, explicitly declared |
| Detection | If a 3Dconnexion device is present, the About dialog states it is unsupported |
| Future | Support requires a dedicated navigation adapter and a device test matrix |
| Requirement | UI-CMP-04 |

Declaring a non-feature is part of the compatibility contract: users must not discover it by trial.

**Delivered (2026-11-27, UI-CMP-04 ✅):** decision record [ADR-0013](../../architecture/DECISIONS.md) (3D mice explicitly unsupported); the About dialog always shows "3D mouse: not supported in this version (3Dconnexion and similar devices)" and appends "device detected but unsupported" when the browser has granted WebHID/WebUSB and a 3Dconnexion vendor id (`0x256f`) is visible; detection is best-effort (`shared/inputDevices.ts`, unit-tested for HID/USB/absent/rejected).

## 6. Network Degradation

| Condition | UI |
|---|---|
| Server unreachable at start | Blocking screen with "start the local server" instructions and Retry |
| Connection lost mid-session | Banner "disconnected — changes may not be saved"; save disabled; retry loop with backoff |
| Slow response (>5 s) | Progress indicator; no duplicate submissions |
| Partial response failure | Operation-level error with retry; no silent partial model |
| Requirement | UI-CMP-06 |

**Delivered (2026-11-27, UI-CMP-06 ✅):** connectivity monitoring (`shared/connectivity.ts`, zustand): a startup `/api/health` probe failure shows the blocking screen (start-the-service copy + retry), and a successful retry enters the app; a session drop (navigator offline event or a failed probe) shows the persistent "Disconnected — changes may not be saved" banner, disables the title-bar Save/Save-as and the palette Save command, and retries with 1→2→4→8→15→30 s backoff; recovery clears the banner and announces "Connection restored". There is no offline edit queue — no fake saves. Evidence: `e2e/offline.spec.ts`.

Rules: no offline editing queue in this release; the user is told the truth instead of being given a false "saved" state.

## 7. Test Procedure

| Layer | Scope | Frequency |
|---|---|---|
| Smoke | Primary browser, critical paths | Every PR |
| Matrix | All supported browsers, critical paths | Release candidate |
| Display matrix | Four DPI values, three viewport sizes, two themes | Release candidate |
| Capability | Forced WebGL2 failure, software renderer | Release candidate |
| Evidence | Screenshot set archived with the release | Release |

## 8. Non-Goals

1. Internet Explorer or legacy Edge.
2. Mobile browsers.
3. Linux distribution-specific browser builds beyond Chromium/Firefox.
4. Remote desktop GPU acceleration guarantees.

## 9. Open Questions

| # | Question | Owner | Needed by |
|---|---|---|---|
| Q1 | Is Safari support required for the first commercial release? | Product | G3 |
| Q2 | Do we support Firefox ESR for enterprise customers? | Product | G3 |
| Q3 | Should 4K at 200% DPI be a tested reference configuration? | Frontend | G3 |
