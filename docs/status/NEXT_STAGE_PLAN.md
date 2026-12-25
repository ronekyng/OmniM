---
title: "OmniM Next-Stage Kickoff Plan (Proposal)"
status: current
last_updated: 2026-12-24
applies_to: "repo"
evidence: "phase-8 release baseline; batch-9 closure review complete (PHASE_9_CLOSURE_REVIEW); 8-5 delivered; 8-4 precise takeoff/mass properties slice selectively unfrozen; Q7 decision recorded"
---
# OmniM Next-Stage Kickoff Plan (Proposal)

> **Decision record (2026-12-24):** mainline A (batch 9 AI compilation closure) delivered P9-S0..S6 and passed its closure review ([PHASE_9_CLOSURE_REVIEW](PHASE_9_CLOSURE_REVIEW.md)); 8-5 domain panel filters and domain-aware drag is delivered (8-5 ✅). **Q7 updated: after 8-5, selectively unfreeze the 8-4 "precise takeoff/mass properties" slice (mesh volume/surface area/material density and mass); 8-1 to 8-3 and the rest of 8-4 stay frozen.** D3–D5 remain open.

> **Status: active.** This document tracks phase-8 carry-over items, the selected mainline and remaining decisions; capability delivery state is tracked in [ROADMAP](ROADMAP.md) and [CHANGELOG](CHANGELOG.md).

## 1. Purpose and Baseline

- **Release baseline:** `main b0bfb5f` / annotated tag `phase-8` (2026-12-24).
- **Gate state:** G1 25/25, G2 37/37, G3 34/34 requirements complete; phase-8 release artifacts (release notes, support runbook, ACR/VPAT draft) delivered, with external ACR/VPAT sign-off pending.
- **Freeze state:** 8-5 is delivered; the 8-4 "precise takeoff/mass properties" slice is selectively unfrozen; 8-1 to 8-3 and the rest of 8-4 stay frozen, with only security/data-loss/regression fixes excepted.
- **Goal:** pick the next mainline and complete docs-first preparation without regressing passed gates.

## 2. Carry-over Items

| Source | Item | Impact | Suggested owner |
|---|---|---|---|
| KI-2026-01 | External ACR/VPAT review and sign-off incomplete (draft delivered) | Formal conformance statement | Release follow-up (Product / Legal / Accessibility) |
| KI-2026-02 | 5000-object static is 22 fps (≥20 contract floor, below 30 target) | Large-scene performance | Optional performance slice (instancing/render batching) |
| KI-2026-03 | Remaining stage-8 domain scope: 8-1 full IFC/MEP/precise quantities, 8-2 persistent alignment/profile and contours, 8-3 fitting templates/P&ID, 8-4 precise takeoff/mass properties (slice selectively unfrozen; 8-5 delivered) | Domain capability coverage | 8-4 precise takeoff/mass slice unfrozen; 8-1 to 8-3 and the rest of 8-4 stay frozen |
| KI-2026-04 | Perf baseline captured on CI software rendering; hardware GPU re-test covers frame rate only | Budget headroom varies by machine | Release follow-up (B9 reference-machine re-test) |

## 3. Candidate Workstreams

| Option | Scope | Current base and gaps | Prerequisite | Recommendation |
|---|---|---|---|---|
| A: Batch 9 AI compilation closure | Multi-step planning, validation-feedback loop, confidence and human-in-the-loop preview, RAG standards retrieval | AMIR engine, providers, natural-language→command, multi-turn chat, reverse description and `/api/amir/*` endpoints exist; P9-S0..S3 delivered, RAG contract in [AMIR_SPEC](../specification/AMIR_SPEC.md) §4.3 | Contract update; decision on AI panel scope | **Selected mainline A** |
| B: Stage-8 domain closure | Remaining 8-1 to 8-4 items (see §2 KI-2026-03) | Catalog/datum/openings/assembly/routing/branches/BOM/kinematic joints/domain panel, filters and domain-aware drag delivered (8-5 ✅); gaps concentrate in kernel/geometry precision, persistent objects, precise takeoff/mass properties and full P&ID | 8-4 precise takeoff/mass properties slice unfrozen; 8-1 to 8-3 and the rest of 8-4 stay frozen | Complete the unfrozen 8-4 precise takeoff/mass slice first; evaluate the rest later |
| C: Other workstreams | Batch 10 collaboration, batch 11 format interoperability, batch 12 analysis and ecosystem | Subset or not started ([ROADMAP §6](ROADMAP.md)) | Separate architecture decisions and scope split | Not recommended as the near-term mainline |

Whichever mainline is chosen, release follow-ups (KI-2026-01/04) should be tracked separately and not consume feature capacity silently.

## 4. Recommended Order and First Preparation Tasks

Complete these documentation and decision steps before opening feature branches:

| Step | Content | Output |
|---|---|---|
| 1 | Confirm next mainline (option A / B / C) and owner | ✅ Done: mainline A (batch 9) |
| 2 | Clarify Q7 unfreeze scope (if choosing B or 8-5) | ✅ Done: after the batch-9 closure review, 8-5 filters/domain-aware drag was unfrozen and delivered |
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

**Delivered addendum (2026-12-24):** 8-5 domain panel search/category filters, domain-aware drag and shared `activeDomain`; evidence: `web/src/__tests__/domainFilters.test.ts`, `web/e2e/domainFilters.spec.ts`.

If mainline B scope (8-1 to 8-4) is selected later, open one slice per distinct gap and design the matching specification and CAD/IFC test fixtures before starting.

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
| D2 | Q7: do 8-1 to 8-4 and 8-5 unfreeze, and how much scope? | Tech lead / Product | ✅ Decided (2026-12-24): 8-5 delivered; selectively unfreeze the 8-4 precise takeoff/mass properties slice; 8-1 to 8-3 and the rest of 8-4 stay frozen |
| D3 | Owner and timing for external ACR/VPAT review and sign-off? | Product / Legal | KI-2026-01 |
| D4 | Which slice owns the B9 reference-machine baseline and the 5000-object 30 fps target? | Frontend / Performance | KI-2026-02/04 |
| D5 | Does the next stage need new requirement IDs in the register and gate board? | Product | Traceability and acceptance |

## 8. References

- [ROADMAP](ROADMAP.md) (workstreams, dependencies, freeze and open questions)
- [PHASE_9_CLOSURE_REVIEW](PHASE_9_CLOSURE_REVIEW.md) (batch-9 closure review and selective 8-5 unfreeze)
- [RELEASE_READINESS](RELEASE_READINESS.md) (gate board)
- [REQUIREMENTS_REGISTER](../product/REQUIREMENTS_REGISTER.md)
- [phase-8 release notes](../process/RELEASE_NOTES_PHASE_8.md)
- [phase-8 support runbook](../process/SUPPORT_RUNBOOK_PHASE_8.md)
- [AMIR_SPEC](../specification/AMIR_SPEC.md)
- [CHANGELOG](CHANGELOG.md)
