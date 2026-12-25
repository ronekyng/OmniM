---
title: "OmniM Next-Stage Kickoff Plan (Proposal)"
status: current
last_updated: 2026-12-25
applies_to: "repo"
evidence: "phase-9 release baseline (previously phase-8); batch-9 closure review complete (PHASE_9_CLOSURE_REVIEW); 8-5, 8-4 and 8-2-S1 delivered; Q7 decision and phase-9 release decision recorded"
---
# OmniM Next-Stage Kickoff Plan (Proposal)

> **Decision record (2026-12-24; updated 2026-12-25):** mainline A (batch 9 AI compilation closure) delivered P9-S0..S6 and passed its closure review ([PHASE_9_CLOSURE_REVIEW](PHASE_9_CLOSURE_REVIEW.md)); 8-5 domain panel filters and domain-aware drag is delivered (8-5 ✅); 8-4 precise takeoff/mass properties is delivered (8-4 ✅: mesh volume/surface area/material density and mass). **Q7 updated (2026-12-25): slice 8-2-S1 (terrain contour extraction and persistence) was selectively unfrozen and delivered (contract in [DATA_MODEL §6.8](../specification/DATA_MODEL.md)); 8-1, 8-3 and the rest of 8-2 stay frozen.** **Release decision (2026-12-25): phase-9 ships all of current `develop ae0b50c` (batch-9 baseline + 8-5 + 8-4 + 8-2-S1); ACR/VPAT reuses the phase-8 draft and stays tracked under KI-2026-01.** D3–D5 remain open.

> **Status: active.** This document tracks phase-8 carry-over items, the selected mainline and remaining decisions; capability delivery state is tracked in [ROADMAP](ROADMAP.md) and [CHANGELOG](CHANGELOG.md).

## 1. Purpose and Baseline

- **Release baseline:** annotated tag `phase-9` (2026-12-25, code baseline `develop ae0b50c`); previous baseline phase-8 (`main b0bfb5f` / 2026-12-24).
- **Gate state:** G1 25/25, G2 37/37, G3 34/34 requirements complete; phase-9 release artifacts (release notes, support runbook) delivered, with ACR/VPAT reusing the phase-8 draft and external sign-off pending (KI-2026-01).
- **Freeze state:** 8-5, 8-4 precise takeoff/mass properties and slice 8-2-S1 (terrain contour extraction and persistence) are delivered; 8-1, 8-3 and the rest of 8-2 stay frozen, with only security/data-loss/regression fixes excepted.
- **Goal:** pick the next mainline and complete docs-first preparation without regressing passed gates.

## 2. Carry-over Items

| Source | Item | Impact | Suggested owner |
|---|---|---|---|
| KI-2026-01 | External ACR/VPAT review and sign-off incomplete (draft delivered) | Formal conformance statement | Release follow-up (Product / Legal / Accessibility) |
| KI-2026-02 | 5000-object static is 22 fps (≥20 contract floor, below 30 target) | Large-scene performance | Optional performance slice (instancing/render batching) |
| KI-2026-03 | Remaining stage-8 domain scope: 8-1 full IFC/MEP, 8-2 persistent alignment/profile, 8-3 fitting templates/P&ID (8-2-S1 contours, 8-4 precise takeoff/mass properties and 8-5 delivered) | Domain capability coverage | 8-1, 8-3 and the rest of 8-2 stay frozen for later business-value evaluation |
| KI-2026-04 | Perf baseline captured on CI software rendering; hardware GPU re-test covers frame rate only | Budget headroom varies by machine | Release follow-up (B9 reference-machine re-test) |

## 3. Candidate Workstreams

