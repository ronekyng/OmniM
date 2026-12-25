---
title: "OmniM phase-9 发布说明"
status: current
last_updated: 2026-12-25
applies_to: "repo"
evidence: "tag phase-9；develop 基线 ae0b50c；G1 25/25、G2 37/37、G3 34/34；release/phase-9 CI 全绿"
---
# OmniM phase-9（2026-12-25）

> 依据 [RELEASE_CHECKLIST §2](RELEASE_CHECKLIST.zh-CN.md) 模板；对应 `release/phase-9` → `main` 合并提交与 annotated tag `phase-9`，代码基线为 `develop ae0b50c`。本版本包含批次 9 AI 编译基线（P9-S0..S6）以及 phase-8 后交付的阶段 8 切片：8-5、8-4、8-2-S1。

## 亮点

- **批次 9 AI 编译基线（P9-S0..S6）**：AMIR 多步计划先经服务端 Validator 校验并在预览中展示步骤、置信度、风险与问题；AI 面板绝不自动执行，必须由用户显式应用；支持本地工程指南词法检索与引用、确定性引用修正与复验、五领域多智能体归属。
- **阶段 8 切片补强**：领域面板构件搜索/分类筛选与领域感知拖拽（8-5）；BOM 精确网格体积/表面积、材质解析与质量属性（8-4）；TIN 地形等高线提取并持久化为 `ContourLine`（8-2-S1）。
- **门禁保持通过**：G1 25/25、G2 37/37、G3 34/34；性能预算与 8 小时内存浸泡基线不回退；发布候选分支通过完整 CI（含浏览器矩阵）。

## 新增

- **AI 多步计划与预览（P9-S1..S3）**：`/api/amir/translate` 与 `/api/amir/chat` 返回 `plan`（`steps/confidence/risk/can_apply/requires_confirmation/warnings`）；预览期校验返回稳定 issue code；`AiPlanPreview` 提供显式“应用计划/放弃”与校验失败保护。
- **本地工程指南检索（P9-S4）**：`/api/amir/*` 可附 `plan.sources[]` 本地引用（`fixtures/standards/omnim-engineering-guidance.md`，BM25 风格确定性词法检索，不联网）；`AMIR_RAG=0|false|off` 可关闭。
- **引用自动修正与复验（P9-S5）**：`selected` 单选与唯一名称引用在预览前修复并记录 `plan.repairs[]`，修复后重新校验；客户端携带当前 `selected_ids` 并展示修正记录。
- **多智能体编排（P9-S6）**：建筑/土木/工厂/机械/通用领域智能体按关键词分派，跨领域按固定顺序合并，`steps[].agent` 标注归属；单领域保持单次解析。
- **领域面板筛选与领域感知拖拽（8-5）**：构件列表按名称/分类/标签/标准/参数搜索与分类过滤，带计数、空态与清除；拖拽载荷携带领域，仅匹配当前活动领域时允许放置，不匹配给出警告且不创建对象。
- **BOM 精确算量/质量属性（8-4）**：`GET /api/objects/{id}/bom` 行新增 `volume_m3`、`surface_area_m2`、`material_id`/`material_name`、`density_kg_m3`、`mass_kg`；目录 mm 几何换算为 m；属性面板显示精确体积/质量与包围盒对比。
- **地形等高线（8-2-S1）**：新增 `POST /api/terrain/{id}/contours`（请求 `interval`、可选 `base_z`），从 `TerrainModel` TIN 按高程层提取等高线并持久化为 `ContourLine`（属性 `terrain_id`/`elevation`/`interval`/`contour_index`/`closed`/`points`/`point_count`），单步撤销/重做并默认落盘；契约见 [DATA_MODEL §6.8](../specification/DATA_MODEL.zh-CN.md)。

## 变更

- **AI 响应改为“先预览、后显式应用”**：`/api/amir/translate` 与 `/api/amir/chat` 仍返回 `commands` 与服务端校验后的 `plan`，但客户端不再自动执行；应用前会逐条提交 `POST /api/omcom` 并汇总警告。未配置 AMIR 提供方时相关端点仍返回 `501`。
- **BOM 合计语义**：`totals.total_volume_m3` 现为精确网格体积合计，原包围盒合计保留为 `totals.total_bbox_volume_m3`；`totals.total_mass_kg` 仅当所有有体积行均解析出质量时给出，否则为 `null`。
- **领域拖拽门控**：`activeDomain` 移至共享 store；仅匹配活动领域的拖拽载荷允许创建对象，`+` 按钮仍为键盘/触屏替代。
- **发布范围说明**：phase-9 纳入当前 `develop ae0b50c` 的全部交付；8-1、8-3 与 8-2 其余范围继续冻结。

