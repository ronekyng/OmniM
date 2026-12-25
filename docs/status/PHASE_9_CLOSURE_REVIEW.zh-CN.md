---
title: "OmniM 批次 9（AI 编译）收口评审"
status: current
last_updated: 2026-12-24
applies_to: "repo"
evidence: "P9-S0..S6 交付记录、单测/集成/e2e、PR #6–#13 CI；批次 9 基线范围结论"
---
# OmniM 批次 9（AI 编译）收口评审

> 本文件记录批次 9 基线范围的收口评审与后续决定。能力现状以 [ROADMAP](ROADMAP.zh-CN.md)、[CHANGELOG](CHANGELOG.zh-CN.md) 与 [AMIR_SPEC](../specification/AMIR_SPEC.zh-CN.md) 为准。

## 1. 范围与交付证据

| 切片 | 交付 | 主要证据 |
|---|---|---|
| P9-S0 范围与契约 | `AMIR_SPEC` 计划/预览/多智能体/RAG 契约 | `docs/specification/AMIR_SPEC(.zh-CN).md` §3.4–§3.6/§4.3 |
| P9-S1 多步计划与预览 | `AmirPlan`、步骤摘要/解释/置信度/风险 | `crates/amir/src/types.rs`、`lib.rs`；`crates/server/tests/amir_plan.rs` |
| P9-S2 预览期校验 | 服务端 Validator、稳定 issue code、`can_apply` | `crates/server/src/lib.rs`、`amir_plan.rs` |
| P9-S3 置信度与人在回路 | 预览 UI、显式应用、警告/放弃/失败态 | `web/src/app/components/AiPlanPreview.tsx`、`aiPlan.ts`；`web/e2e/aiPlan.spec.ts` |
| P9-S4 规范检索（RAG） | 本地工程指南语料、BM25 风格词法检索、`plan.sources` | `fixtures/standards/`、`crates/amir/src/rag.rs`；e2e 引用展示 |
| P9-S5 引用自动修正 | 确定性引用修正、`plan.repairs`、复验、`selected_ids` | `crates/server/src/lib.rs`、`amir_plan.rs`；e2e 修正提示 |
| P9-S6 多智能体编排 | 五领域智能体、作用域调用、`plan.steps[].agent` | `crates/amir/src/{orchestrator,prompt_parser}.rs`；服务端跨领域测试；e2e 归属 |

## 2. 验证与门禁

- `scripts/test-all.sh`：Rust 全量测试 + Web 180 个单测 + 生产构建通过。
- 目标 e2e：`e2e/aiPlan.spec.ts`（计划预览/校验/人在回路/RAG 引用/引用修正/多智能体）与 `e2e/axe.spec.ts`（浅色 + 深色主题）通过。
- PR #6–#13 CI 均全绿（Rust / Web / Perf / E2E / Docs / Branch guard；Browser matrix 按设计跳过）。
- 质量边界：`DROP`/预览不修改模型、禁止自动执行、引用与智能体归属均有自动化断言。

## 3. 边界与非目标

- 通用 LLM 重写/多轮自动纠错不在基线自动执行（见 [AMIR_SPEC](../specification/AMIR_SPEC.zh-CN.md) §3.5）；当前自动修正仅覆盖确定性引用解析。
- RAG 是本地、可关闭、确定性词法检索基线，不包含向量嵌入、重排或外部标准抓取；语料为项目自编非规范指南。
- 性能门禁曾出现一次 CI 抖动（`palette_open_ms` p95 22.1 ms），重跑通过；未改变预算阈值。
- ACR/VPAT 外部签核（KI-2026-01）仍属独立发布跟进，不在批次 9 范围。

## 4. 结论与后续

**结论：** 批次 9 基线范围通过收口评审，无未关闭的基线阻塞；后续增强（自动 LLM 重试、向量 RAG 等）如需推进应另立切片与契约。

**后续决定（2026-12-24）：**

1. 定向解冻 8-5 的“领域面板筛选器 + 领域感知拖拽”切片作为下一工作流；8-1 至 8-4 及 8-5 其余范围继续冻结。
2. 8-1 至 8-4 仍按 Q7 决定在后续按业务价值评估，优先评估 8-5 剩余能力。
3. ACR/VPAT 外部签核与 B9 参考机性能基线继续由发布跟进跟踪。