| Option | Scope | Current base and gaps | Prerequisite | Recommendation |
|---|---|---|---|---|
| A: Batch 9 AI compilation closure | Multi-step planning, validation-feedback loop, confidence and human-in-the-loop preview, RAG standards retrieval | AMIR engine, providers, natural-language→command, multi-turn chat, reverse description and `/api/amir/*` endpoints exist; P9-S0..S3 delivered, RAG contract in [AMIR_SPEC](../specification/AMIR_SPEC.md) §4.3 | Contract update; decision on AI panel scope | **Selected mainline A** |
| B: Stage-8 domain closure | Remaining 8-1 to 8-3 items (see §2 KI-2026-03) | Catalog/datum/openings/assembly/routing/branches/BOM (with precise takeoff/mass properties, 8-4 ✅)/kinematic joints/domain panel, filters and domain-aware drag (8-5 ✅)/8-2-S1 contour extraction and persistence (✅) delivered; gaps concentrate in kernel/geometry precision, persistent objects and full P&ID | 8-2-S1, 8-4 and 8-5 delivered; 8-1, 8-3 and the rest of 8-2 stay frozen | Evaluate the remaining scope later by business value |
| C: Other workstreams | Batch 10 collaboration, batch 11 format interoperability, batch 12 analysis and ecosystem | Subset or not started ([ROADMAP §6](ROADMAP.md)) | Separate architecture decisions and scope split | Not recommended as the near-term mainline |

Whichever mainline is chosen, release follow-ups (KI-2026-01/04) should be tracked separately and not consume feature capacity silently.

## 4. Recommended Order and First Preparation Tasks

Complete these documentation and decision steps before opening feature branches:

| Step | Content | Output |
|---|---|---|
| 1 | Confirm next mainline (option A / B / C) and owner | ✅ Done: mainline A (batch 9) |
| 2 | Clarify Q7 unfreeze scope (if choosing B or 8-5) | ✅ Done: after the batch-9 closure review, 8-5 and 8-4 precise takeoff/mass properties were delivered; on 2026-12-25 slice 8-2-S1 contours was selectively unfrozen and delivered |
| 3 | Contract review for the chosen mainline: update AMIR_SPEC for A; DOMAINS/IFC_EXTENSION etc. for B | `docs/*` branch merged into `develop` |
| 4 | Define acceptance scenarios and requirement traceability (whether new requirement IDs are needed: §7 D5) | Acceptance checklist and test plan |
| 5 | Split initial slices and order by dependency | Task list and branch names |

## 5. Candidate Initial Slices (Proposed, Not Committed)

Mainline A is delivered and passed its closure review ([PHASE_9_CLOSURE_REVIEW](PHASE_9_CLOSURE_REVIEW.md)); the unfrozen 8-5 domain panel filters and domain-aware drag slice is delivered (2026-12-24, 8-5 ✅). The slice record follows:

| Candidate slice | Content | Acceptance evidence |
|---|---|---|
| P9-S0 Scope and contract | Update AMIR_SPEC for multi-step planning/feedback/human-in-the-loop/RAG and the AI panel interaction contract | Docs PR + review; no implementation |
| P9-S1 Multi-step plan and preview | Produce a command sequence, validate it through Validator, and preview before applying | Rust unit/integration tests + e2e preview and confirm |
| P9-S2 Validation-feedback loop | Structured validation error → readable explanation and bounded retry/suggestion | Rust tests + error-scenario e2e |
| P9-S3 Confidence and human-in-the-loop | AI panel shows confidence and risk warnings; multi-step/high-risk actions require explicit confirmation | Unit tests + e2e; audit actor is `AI_AGENT` |
| P9-S4 Standards retrieval (RAG) | Optional local standards corpus retrieval, source citations and privacy boundary | Retrieval evaluation fixture + privacy/telemetry tests |
| P9-S5 validation reference auto-repair | Bounded deterministic reference repair (`selected` single selection / unique name) with re-validation; records `plan.repairs`; client sends `selected_ids` and shows repairs | Server integration tests (selection/name/multi-select) + e2e repair note |
| P9-S6 multi-agent orchestration | Five domain agents with detection and scoped calls; merge cross-domain steps in fixed order; `steps[].agent` attribution; single-domain keeps single-pass parse | Unit tests (domain detection/agent parse/empty scope) + cross-domain server integration test + e2e attribution |
| 8-2-S1 Contour extraction and persistence (✅ delivered 2026-12-25) | Extract contours from a TerrainModel TIN at a given elevation interval and persist `ContourLine` objects with terrain linkage (single undo step, persisted by default) | [DATA_MODEL §6.8](../specification/DATA_MODEL.md); unit tests in `crates/model/src/civil.rs` (plane/hill/invalid input) + integration tests in `crates/server/tests/civil.rs` (extraction/empty result/errors/undo-redo/persistence) |