## 修复

- 本周期无面向用户的缺陷修复条目。
- **测试稳定性**：命令面板/导航方案 e2e 改为等待面板可见、搜索聚焦与 localStorage 轮询；领域拖放 e2e 等待 `/api/mesh` 响应与渲染稳定后再合成拖放，降低 CI 时序抖动（仅测试路径）。

## 已知问题

- **KI-2026-01（ACR/VPAT 外部签核待办）**：phase-9 沿用 phase-8 ACR/VPAT 草稿（[ACR_VPAT_PHASE_8_DRAFT](ACR_VPAT_PHASE_8_DRAFT.zh-CN.md)），外部评审与签核仍未完成；新增 AI 计划预览由 `axe.spec.ts` 浅色/深色主题审计覆盖，领域面板与既有读屏记录沿用 phase-8 证据；按 2026-12-25 发布决定继续由 KI-2026-01 跟踪。
- **KI-2026-02（性能目标差距）**：5000 对象静止帧率 22 fps，达到 ≥20 契约下限但未达 30 目标；临时方案为使用楼层筛选降低可见对象或使用硬件 GPU。
- **KI-2026-03（阶段 8 剩余范围）**：8-1 完整 IFC/MEP 与宿主墙重剪、8-2 路线/纵断面持久对象、8-3 管件特征模板/元件序列与 P&ID 未交付；8-2-S1 等高线已交付。上述剩余范围继续按 Q7 冻结。
- **KI-2026-04（性能基线环境）**：性能基线来自 CI 软件渲染环境；硬件 GPU 复测仅覆盖帧率，参考机统一复测仍待完成。
- **AI 编译边界**：批次 9 基线不包含通用 LLM 自动重写/多轮自动纠错，也不包含向量 RAG 或外部标准抓取；未配置 `AMIR_PROVIDER`/`AMIR_API_KEY` 时相关端点返回 `501`。
- **等高线已知行为**：重复调用 `POST /api/terrain/{id}/contours` 会追加新 `ContourLine` 对象（不做幂等去重）；可用一次撤销移除该批对象；本切片仅提供 API，无专用 UI 入口。

## 兼容性

- 项目模式版本：`1`（与 phase-8 一致，无模式变更，无需迁移）。
- 服务端 API：phase-8 客户端可继续使用既有端点；BOM 行与合计字段为增量扩展（`total_volume_m3` 语义变更见升级说明）；新增 AMIR `plan`、地形等高线与领域相关行为均为增量能力。
- 浏览器矩阵：Chromium（主参考）、Firefox、WebKit 三引擎矩阵在 `release/phase-9` 工作流运行通过（见 [COMPATIBILITY §2](../specification/ui/COMPATIBILITY.zh-CN.md)）。
- 可访问性：关键路径与 AI 计划预览 axe 审计（浅/深主题）通过；正式一致性声明仍参考 [ACR/VPAT 草稿](ACR_VPAT_PHASE_8_DRAFT.zh-CN.md)（外部签核待完成）。

## 升级说明

- **无需迁移**：项目文件模式未变，旧项目可直接打开。
- **BOM 合计字段调整**：若既有集成依赖 `totals.total_volume_m3` 的旧包围盒估算，请改读 `totals.total_bbox_volume_m3`；精确体积合计保留在 `total_volume_m3`。
- **AMIR 配置与安全应用**：按需设置 `AMIR_PROVIDER`、`AMIR_API_KEY`、`AMIR_MODEL`；AI 计划必须在面板中显式确认后才会执行。需要关闭本地指南检索时设置 `AMIR_RAG=0|false|off`。
- **等高线 API 使用**：调用前确认目标是 `TerrainModel` 且 `interval` 为正数；范围内无高程层会返回空结果（200）。需要重算时可先撤销上一批或删除既有 `ContourLine`，避免重复对象累积。
- **冻结范围**：8-1、8-3 与 8-2 其余能力未随 phase-9 交付，继续按 Q7 跟踪。