**Delivered addendum (2026-12-24):** 8-5 domain panel search/category filters, domain-aware drag and shared `activeDomain`; 8-4 precise takeoff/mass properties (BOM mesh volume/surface area/material resolution/mass and properties-panel display); evidence: `crates/model/src/geometry.rs`, `crates/server/tests/bom.rs`, `web/e2e/bom.spec.ts`, `web/src/__tests__/domainFilters.test.ts`, `web/e2e/domainFilters.spec.ts`.

Slice 8-2-S1 has been selectively unfrozen and delivered as one distinct mainline-B gap, with its contract in [DATA_MODEL §6.8](../specification/DATA_MODEL.md); for the rest of 8-1 to 8-3, still open one slice per distinct gap and design the matching specification and CAD/IFC test fixtures before starting.

## 6. Acceptance and Gate Constraints

1. Every slice maps to specification clauses, automated tests and doc updates; UI slices need e2e or component-test evidence.
2. Do not regress verified G1/G2/G3 requirements; run `scripts/test-all.sh` and `python scripts/check_docs.py` before merge.
3. New UI keeps using the panel registry, semantic tokens, `t(key)` and the unified command registry ([ROADMAP §7.2](ROADMAP.md)).
4. Keep 📅 / KI markers honest while external dependencies (ACR sign-off, reference-machine baseline) remain open.
5. Performance/resource-impacting slices must state the measurement environment and update baselines or soak plans as needed.

## 7. Decisions Needed

| # | Question | Owner | Impact |
|---|---|---|---|
| D1 | Next-stage mainline: A (AI compilation), B (stage-8 remainder) or C? | Product / Tech lead | ✅ Decided (2026-12-24): mainline A (batch 9) |
| D2 | Q7: do 8-1 to 8-4 and 8-5 unfreeze, and how much scope? | Tech lead / Product | ✅ Decided (2026-12-24; updated 2026-12-25): 8-4/8-5/8-2-S1 delivered; 8-1, 8-3 and the rest of 8-2 stay frozen |
| D3 | Owner and timing for external ACR/VPAT review and sign-off? | Product / Legal | KI-2026-01 |
| D4 | Which slice owns the B9 reference-machine baseline and the 5000-object 30 fps target? | Frontend / Performance | KI-2026-02/04 |
| D5 | Does the next stage need new requirement IDs in the register and gate board? | Product | Traceability and acceptance |

## 8. References

- [ROADMAP](ROADMAP.md) (workstreams, dependencies, freeze and open questions)
- [PHASE_9_CLOSURE_REVIEW](PHASE_9_CLOSURE_REVIEW.md) (batch-9 closure review and selective 8-5 unfreeze)
- [RELEASE_READINESS](RELEASE_READINESS.md) (gate board)
- [REQUIREMENTS_REGISTER](../product/REQUIREMENTS_REGISTER.md)
- [phase-9 release notes](../process/RELEASE_NOTES_PHASE_9.md)
- [phase-9 support runbook](../process/SUPPORT_RUNBOOK_PHASE_9.md)
- [phase-8 release notes](../process/RELEASE_NOTES_PHASE_8.md)
- [phase-8 support runbook](../process/SUPPORT_RUNBOOK_PHASE_8.md)
- [AMIR_SPEC](../specification/AMIR_SPEC.md)
- [CHANGELOG](CHANGELOG.md)
