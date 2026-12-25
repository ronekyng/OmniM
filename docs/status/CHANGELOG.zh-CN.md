---
title: "变更日志（Changelog）"
status: history
last_updated: 2026-12-25
applies_to: "repo"
evidence: "audited against code 2026-10-27"
---
# 变更日志（Changelog）

本文件记录 OmniM 项目的所有重要变更。仅包含阶段性实质性摘要——这不是提交日志。

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)；本项目暂不使用语义化版本，条目按路线图批次组织。

**最后更新：2026-12-25**

## Keep a Changelog 图例

- **新增（Added）** — 新能力
- **变更（Changed）** — 对既有行为的更改
- **修复（Fixed）** — 缺陷修复 / 已解决偏差
- **未实现（已知缺口）** — 已计划但缺失的能力，为诚实起见明确列出

---

## [2026-12-25] — Phase-9 发布（批次 9 AI 编译基线与领域切片）

- **发布流程**：`release/phase-9` → `main` 以 Merge commit 合并并创建 annotated tag `phase-9`；代码基线 `develop ae0b50c`，范围包含批次 9 AI 编译基线（P9-S0..S6）与阶段 8 切片 8-5、8-4、8-2-S1；8-1、8-3 与 8-2 其余范围继续冻结；发布分支通过完整 CI（含三引擎浏览器矩阵）。
- **发布制品**：新增 [RELEASE_NOTES_PHASE_9](../process/RELEASE_NOTES_PHASE_9.zh-CN.md)、[SUPPORT_RUNBOOK_PHASE_9](../process/SUPPORT_RUNBOOK_PHASE_9.zh-CN.md)（3 个合成场景演练与 KI-2026-01..04 登记）；`RELEASE_READINESS`、`ROADMAP`、`NEXT_STAGE_PLAN` 更新 phase-9 发布记录；ACR/VPAT 沿用 phase-8 草稿，外部签核继续挂 KI-2026-01。
- **兼容性说明**：项目模式未变、无需迁移；BOM `totals.total_volume_m3` 改为精确网格体积合计，旧包围盒合计保留为 `total_bbox_volume_m3`；AI 计划必须先预览再显式应用；新增等高线端点与 `ContourLine` 持久化。

## [2026-12-25] — 8-2-S1 地形等高线提取与持久化

- **TIN 等高线内核**：`crates/model/src/civil.rs` 新增 `TinModel::contours(interval, base_z)` 与 `ContourPolyline`：按 `base_z + k×interval` 在 TIN 高程范围内提取高程层，沿三角形边线性插值、跨共享边拼接折线并区分开放链/闭合环；丢弃零长度/退化段，按首点字典序稳定排序；非法 `interval`/`base_z` 返回错误，不重三角化、不外推凸包。附平面/山丘/非法参数单测。
- **服务端端点**：新增 `POST /api/terrain/{id}/contours`（modeler），请求 `{interval, base_z?}`；响应 `{terrain_id, interval, base_z, elevations, contour_count, point_count, created}`；每条折线持久化为 `ContourLine`（对象类型 502，细导管几何 z=等高线高程），属性 `terrain_id`/`elevation`/`interval`/`contour_index`/`closed`/`points`/`point_count`；批量创建记为单步撤销/重做并默认落盘；缺失或非地形 404，非法参数 400，范围内无高程层 200 空结果；`ROUTE_TABLE` 同步，写入路径白名单登记。
- **测试与文档**：`crates/server/tests/civil.rs` 覆盖提取/属性/撤销重做/空结果/错误/落盘；DATA_MODEL §6.8、DOMAINS、ROADMAP（8-2-S1 交付、Q7）、NEXT_STAGE_PLAN、CHANGELOG 同步；8-1、8-3 与 8-2 其余范围继续冻结。

## [2026-12-24] — 8-4 精确算量/质量属性（BOM 网格体积、表面积与质量）

- **精确几何度量**：`crates/model/src/geometry.rs` 新增 `mesh_metrics`（三角扇散度定理体积 + 三角面积表面积，按顶点法线对齐面朝向；非法索引/空网格返回 None 不伪造），附单测。
- **BOM 扩展**：`GET /api/objects/{id}/bom` 行新增 `volume_m3`、`surface_area_m2`、`material_id`/`material_name`、`density_kg_m3`、`mass_kg`；目录 Component 的 mm 几何统一 ×0.001 换算（bbox 估算一并修正为 m³）；材质解析优先 `object.material_id`，否则经 `catalog_ref` 的 `default_material` 按 ID/名称解析；totals 新增 `total_bbox_volume_m3`、`total_surface_area_m2`、`total_mass_kg`（仅当所有有体积行均有质量时给值，否则 null）。
- **属性面板**：BOM 表新增“质量 kg”列并展示精确体积/质量；footer 显示精确体积/质量与包围盒估算对比；保留 `bbox_volume_m3` 兼容字段。
- **测试与文档**：`crates/model/src/geometry.rs` 度量单测；`crates/server/tests/bom.rs` 覆盖精确体积/表面积/默认材质 S355 质量、自定义材质赋值后总质量；e2e `bom.spec.ts` 更新真实构件 + 新列/合计断言；ASSEMBLY §8、ROADMAP（8-4 ✅、Q7）、NEXT_STAGE_PLAN、MODELER_HANDBOOK、CHANGELOG 同步。

## [2026-12-24] — 批次 9 收口评审与 8-5 领域面板筛选/领域感知拖拽

- **批次 9 收口评审**：新增 [PHASE_9_CLOSURE_REVIEW](PHASE_9_CLOSURE_REVIEW.zh-CN.md)（中英）记录 P9-S0..S6 交付与验证、边界与非目标、结论；定向解冻 8-5 领域面板筛选与领域感知拖拽切片。
- **领域面板筛选器（8-5）**：`DomainPanels` 内置构件列表增加搜索（名称/分类/标签/标准引用/参数名）与分类下拉（`shared/domainFilter.ts`），显示 `过滤后/总数`、无匹配空态与“清除筛选”；控件带 `aria-label` 与可见焦点。
- **领域感知拖拽（8-5）**：`activeDomain` 提升至共享 store 并由丝带开关激活/切换；领域面板拖拽载荷携带 `domain`；`ThreeViewer` 仅接受与当前活动领域一致的放置，不匹配时 warning 提示且不创建（`shared/domainDrop.ts`）；`+` 按钮仍为键盘/触屏替代。
- **测试与文档**：单测 `web/src/__tests__/domainFilters.test.ts`（筛选/分类/拖放校验）、e2e `web/e2e/domainFilters.spec.ts`（筛选/空态/清除与拖放匹配/拒绝）；IA_SHELL §3.6、ROADMAP（8-5 ✅、Q7 更新）、NEXT_STAGE_PLAN、MODELER_HANDBOOK、CHANGELOG 同步。

## [2026-12-24] — P9-S6 多智能体编排（批次 9 基线完成）

- **领域智能体路由**：`Orchestrator::detect_domains` 支持中英文关键词检测建筑/土木/工厂/机械领域（固定顺序）；0 或 1 个领域保持单次解析，多领域请求逐领域调用专用智能体。
- **作用域代理调用**：`PromptParser::parse_plan_for_agent` 在系统提示中附加 `[agent:<domain>]` 与领域指令，仅返回本领域步骤，空作用域返回 `{"steps":[]}` 并在合并时跳过；mock 供应商支持按智能体域返回确定性响应。
- **归属与合并**：`AMIR_SPEC §3.4` 定义的五智能体合并流程落地；`plan.steps[].agent` 记录 `building`/`civil`/`plant`/`mechanical`/`general`；合并后统一做冲突/排序/校验/引用修正；`AiPlanPreview` 展示本地化智能体归属。
- **测试与文档**：`orchestrator.rs` 领域检测单测、`prompt_parser.rs` 代理解析/空步骤单测、`crates/amir` 跨领域计划单测、`crates/server/tests/amir_plan.rs` 跨领域执行断言、e2e `aiPlan.spec.ts` 智能体归属；API/AMIR_SPEC/ROADMAP/NEXT_STAGE_PLAN/GETTING_STARTED/CHANGELOG 同步（批次 9 基线完成，收口评审待进行）。

## [2026-12-24] — P9-S5 引用自动修正与复验（批次 9）

- **有界确定性引用修正**：服务端在预览校验前对 AI 计划命令做引用修复（`crates/server/src/lib.rs`）：`selected` 在单选时解析为 `selected_ids[0]`；引用字段（`object_id`/`parent_id`/`source_object_id`/`new_parent_id`/`target_object_id`/`from_id`/`to_id`/`child_id`）若不匹配现有 ID 但唯一匹配对象名称（忽略大小写）则解析为对象 ID；多选或名称不唯一不改并保留 issue。
- **`plan.repairs[]` 与复验**：记录 `{step, field, from, to, reason}`（`selected_ref` / `name_match`）；修复后重新运行 Omcom Validator，`can_apply` 仍要求无 issue；同步 legacy `commands` 与修正结果。
- **客户端选择上下文与提示**：`OmniPanel`/`AiChat` 请求携带当前 `selectedIds`；`AiPlanPreview` 展示可访问的“已自动修正引用”区块（本地化原因 + step/field/from→to），仍保持显式应用确认。
- **测试与文档**：`crates/server/tests/amir_plan.rs` 覆盖选择解析、名称匹配与多选不猜测；e2e `aiPlan.spec.ts` 覆盖 UI 修正提示；AMIR_SPEC §3.5/§3.6、API 参考、ROADMAP、NEXT_STAGE_PLAN、CHANGELOG 同步（批次 9 剩余仅多智能体）。

## [2026-12-24] — Q7 冻结决定与 P9-S4 本地规范检索引用（批次 9）

- **Q7 决策落地**：阶段 8 剩余项（8-1 至 8-5）冻结至批次 9 收口评审，仅保留安全/数据丢失/回归修复例外；评审后按业务价值选切片解冻，优先评估 8-5；同步 `ROADMAP §5/§7.2/§7.3/§10` 与 `NEXT_STAGE_PLAN D1/D2`。
- **本地规范检索（P9-S4）**：新增 `fixtures/standards/omnim-engineering-guidance.md`（项目自编非规范指南，不含外部标准正文）与 `crates/amir/src/rag.rs`：进程内确定性 BM25 风格词法检索（ASCII + 中文关键词，top 3、最低分 2.0），不联网/不调用嵌入服务；命中条款按 `[ID] 标题` 注入 prompt 上下文，`AMIR_RAG=0|false|off` 可关闭。
- **引用呈现与隐私边界**：`AmirPlan.sources[]` 输出 `{id, title, source, snippet}`；`AiPlanPreview` 新增可展开“引用来源”区块并标注非强制标准正文；文本按不可信内容转义渲染；不新增遥测/日志；有 `AMIR_RAG` 环境开关说明（BUILDING/API/AMIR_SPEC §4.3 同步）。
- **测试**：`crates/amir/src/rag.rs` 单测（英文/中文关键词、无关查询空结果、排序确定、prompt 上下文）、`crates/amir` RAG 开关单测、`crates/server/tests/amir_plan.rs` 服务端引用断言、e2e `aiPlan.spec.ts` RAG 引用与不自动应用 + `axe.spec.ts` 浅/深主题审计。

## [2026-12-24] — P9-S1..S3 AI 计划预览、校验与人在回路（批次 9）

- **多步计划与预览（P9-S1）**：AMIR 解析 `{"steps":[...]}` 多步 LLM 响应，每步携带摘要、解释、置信度、风险与命令；`/api/amir/translate` 与 `/api/amir/chat` 返回 `plan`（`steps/confidence/risk/can_apply/requires_confirmation/warnings`）；mock 供应商改为最长键匹配并优先当前用户输入，新增多步/低置信度/缺失目标夹具；新增 Rust 单测与 `crates/server/tests/amir_plan.rs`。
- **预览期校验（P9-S2）**：服务端在返回前按当前项目调用 Omcom Validator，把错误映射为稳定 issue code（`not_found`、`unsupported_intent` 等）与原始消息；有 issue 时 `can_apply=false`；预览不修改模型。
- **可信应用与人在回路（P9-S3）**：新增 `web/src/shared/aiPlan.ts` 与 `AiPlanPreview`：AI 响应不再自动执行，先展示步骤/风险/置信度/校验问题/警告；“应用计划”显式确认后逐条提交 `/api/omcom` 并汇总警告，支持放弃/已应用/失败状态与中英词典；`AiChat` 同步；单测 4 例 + e2e `aiPlan.spec.ts`；AI 计划预览通过 `axe.spec.ts` 浅/深双主题审计。
- **契约与文档**：AMIR_SPEC §3.1/3.2/3.5/§3.6 与 API 参考已更新；路线图批次 9 状态同步；下一阶段主线已定批次 9 AI 编译，阶段 8 剩余项仍按 Q7 冻结。

## [2026-12-24] — Phase 8 发布收尾、发布制品与下一阶段准备（G1 25/25 · G2 37/37 · G3 34/34）

- **Phase-8 发布与仓库收尾**：`main b0bfb5f` 合并 `release/phase-8` 并创建/推送 annotated tag `phase-8`；CI 修复经 PR #4（`943b0aa`）同步到 `develop`；合并后的任务分支与远端 `release/phase-8` 已删除。
- **发布流程制品**：按 `RELEASE_CHECKLIST` 交付 [phase-8 发布说明](../process/RELEASE_NOTES_PHASE_8.zh-CN.md)（项目模式未变、无需迁移）、[支持运行手册](../process/SUPPORT_RUNBOOK_PHASE_8.zh-CN.md)（3 个合成场景演练与 KI-2026-01..04 登记）与 [ACR/VPAT 草稿](../process/ACR_VPAT_PHASE_8_DRAFT.zh-CN.md)；`RELEASE_READINESS` §6 三项制品置 ✅ 并链接，ACR/VPAT 外部签核仍待办（KI-2026-01）。
- **路线图与下一阶段准备**：`ROADMAP` 同步 7b ✅ 与 G1–G3 门禁状态，明确阶段 8 剩余项仍为 🔀 且冻结待决（Q7）；新增 [NEXT_STAGE_PLAN](NEXT_STAGE_PLAN.zh-CN.md) 提案，列出结转项、候选主线（建议批次 9 AI 编译收口，待确认）、首批候选切片与决策清单；尚未启动新代码。
- **文档清理**：从技术债账本移除已随 phase-8 关闭的条目（硬编码颜色、英文硬编码扫描、可访问性语义、未发射错误码、性能预算未进 CI、无 e2e/视觉/性能基线）。

## [2026-11-27] — G1 收口：选择手势与离场守卫（UI-INT-01 ✅ · UI-DAT-06 ✅ · G1 25/25）

- **人工读屏评审签收（UI-A11Y-05 ✅；G2 37/37 通过）**：评审人 ronekyng 于 2026-12-23 在构建 `1d14aa1`（`agent/g2-batch4`）按 10 场景人工读屏套件签收 10/10 通过、无阻塞问题；登记/评审套件/A11Y §6/看板同步，G2 门禁全部通过。

- **硬件 GPU 帧率预算复测（UI-PRF-03 ✅；G2 36/37）**：新增可选夹具 `e2e/perfHardware.spec.ts` + `playwright.hardware.config.ts`（CDP 连接 Windows Chrome 158 headless / NVIDIA RTX 3050 / D3D11 / i5-12500H）：500 对象轨道 60.2 fps（≥45）、2000 对象轨道 60.1 fps（≥30）、2000 对象静止 60.8 fps（≥30）、5000 对象静止（楼层筛选）22.0 fps（≥20 下限；未达 30 目标），最大帧 17.3ms；CI 无硬件 GPU 自动 skip。

- **8 小时内存浸泡通过（UI-PRF-05 ✅；G3 34/34）**：第四次 8h 运行（478 次 60s 采样、CDP 强制 GC）基线/峰值/最终均 35.6MB、增长 0%（预算 ≤10%），500 次 undo/redo 抖动有界；期间修复 `ViewCube3D` 每 100ms 无条件 setState 与外部文件检查每 30s 重复写状态造成的空闲期堆增长；浸泡目录/日志迁至 `/root/.cache` 持久路径。

- **读屏预检全覆盖（UI-A11Y-05 推进）**：`e2e/a11ySnapshot.spec.ts` 扩展为 10/10 手工场景的 ARIA 快照采集（首页/进入工作区/树键盘/视口描述/Describe scene 通知/属性面板/创建表单/离场守卫/保存成功失败播报/zh-CN 语言切换），输出 `/tmp/opencode/a11y-snapshots.json` 供评审对照；人工读屏签收仍待评审人执行并签字；playwright 开发服务器加 `--bypass-lock` 支持与 8h 浸泡并行。

- **G3 收口冲刺（DS-05/10、A11Y-08、CMP-01、SEC-02、PRF-08 ✅；G3 33/34）**：
  - **DS-05**：30 个 `--state-<role>-<state>` 六态令牌 + 文档矩阵 + 单测；**DS-10**：27 组件八态清单、`ui.css` 基元、契约注册表与单测。
  - **A11Y-08**：独立 polite/assertive 实时区域、事件合并与 2s 进度节流，接线创建/选择/保存成功失败；单测 + e2e。
  - **CMP-01**：`npm run test:matrix` 在 Chromium 156 / Firefox 157 / WebKit 27.2 全过 3/3，CI 增 matrix job。
  - **SEC-02**：`OMNIM_ROLE=viewer|modeler|admin` 服务端中间件强制能力矩阵（403 `OMNI-AUTH-0001`）+ 命令注册表 `requiredRole` 渲染前隐藏 + 快捷键忽略；Rust/单测/e2e。
  - **PRF-08**：基线提交、±10% 回退门禁生效（p95 达标）；修复 ThreeViewer resize 回声循环使 idle busy=0、属性面板即时框架+骨架（p95 56.2ms）；PRF-05 浸泡夹具交付并冒烟通过（8h 整轮待跑）。

- **4px 间距全量迁移（UI-DS-07 ✅）**：`styles.css` 242 处 off-grid 间距（6/10/14/18/20/28px，205 条声明）全部落到 4px 刻度（向下取整），令牌收敛为 `--space-1..6`（4/8/12/16/24/32）并重映射 74 处 `var(--sp-*)`；扫描 spacing_off_grid 242→0 且 `--baseline` 设为 0，圆角/阴影保持 0 越界。
- **i18n 键名校验收口（UI-I18N-06 ✅）**：247 个 legacy 前缀键（17 个前缀）全部机械重命名到契约 area 列表（panel/left/crumb/storey/grid/toolbar/viewer/nav/domain→shell.*，quick/layer/assy/pick→create.*，mat→lib.mat，avail→catalog.avail，feature→props.feature，catp→catalog.catp）；移除 3 个未使用键（未使用=0）；`check_i18n_keys.py` 将 area 外键名升级为硬门禁，缺失/配对/命名全 0 违规，CODE_DEVIATIONS §7.14 关闭。G3 27/34，剩余均外部/评审依赖。

- **5000 节点树虚拟化（UI-PRF-07 ✅）**：对象树改为固定 48 px 行高虚拟滚动——`.object-tree-scroll` 滚动容器 + 总高度画布只挂载可视窗口 ±24 行 overscan 的绝对定位行；展开状态提升、折叠/搜索/键盘漫游（扁平 `aria-level`）/Shift 范围选择/拖拽按可见行索引；e2e `treePerf.spec.ts` 5000 节点夹具初屏仅 38 行、滚至末行、12,000 px/s 连续 2 s 实测 60.4 fps（≥50）；a11y 用例适配扁平行语义。G3 25/34。

- **破坏性操作快照（UI-DAT-10 ✅）**：命名快照存于项目旁 `.omnim.snapshots/`（标签/时间/对象数/命令 ID）；替换式导入、>20 对象批量属性更新、特征重建失败自动快照；`GET /api/project/snapshots` 列表、`POST /api/project/snapshots/{id}/restore` 恢复并由 ReplaceProject 记录单条可撤销命令；项目设置列出快照，恢复始终先提供“另存为…”。数据完整性域 ✅ 3/3。

- **打开时依赖报告（UI-DAT-09 ✅）**：`GET /api/project/dependencies` 解析对象 `catalog_ref` 的系列与构件定义，并检查 standalone 外部系列文件；界面分组列出缺失系列/构件定义/外部文件、数量与影响对象数，「定位…」重新加载 `.omnimseries` 并重定向外部引用，「以只读继续」仅隐藏报告；全部可解析时静默；Rust 夹具测试 + e2e 全流程。数据完整性域 🔀 2/3。

- **外部修改检测与只读（UI-DAT-08 ✅）**：服务端 `FileState`（路径/mtime/哈希）与 `/api/project/file-check`；保存前冲突 409 + `OMNI-IO-0008`，save-as 重新跟踪；客户端聚焦/30s 检测 → 只读横幅（重新加载 / 另存为…）+ 保存与命令面板 Save 禁用；删除文件报 missing；Rust mtime 冲突测试 + e2e 全流程。数据完整性域 🔀 1/3。

- **带码错误四段式（UI-FBK-04 ✅）**：`notify.error(title, {code, reason, recovery, details})`，toast 渲染标题/原因/恢复提示/可展开详情（目录码 + 技术文本 + 复制详情）；接线保存/打开/新建/IFC 导入失败；目录比对 `--only errors` 全量强制（0 违规）；`e2e/errorDetails.spec.ts` 强制 500 验证四段与复制。

- **性能回退门禁机制（UI-PRF-08 🔀）**：`perf_percentiles.py` 支持读取 `web/tests/perf/baseline.json` 并在任一 p95 超 +10% 时失败；baseline 待参考机（B9）提交，缺失时明确提示 gate inactive；CI perf job 串联。

- **漏斗 / 错误事件 / 分位数（UI-TLM-02/03/04 ✅，遥测域 6/6）**：五步漏斗全部埋点 + 每会话随机 session_id（单测+e2e）；`recordError()` 目录码校验、固定六字段载荷、blocking 100%/recoverable 25%/validation 0% 采样、correlation_id 同写本地日志，已接线保存/打开/导入失败与掉线；perf 夹具追加带维度样本、`perf_percentiles.py` 聚合 p50/p95、CI perf job 五次重复 + 制品上传。

- **RTL 结构就绪收口（UI-I18N-07 ✅）**：方向性图标（撤销/重做/导入/导出/左右箭头）带 `data-dir="ltr"` 钩子，`[dir='rtl']` 下自动镜像；状态栏坐标/帧率等数字读数用 `.num`（`direction: ltr; unicode-bidi: isolate; tabular-nums`）；`--rtl` 扫描同时强制两类钩子存在；`e2e/rtlReadiness.spec.ts` 在 `dir=rtl` 下验证。G3 仅余 2 🔀。

- **伪本地化通过 + 硬编码清零（UI-I18N-05 ✅）**：清扫 112 处可访问名/占位符字面量（en 默认不变、zh 全量翻译）、壳层 JSX 文案（仅语言自命名豁免）、23 条命令标题 + 5 作用域（`titleKey`/`scopeKey`）与全部 toast/confirm 文案；伪语言 e2e 断言无英文残留/无溢出并截图；词典 899 键、键校验 0 越界。

- **遥测同意与版本化事件字典（UI-SEC-05 ✅ / UI-TLM-01 ✅）**：`shared/telemetry.ts` 事件白名单（12 基线事件、schema_version=1、类型化属性），默认关闭、显式可撤销同意、拒绝清空缓冲、计数分桶、路径/长文本/未授权属性一律丢弃；本地仅缓冲、无收集端、无外发请求；设置常规页平实语言说明；单测读取 TELEMETRY §2 文档做字典比对 + PII 审计 6 例；e2e 同意门与载荷审计；已埋点 app.start/project.create/open/save/theme/locale/diagnostics.export。安全域 🔀 4/5、遥测与支持 🔀 3/6。

- **伪本地化诊断（UI-I18N-05 🔀）**：`Locale` 增 `pseudo`（仅存储进入，`<html lang="en-XA">`），`pseudoize()` 加 ⟦⟧+重音并保留 `{placeholder}`；`e2e/pseudoLocale.spec.ts` 设置对话框全伪化/无泄漏/无溢出 + 截图；暴露残余硬编码：命令标题 23 条、可访问名/占位符 61 处（待清扫批次）。

- **DPI 与缩放截图矩阵（UI-CMP-03 ✅）**：`e2e/dpiMatrix.spec.ts` 四档 DPI + 三视口 + 两档缩放代理（80%/200%），断言无横向溢出/标题栏零裁剪/停靠不重叠/画布跟随宿主/DPR 匹配，逐格截图归档；兼容性域 🔀 4/6。

- **3D 鼠标明确不支持（UI-CMP-04 ✅）**：ADR-0013 决策记录；关于对话框始终声明策略，WebHID/WebUSB 已授予且识别 3Dconnexion 厂商时追加「检测到但不支持」；`inputDevices.ts` 尽力而为检测（单测 4 例）；兼容性域 🔀 3/6。

- **RTL 逻辑属性（UI-I18N-07 🔀）**：`--rtl` 扫描（度量入 baseline）报告物理布局属性 64→0（margin/padding/border 左右侧、left/right 定位、text-align 全部逻辑化）；余方向性图标 `data-dir` 钩子与数字 bidi 隔离（RTL 非本轮交付）。

- **高对比语义映射（UI-DS-11 ✅）**：契约 §3.4 的 `data-theme="hc"` 属性对齐（持久化值仍为 `high-contrast`，`themeAttribute()` 统一映射）；§3.4 增令牌映射表（黑底/白字/#808080 边框/#4fc3f7 强调/无阴影/双色焦点环）；对比度审计复用 `highContrast.spec` + `theme.spec` 三主题 CRITICAL 对。

- **离线/弱网降级（UI-CMP-06 ✅）与路径穿越测试（UI-SEC-03 ✅）**：联通性监视（启动探测失败→阻断面+重试；掉线→常驻横幅、保存/另存为与命令面板 Save 禁用、1→2→4→8→15→30 s 退避重试；恢复播报）；无离线队列；`e2e/offline.spec.ts`。路径穿越测试补强多级 `..` 与根内符号链接指向根外（unix），既有 canonicalize 防护全数 400 拒绝。

- **CSP 与客户端加固（UI-SEC-04 ✅）**：axum 全响应安全头（契约 CSP、nosniff、no-referrer）；`--hardening` 扫描硬门禁（dangerouslySetInnerHTML 仅限先转义 `&<>` 的控制台高亮、`javascript:` URL 0、post-install 0），对象 URL 3/3 配对报告；CI 增 `npm audit --omit=dev --audit-level=high`，`npm audit fix` 修复 6 个 high（vite/react-router 等 patch 级）后 0 漏洞；`e2e/securityHeaders.spec.ts` 断言响应头。安全域 🔀 2/5。

- **`?` 上下文帮助（UI-TLM-06 ✅）**：左/右停靠、底面板、视口、标题栏加 `data-help` 标记，聚焦时按 `?` 经 `role=status` 播报区域说明（`help.context.*`）；命令面板内 `?` 解释聚焦命令，禁用命令给出原因（撤销/重做/删除/全选），可用命令播报「命令名（作用域）」；输入框内 `?` 不劫持；`e2e/contextHelp.spec.ts` 3 用例；TLM-06 收口 ✅，遥测与支持 2/6。

- **仅限本机声明（UI-SEC-01 ✅）与帮助/关于（UI-TLM-06 🔀）**：服务端 `/api/system`（host/port/loopback/auth/data_dir）与 `/api/changelog`（编译期内嵌 CHANGELOG）；首次启动安全横幅（可关闭并持久），非回环绑定时常驻警告；新设置/关于对话框（标题栏信息按钮 + 命令面板）含安全页（绑定/鉴权/数据目录 + 复制诊断摘要 + 导出）与关于页（版本/构建/服务版本/GPU/许可/发布说明），通用页含主题与语言；`e2e/securityNotice.spec.ts` 4 用例。SEC-01 ✅；TLM-06 🔀（余 `?` 上下文帮助）。

- **诊断包导出（UI-FBK-10 + UI-TLM-05 ✅）**：命令面板 Help 组与 F1 帮助对话框触发，零依赖 STORE 写入器生成 `omnim-diagnostics.zip`（manifest/logs/commands/environment 四文件）；manifest 含应用版本/构建哈希/服务版本/路由表哈希/项目名+单位制；日志 500 行环形缓冲并做 `<root>/…` 路径脱敏；commands 记录最近 100 条注册表执行（id/时间/结果）；environment 含 UA/GPU 能力/语言/主题；不含几何/对象名、不上传。服务端新增 `/api/diagnostics` 与 `ROUTE_TABLE` 同步单测；`e2e/diagnostics.spec.ts` + `diagnostics.test.ts` 覆盖格式与隐私边界。

- **高对比主题（UI-A11Y-07 ✅）**：`data-theme="high-contrast"` 令牌块（黑底白字/饱和强调/边框 ≥3:1/无阴影/1.5px 图标），2px 白焦点环 + 1px 黑内环；主题按钮 dark→light→high-contrast 循环；`prefers-contrast: more` 无显式选择时自动应用；按钮填充新增 `--button-fill*` 令牌保证高对比下文字 ≥4.5:1；`e2e/highContrast.spec.ts` 页内 WCAG 对比度审计，`theme.spec` 三主题 CRITICAL 对校验；登记 ✅，可访问性域 🔀 6/8。

- **DS-07 样式扫描（UI-DS-07 🔀）**：`check_ui_contracts.py --spacing` 生效——圆角越界清零、原生阴影 0、间距越界量化为 242 处（2px 子网格，4px 全量迁移待视觉批次）；`styles.css` 同步收敛 3/5/7/9px 奇数间距与 3/5/10/12px 圆角；新度量纳入 `--baseline` 防回退。

- **WebGL2 检测与阻断（UI-CMP-02 ✅）**：`gpuCapabilities.ts` 首个场景构建前检测 + 会话缓存；WebGL2 缺失渲染阻断面（必需能力/GPU 串/诊断 JSON/导出下载，绝不静默降级 2D）；EXT_color_buffer_float 缺失→NoToneMapping、MAX_TEXTURE_SIZE<4096→阴影 1024、软件渲染器每会话提示一次；`e2e/webgl2Block.spec.ts` 强制失败 + 对照，`gpuCapabilities.test.ts` 5 用例；登记 ✅，RELEASE_READINESS 兼容性域 🔀 1/6。

- **i18n 键校验（UI-I18N-06 推进）**：`scripts/check_i18n_keys.py` 落地并接入 `test-all.sh`——缺失键/zh-en 配对硬门禁（0 违规，复数类别按语言豁免、tPlural 基键豁免），未使用键逐版本报告（3 个）、重复值报告（51 组）；legacy 键前缀偏差登记 CODE_DEVIATIONS §7.14；I18N_L10N §7 中英注记。

- **减弱动效支持（UI-A11Y-06 ✅，G3 首个完成项）**：`styles.css` 全局 reduce 块停用 pulse/skeleton-shimmer/aichat-bounce/progress-sweep 与 toast 滑入，静态样式保持可感知；视图立方本无缓动，≤100 ms 不透明度过渡保留；`e2e/reducedMotion.spec.ts` reduce+对照组媒体模拟验证；登记 ✅，RELEASE_READINESS 完备度层级 🔀 1/6、可访问性域 🔀 5/8。

- **右键手势修复（INT §2）**：画布 `contextmenu` 一律阻止 + `pointerdown` 右键 `preventDefault`，浏览器菜单/返回手势不再劫持视口；右键拖拽在 `current` 制=轨道旋转、`contract` 制=平移完整生效，面积测量右键收尾保留；`e2e/navScheme.spec.ts` 增右键拖拽像素差异 + `defaultPrevented` 断言（两制）。

- **命令面板方法学修正 + 重渲路径清理（PRF-02 推进）**：`e2e/perf.spec.ts` 改为长任务沉降 + keydown→portal 页内计时后，命令面板打开实测 **7–8 ms**（≤120 ms ✓）；旧 634–836 ms 系夹具伪影（把前一交互网格构建长任务尾流与 Playwright 协议开销计入面板延迟）。代码侧：`App` 全量 store 订阅改逐片选择器（指针移动 `cursorWorld` 写入不再全量重渲工作区）、面板开关下沉独立 `paletteStore`（Ctrl/Cmd+K 零工作区重渲）、perf 报告双对象拼接修复；PRF-01/02 登记 📅→🔀。

- **读屏评审套件（UI-A11Y-05 推进）**：视口文本替代补齐楼层与词典化（`a11y.viewport.*`，含对象数/相机/楼层），新增命令面板 **Describe scene** 经 `role=status` 播报场景摘要；`docs/guides/A11Y_MANUAL_REVIEW(.zh-CN).md` 交付 10 场景人工清单与签收标准；`e2e/a11ySnapshot.spec.ts` 生成 `/tmp/opencode/a11y-snapshots.json` 供评审对照；`a11y.spec` 增视口楼层断言。机器侧 axe 0 严重违规，A11Y-05 状态 📅→🔀（待评审签字）。

### 新增（Added）
- **七种选择手势（UI-INT-01 ✅）**：树 Shift+单击范围选择（新增锚点，避免焦点抢跑）+ `Ctrl/Cmd+A` 全选当前树中可见对象；视口框选对齐契约——普通拖空白=替换选择（契约导航制左键本为惰性），`Ctrl/Cmd+`拖=追加命中；空白单击清空、Esc 取消；`e2e/gestures.spec.ts` 树/视口两组 + 两墙夹具（`/api/genrule`）。
- **三选一离场守卫（UI-DAT-06 ✅）**：`LeaveGuardDialog`（保存并离开 / 丢弃 / 取消），列项目名与上次保存时间；`Esc`=取消、`Enter`=保存（表单提交即安全默认）；标题栏返回与命令面板导航共用同一守卫（`App.requestNavigate`）；`beforeunload` 仍仅在 dirty 注册；`e2e/data.spec.ts` 增 Save/Enter/Esc 路径。

### 变更（Changed）
- 门禁看板：**G1 25/25 ✅ 通过**（原 23✅/2🔀）；`INTERACTION §3`/`DATA_INTEGRITY §3.3` 中英落交付注记。

## [2026-11-10] — I18N-01 全量外置收口（UI-I18N-01 ✅ · CJK 988→51）

### 变更（Changed）
- **性能两项真优化（UI-PRF-01..04）**：定位 ~3.5 s 重挂载阻塞根因为 SwiftShader 首帧渲染（PCFSoft 阴贴 + PMREM 环境 + 常驻 rAF 渲染循环）；`ThreeViewer` 软光栅检测降级（关阴影/ENV）+ 按需渲染（相机移动/场景变异/交互工具才出帧，变异点 `invalidate()`）；夹具加 reopen 测量、修 workspace_mount 时基 bug、空闲探针（恒 1 的墙钟累加）换 Long Tasks——实测打开/再打开 0.5–0.64 s（预算 3 s ✓）、命令面板 0.63–0.84 s（预算 0.12 s ✗ 剩参考机 p95）、空闲主线程 0；PERFORMANCE 中英契约注记与登记表已更新。
- **UI-I18N-01 ✅**：全部 UI 字符串经 `t()`/词典。本收口批清掉最后的高频面：`LibraryManagerPage` 全量、`SeriesManagerPage` 全量、`CreatePanel` 余量、`AddFeatureDialog`（14 参数字段）、`ComponentEditorPage`（role keys/失败 toast/约束名）、`EditorToolbar`、`AssemblyPanel` 余量、`AvailableComponentsPanel`、`FeaturePanel`、`GridPanel` 全量、`MaterialBrowser` 全量、`DomainPanels`/`CatalogParams`/`MainToolbar`/`ThreeViewer`、决策树选点提示全集（`pick.*`）、`validateForm` 校验串（`create.err.*`）、`catalog.ts` 键化（`DOMAIN_GROUPS` labelKey/labelKeys → `nav.group.*`/`nav.type.*`；`objectTypeLabelKey` + 内核 `hasMessage`）、`MATERIAL_CATEGORY_KEYS`（`mat.cat.*`）、面板注册 `titleKey` 化。CJK 机器扫描残余 **51 段**＝层模板/材料默认名 50 段（契约 I18N §1 模型数据）+ 语言自命名 1 段（§3"中文"）。
- 词典 `create.*/layer.*/mat.*/lib.*/series.*/assay/toolbar.*/catp.*/viewer.*/avail.*/feature.*/grid.*/pick.*/library.*/create.err.*` 等新增 ~260 键；zh/en 同键由单测覆盖；多 spec 强制 zh-CN 锁定。
- 门禁看板更新：**G2 32/37**（I18N-01 🔀→✅）；债务台账"未外置 UI 字符串（31 文件）"移除，改为"硬编码英文 JSX 尚未扫描"（📅 后续）。

## [2026-11-04] — G2 收口批次 II（SHL-09/11 · FBK-03 · DAT · DS · INT · CMP-05 · PRF-06 · I18N）

### 新增（Added）
- **单一快捷键注册表（UI-INT-03 ✅）**：`app/commands.ts` `buildWorkspaceCommands` 为命令数组唯一产地；新 `global_keydown` 门禁收敛 window 监听 allow-list；组件编辑器页面键改宿主容器监听。
- **可配置视口导航（UI-INT-12 ✅）**：注册表命令 `view.nav` 切换 current/contract 两制（contract：left 置空=纯选择、中键轨道、右键平移），`omnim.nav` 持久化 + `applyNavScheme`；Shift+中键映射与契约默认化仍登记 CODE_DEVIATIONS §7。
- **项目元信息与自动保存语义（UI-DAT-04/05/07 ✅）**：`GET/PUT /api/project/meta`（重命名文件事务）；标题栏「项目设置」；每次 mutation 即持久化、盘失败不阻塞、零丢失重开断言（`project_meta.rs`/`e2e/meta.spec.ts`）。
- **i18n 内核与语言切换（I18N-02/03/04 ✅，I18N-01 🔀）**：`shared/i18n.ts` + `i18n/{zh-CN,en-US}.ts`，标题栏切换器即时/持久化/`<html lang>` 同步；状态栏/保存状态文案外置；`e2e/language.spec.ts`。
- **单位后缀全覆盖（UI-INT-10 ✅）**：CreatePanel 全部数值输入带 `.field-unit`（m/mm 分层：标高/离地/偏移/断面/基本体/线构件坐标），目录参数回显 `{value} {unit}`；`e2e/units.spec.ts`。
- **1280×720 走查（UI-CMP-05 ✅）**：`e2e/narrow.spec` CMP-05 段（全布局可用、无折叠/阻断提示）。
- **上下文菜单键盘唤起确证（UI-INT-05 ✅）**：Shift+F10 菜单 + menu/menuitem 角色、Esc 关闭（`e2e/a11y.spec` 既有断言），契约 §6 落注记。
- **视口令牌对（UI-DS-12 ✅）**：`--viewport-label-*` 深浅双主题完整定义；`theme.spec` 无重载切换/AA 对比度；契约 §10 落注记。
- **令牌门禁确认（UI-DS-01 ✅）**：`--tokens` colors/colors_func=0（既有门禁即证据）。
- **单一排版刻度与等宽数字（UI-DS-06 ✅）**：styles.css 全部 font-size 走 `--fs-*`（新增 subtitle/title/display 步），新门禁 `font_size_raw`=0；body 全局 `tabular-nums`。
- **双击语义收口（UI-INT-11 ✅）**：分离条双击=复位宽度；INTERACTION §7.4 上下文表与现状对齐（树行=就地重命名）。
- **窄带折叠（UI-SHL-11 ✅）**：1024–1279 px 两侧停靠折叠 44 px 图标条（左图标重开抽屉、右侧面板抽屉、≥1280 自动还原、<1024 阻断提示优先）；`e2e/narrow.spec.ts`。
- **浮动面板拖拽/缩放/位置持久化（UI-SHL-09 ✅）**：浮窗拖动手柄与右下角缩放；`clampFloating` 夹紧（32 px 边距 / 260×180 最小）；`omnim.layout.v1.floating[]` 按面板 id 持久化，重载恢复；`e2e/floating.spec.ts`。
- **导入 >1 s 进度与取消（UI-FBK-03 ✅）**：导入 IFC 显示不定进度（role=progressbar）与已耗时；取消经 AbortController 中断请求；服务端取消端点登记 backlog；`e2e/importProgress.spec.ts`。

## [2026-11-03] — Phase 8-1/2/3/4 与 8-5 首片：领域交付批次

### 新增（Added）
- **i18n 内核与语言切换（G2 · I18N-02/03/04 ✅）**：`shared/i18n.ts`（`t()`/`tPlural()`/`useI18n()`，检测顺序 存储选择 → navigator 交集 → zh-CN；缺失键 en-US 回退；`Intl.PluralRules` 复数；坐标/分组计数/短日期/时间制/角度格式函数），`i18n/{zh-CN,en-US}.ts` 双词典，标题栏语言切换器即时生效不重载、`omnim.locale` 持久化、`<html lang>` 同步；单测 19 例 + `e2e/language.spec.ts`。TitleBar/离开确认/另存对话框首批外置（I18N-01 🔀）。
- **领域面板内容（8-5 首片）**：丝带领域开关同时打开右栏对应领域面板（机械=运动副列表：按选中对象查询 `?object_id`；建筑=门窗表：分组计数 + 刷新）；未选中/空数据有明确空态，加载失败有重试。面板沿用 PanelRegistration/令牌样式，不经新字面量。
- **门窗面板变体**：door/window 请求 `leaf_count`（门 1–2/窗 1–4，多扇间加中梃）、`with_sill`（窗台外挑板）与 `with_lintel`（过梁）；对象记录 frame 变体属性。
- **门窗表**：`GET /api/schedules/openings?root_id=` 对容器子树（或全项目）按 (类型, 洞口尺寸[mm], 框变体) 分组计数。
- **地形 TIN 拟合**：`genrule: terrain` 由 ≥3 个测点 Bowyer–Watson 三角网入库（`ObjectType::TerrainModel`，TIN 网面 + survey_points/统计属性）；重复 XY 取首个标高，共线测点拒绝。
- **标高查询与土方**：`GET /api/terrain/{id}/elevation?x=&y=` 重心插值（出凸包 404）；`POST /api/earthwork`（内联测点或地形对象 + design_z/cell）格网 cut/fill/net 积分，凸包外格元计数不外推。
- **桥/隧全线对齐**：新增 `genrule: bridge`（叠合桥面板，授权 bridge × linear）与 `genrule: tunnel`（环形衬砌管沿全折线扫掠，复用路径管线内核），修"桥/隧只用首末点"。
- **分支管道**：pipe 支持 `branch_of`/`branch_point`/`target`——branch_point 吸附宿主管道路由（容差 0.1 m），创建三通管件 + 路由支管（Pipe-Path 实例化），单步撤销。
- **运动副**：`/api/joints`（revolute/prismatic/fixed/spherical）——轴归一化、限位成对校验（弧度/米）、无序端点对同种类去重；删除端点对象级联移除触点运动副，单步撤销还原对象+运动副。
- **BOM/工程量端点**：`GET /api/objects/{id}/bom` 返回容器**全部子孙**行（kind=component/part/proxy、目录来源、包围盒体积 m³）与 `totals`；叶子返回自身；未知 id 404。属性面板选中装配容器时渲染该表（含"合计（包围盒估算）"）。
- **树行 grid 布局修复**：嵌套子树曾是 flex 兄弟项把行内标签挤到 0 宽（点击装配行会误选子行）；改为 grid。

### 新增（Added）
- **地形 TIN 拟合**：`genrule: terrain` 由 ≥3 个测点 Bowyer–Watson 三角网入库（`ObjectType::TerrainModel`，TIN 网面 + survey_points/统计属性）；重复 XY 取首个标高，共线测点拒绝。
- **标高查询与土方**：`GET /api/terrain/{id}/elevation?x=&y=` 重心插值（出凸包 404）；`POST /api/earthwork`（内联测点或地形对象 + design_z/cell）格网 cut/fill/net 积分，凸包外格元计数不外推。
- **桥/隧全线对齐**：新增 `genrule: bridge`（叠合桥面板，授权 bridge × linear）与 `genrule: tunnel`（环形衬砌管沿全折线扫掠，复用路径管线内核），修"桥/隧只用首末点"。
- **分支管道**：pipe 支持 `branch_of`/`branch_point`/`target`——branch_point 吸附宿主管道路由（容差 0.1 m），创建三通管件 + 路由支管（Pipe-Path 实例化），单步撤销。
- **运动副**：`/api/joints`（revolute/prismatic/fixed/spherical）——轴归一化、限位成对校验（弧度/米）、无序端点对同种类去重；删除端点对象级联移除触点运动副，单步撤销还原对象+运动副。
- **BOM/工程量端点**：`GET /api/objects/{id}/bom` 返回容器**全部子孙**行（kind=component/part/proxy、目录来源、包围盒体积 m³）与 `totals`；叶子返回自身；未知 id 404。属性面板选中装配容器时渲染该表（含"合计（包围盒估算）"）。
- **树行 grid 布局修复**：嵌套子树曾是 flex 兄弟项把行内标签挤到 0 宽（点击装配行会误选子行）；改为 grid。

## [2026-11-02] — G2 设计系统 / 无障碍切片

### 新增（Added）
- **语义令牌与双主题**：`globals.css` 成为唯一令牌源，补齐 surface/border/text/accent/status/button/syntax/viewport 语义层；浅色主题完整覆盖，`theme.spec.ts` 断言无重载切换、持久化与双主题 AA 对比度。
- **z-index 分层**：按 §7 定义 `--z-*` 刻度，组件样式零魔数；新增 `zindex` 契约检查。
- **单一图标集**：标题栏、树、标签、库/系列管理、草图特征与领域快捷创建改用 16×16 单色 SVG，emoji/图形字符图标清零。
- **对话框与焦点契约**：`useDialogFocus` 统一焦点陷阱、背景 inert、Esc 与焦点归还；确认框默认焦点落在 Cancel。
- **破坏性确认影响**：删除前统计容器子对象（按类型）、说明非容器子对象提升与可撤销；对象树右键删除接入同一确认。
- **ARIA 与键盘**：对象树 `tree/treeitem` + roving Tab/方向键/Enter/Home/End；标签 `tablist/tab/tabpanel`；工具栏、菜单、属性表、Toast、视口语义；`F6` 区域循环、路由 h1 与错误兜底焦点。
- **axe 审计**：首启、打开、创建、选中、保存失败与错误兜底纳入 `axe.spec.ts`，当前 0 violations；`npm run test:a11y` 可单独执行。
- **撤销/重做回归**：补 60 步深度、200 步上限、redo 回放与网格更新端点测试，历史上限内外的行为均有断言。
- **命令面**：`Ctrl/Cmd+K` 命令面板（过滤、方向键、Enter 执行）、`F1` 快捷键帮助、全局撤销/重做快捷键；新增纯键盘 J1（创建楼层并保存）走查。
- **就地重命名**：树行 F2/双击进入输入态，Enter/失焦提交、Esc 取消；属性表 ↑↓/Home/End 行导航。

### 修复（Fixed）
- **令牌重复与构建失败**：删除 `styles.css` 重复 `:root`；修复 toast 容器悬空 `max-width` 导致的 `vite build` 失败。
- **样例项目 409**：项目首页在列表未就绪或存在孤立同名文件时会撞 slug；现等待列表加载、同时按显示名与文件 slug 去重，并在 409 时后缀重试。
- **树键盘双跳**：嵌套 `treeitem` 的 keydown 冒泡会让一次方向键触发多级移动，现仅事件源行响应。

## [2026-10-30] — 创建显示与朝向修复

### 修复（Fixed）
- **新建墙体/楼板/屋顶/楼层不可见**：PathSweep/genrule 产出的域对象几何本来是**米**，但带 `catalog_ref` 的对象在 `/api/mesh` 被统一按毫米缩放 0.001，导致 5 m 墙只剩 5 mm。现在只对真正的目录 `Component` 实例（模板几何以毫米编写）缩放；域对象按米直接显示。
- **梁/管/风管创建后竖直**：目录模板沿局部 +Z 挤出，旧逻辑只发送绕 Z 的偏航，无法把长度轴放倒到拾取线段。`InstantiateCatalogOperation` 新增可选 `rotation` 四元数（`position` 平移前应用），界面按“局部 +Z → 拾取方向”生成并让构件从起点延伸；同时移除目录线性构件创建后的重复中点平移。

## [2026-10-30] — 装配容器与子件

### 新增（Added）
- **`POST /api/assemblies`**：创建 `Assembly` **容器**，直接子件是普通对象——目录 `Component`（`catalog_ref`、特征树几何、参数 mm、位姿 m）或基本体 `Part`（box/cylinder/sphere/cone，位姿烘焙）。创建是一条 `Command::CreateBatch`（含实例化草图），**单步撤销**。
- **整树删除**：`DELETE /api/objects/{id}?cascade_children=true`（容器默认）删除全部后代，并把子树快照进 `DeleteCascade.deleted_children`；一次撤销恢复整棵子树。
- **级联变换**：`PUT /api/objects/{容器}/transform` 把矩阵作用到每个直接子件，并记录一条分组撤销条目（`Command::Batch`）。
- 新 OMCOM 面：`ASSEMBLY_CREATE`（130）+ `CreateAssemblyOperation`、`DELETE_OBJECT_SUBTREE`（131）；AssemblyPanel 支持目录构件（可编辑参数）与基本体 + 位姿输入。

### 变更（Changed）
- `Assembly` 对象现在是**结构容器**（自身无几何），不再是不可拆的合并网格。旧 `POST /api/genrule` 的 `type: "assembly"` 路径保留，供脚本与复用 `AssemblyGen` 的内建设备类型（`Stair`、`AHU`、`Chiller`、`Transformer`、`Reactor`）。
- 路由表：87 条唯一路径 / 88 次注册。

### 未实现（已知缺口）
- 逐子件 live placement（位姿已烘焙）、BOM/工程量端点、运动副与嵌套装配——登记于 [ROADMAP](ROADMAP.zh-CN.md) 与 [ASSEMBLY](../specification/ASSEMBLY.zh-CN.md) 契约。

## [2026-10-30] — 审计整改周期（代码 / 文档 / UI-UX）

### 修复（Fixed）
- **model P0/P1**：`remove_containment` 从 Vec 删除并重建双索引；钢筋笼箍筋 z 沿构件长度分布；`resolve_param` 修正运算优先级（`1+2*3 = 7`）；`set_parent` 原子化并加环防护；`CatalogStore.by_category` 反序列化即重建；对象删除级联清理（子对象提升、关系/lifecycle/breakdown 引用剥离）并支持一步撤销（`DeleteCascade`）；创建时 `ifc_class`/`tags` 直写补记 `ModifyObject`。
- **假成功（omcom/amir）**：未知草图约束码与越界索引改为报错回滚；阵列实例上限 1 万；AMIR `amir-undo`/`amir-redo` 哨兵转调真实 `Executor::undo/redo`；草图求解失败不再回写坐标；近似 Boolean/Chamfer/Fillet 通过新增的 `ExecutionResult.warnings` 字段显式告警（控制台与 AI 面板已消费）。
- **IFC**：语句切分改为字符串字面量感知的状态机（名称含 `;` 不再截断），修复 `''` 转义；`parse_value`/`convert_ifc_item`/放置链加递归深度上限。
- **server**：无认证 API 默认绑回环（`OMNIM_HOST` 显式发布）；导入端点收敛到允许根目录（含 `/api/omcom` 的 `LoadSeries`，拒绝 traversal 与 symlink 逃逸）；导出产物移至 `~/.omnim/exports` 带纳秒后缀；100 MB body 上限只挂 IFC 导入；自动保存失败在响应中给出 `persist_failed`。
- **web**：`api.ts` 全部 31 个方法统一走 `request`/`requestVoid`（非 2xx 抛出）并附契约测试；17 处 `.catch(() => {})` 改为可见告警；Assembly/LayerEditor/目录面板补单位标注；"Unsaved changes" 假警报改为 "Auto-saved server-side · Ctrl+S to snapshot"；轴网跨度改语义开关；默认命名弃时间戳改 `<prefix>-<nnn>`；约束工具栏补 title/aria；草图画布改用主壳石墨配色。

### 变更（Changed）
- CI：`clippy --all-targets`（失败可见）与 web typecheck 步骤；`check_write_paths.py` 扫描不足 20 个 handler 时拒绝通过。
- 实测：Rust 测试 467（原 454）、web 测试 100（原 94）、`--all-targets` 下 clippy 0 error（原为编译失败）、`check_docs.py --strict-parity` 全绿且无永久豁免。

### 未实现（已知缺口）
- G2/G3 前端项：完整 token 迁移（712 处硬编码颜色）、i18n、A11Y、编辑器视觉统一、图标体系重做。
- 审计进度小节中登记的结构性债务：server 认证中间件/`TimeoutLayer`、persist 移出写锁、omcom 拆文件 + executor Result 化、真 CSG 内核、`App.tsx` selector 粒度、react-query hooks 启用或移除、clippy 警告基线收紧。

## [2026-10-30] — 工作区壳层重排（P9-S3）

### 变更（Changed）
- **工具条改为真正的 ribbon 行**：移除居中浮动的胶囊；命令条横跨工作区，按 创建/修改/历史/交换/编辑器/专业 分组并加分隔符，标签不再被压成竖排，仅在需要时横向滚动。
- **左栏标签页**：Objects 与 Grids 分页（对象数徽标），不再上下硬堆；删除多余的 "OmniM Editor" 标题，对象树获得完整高度。
- **轴网编辑器**：拥挤的行内表单改为带标签的 轴号/方向/坐标/起点/终点 字段，操作按钮整行，轴线列表独立滚动。
- **视口控件**：视图工具收成 42 px 边缘窄栏；楼层选择移到视口左上；快捷键提示改为右下方紧凑条。
- **标题栏**：面包屑去掉重复项目名，clean 状态隐藏保存文案，Save/Save-as/Reset 分组；默认工具改为无，不再一直显示 Transform。
- **底部停靠**：折叠的 Console/AI 标签贴在视口边缘，不再留空条。
- **收尾**：轴网表单紧跟列表，不再被顶到底部；快捷键提示改为紧凑条，完整列表放在 tooltip；Component 按钮固定最小宽度，组间距加大。

### 未实现（已知缺口）
- 本次重排没有视觉/e2e 回归测试；在补齐截图与 e2e 证据前，相关需求仍保持“部分”。

## [2026-10-29] — G1 项目首页（P9-S2）

### 新增（Added）
- **`/projects` 首页**：新建项目名、示例项目、当前会话卡片、最近/可用项目表（大小、修改时间、文件缺失徽标）。最近记录保存在 `localStorage`（`omnim.recent.projects.v1`，最多 10 条），绝不写入项目文件。
- **项目会话 API**：`GET /api/projects`（根目录下现有 `.omnim` 的名称/大小/修改时间）、`GET /api/projects/current`（`open` 仅在服务会话内有效）、`POST /api/projects/new`（唯一 slug、可选示例内容、写盘、清空撤销）、`POST /api/projects/open`（加载、切换保存目标、清空撤销）。
- **示例项目**：两个楼层（0 / 3.9 m）与四条轴网（A/B、1/2），不含几何，打开即用。
- **工作区门禁**：服务重启后工作区重定向到 `/projects`，直到用户新建/打开项目；标题栏项目名也可返回首页（脏状态先确认）。
- **允许根目录**：相对路径在 `OMNIM_PROJECTS_DIR`（默认 `~/.omnim/projects`，或当前项目父目录）下解析；open 与 save-as 对 `..`、根外绝对路径、非 `.omnim` 与符号链接逃逸返回 `400`（`UI-SEC-03`）。

### 变更（Changed）
- 路由：86 条唯一路径 / 87 次注册（新增 4 个项目会话端点）。
- 前端测试：9 个文件 / 94 例；Rust 454。
- 默认项目文件从服务工作目录迁移到项目根目录。

### 未实现（已知缺口）
- 项目元数据编辑（`UI-DAT-07`）、依赖报告（`UI-DAT-09`）、自动保存/恢复（`UI-DAT-04/05`）、缺失文件“定位”、应用内导航拦截与主题/加载态。

## [2026-10-29] — G1 Alpha 外壳与可靠性（P9-S1）

### 新增（Added）
- **停靠式工作区外壳**：属性面板默认右停靠（260–600 px），宽度与停靠模式持久化到 `localStorage` 的 `omnim.layout.v1`；**重置布局**恢复契约默认值。低于 1024 px 显示阻塞提示。
- **标题栏与状态栏**：项目名 + 脏标记、面包屑（`项目 / 工作区 / 工具`）、显式 **保存** / **另存为**；只读状态栏显示光标坐标、选择、单位与保存状态（FPS 仅开发者模式）。
- **错误隔离**：应用级、工作区级与面板级 `ErrorBoundary`；单个面板崩溃时外壳仍可用并提供重试。
- **共享弹窗与通知层**：`ConfirmDialog`（Esc 取消、Enter 确认）替换全部原生弹窗；`notify` 供非 Hook 模块发类型化提示。错误提示改为常驻直到手动关闭。
- **显式保存状态机**：`saveState.ts`（clean/dirty/saving/failed、最近保存时间）、`Ctrl/Cmd+S`、脏状态下 `beforeunload` 拦截，以及 `POST /api/project/save-as`（校验 `.omnim` 并切换会话保存目标）。
- **自动命名**：`naming.ts` 实现 `Type-nnn`、最低空号复用与重名后缀，接入创建、快速创建、子对象、复制与拖入实例化。

### 变更（Changed）
- 路由：82 条唯一路径 / 83 次注册（新增 `/api/project/save-as`）。
- 前端测试：8 个文件 / 91 例；Rust 450。UI 契约扫描：原生弹窗 0。

### 修复（Fixed）
- 消除 `test_find_and_rebuild_catalog_instances` 偶发失败的并行竞态：可能重播全局 `LIBRARY` 的测试统一经 `LIBRARY_TEST_LOCK` 串行。

### 未实现（已知缺口）
- 项目首页（`/projects`）与 open/new 端点（`UI-DAT-01`）；未保存更改的应用内导航拦截（`UI-DAT-06` 目前仅 `beforeunload`）；深浅主题（`UI-DS-02`）；面板加载/空状态与编辑器面包屑。

## [2026-10-29] — 前端文档基线（G0）

### 新增
- **产品层**（`docs/product/`）：愿景与范围、画像与五条旅程、96 条需求的 PRD、需求追溯登记册（RTM）。
- **界面契约**（`docs/specification/ui/`）：外壳/信息架构、设计系统、交互、反馈与错误、数据完整性、可访问性、国际化、性能、兼容性、安全、遥测——11 对双语契约。
- **真值层**：`WEB_ARCHITECTURE`（含实测债务的现状）、`FRONTEND_MATURITY`（ISO/IEC 25010 评分 1.7/5）、`FRONTEND_BASELINE`、`RELEASE_READINESS`（G0–G3）。
- **流程层**：完成定义、设计运营、发布与支持清单、G0 独立评审记录。
- **参考**：快捷键表与稳定的 `OMNI-*` 错误码目录。
- **工具**：`scripts/check_ui_contracts.py`（需求 ID、快捷键冲突、错误码、债务指标，支持 `--strict`）、`scripts/gen_keymap.py --check`；两者与 `npm test` 均已接入 CI。`check_docs.py` 现在也校验 front matter。

### 变更
- **门禁再平衡（O1）：** 6 项完备度需求从 G2 移到 G3（`UI-DS-05/07/10`、`UI-A11Y-06/08`、`UI-I18N-05`）；`UI-DS-08` 保留在 G2。门禁总数为 G1 25 · G2 37 · G3 34；状态总数仍为 ✅1 · 🔀17 · 📅78。
- **更正声明**：81 条唯一 REST 路径（原为 79/83/"约 120"）、731 hex + 61 rgb/hsl 颜色字面量、31 个文件 858 段中文、63 处 emoji、最低支持宽度 1280×720（1024–1279 降级）、`FCP ≤1.2 s` 与 `FMP ≤2.5 s` 分开表述。
- **修复过期引用**：`OmcomConsole.tsx` → `OmniPanel.tsx`、`CatalogBrowser.tsx` → `AvailableComponentsPanel.tsx`；`test-all.sh` 不再重复跑两遍 Web 测试。

### 未实现（已知缺口）
- 视觉基线截图、性能参考机、e2e/视觉/可访问性/性能套件、字符串扫描对英文硬编码的检测。均记录为 G0 评审的 O3–O6。

## [2026-10-29] — 楼层视图与剖切联动（P8-S4c）

### 新增（Added）
- **视口工具栏楼层选择器**：「全部楼层」+ 每个 `BuildingStorey` 一项（标注标高）。选择楼层会把视口过滤到与该楼层关联的对象（优先 `level_id`，回退 `bottom_level_id`；未挂接几何保持可见），并启用位于该楼层标高 +1.2 m 的平面剖切。清除选择恢复全部并关闭由楼层驱动的剖切。
- **`/api/mesh` 携带楼层关联**（`level_id`、`bottom_level_id`、`elevation`），过滤在客户端完成；mesh 端点其余结构不变。

## [2026-10-29] — 管道实例连接器与弯头管件（P8-S4b）

### 新增（Added）
- **`OmniObject.instance_connectors`**（serde default）：物理连接点，含位置、朝外单位方向、口径（m）与可选连接类型码。路由管创建 `start`/`end` 两个连接器（口径 = 2×半径）。
- **`connect()` 连接器绑定**：选择最近连接器对，记录 `from_point`/`to_point`（此前恒为空），`connection_detail` 记录连接器对（`from:end;to:start`）。口径差 > 1.5 mm 或类型码不一致 → `400`；无实例连接器的对象保持原行为。
- **弯头管件**：路由管每个内部弯点生成 `Fitting` 对象（类型 307，父关系挂到管道，`fitting_type: "elbow"`、口径）——在真实斜接/圆弧几何落地前为 1.15×半径的球体占位。
- `Command::CreateBatch`：路由管与弯头作为**一步撤销**（`record_create_batch`），而非 N 条独立记录。

## [2026-10-29] — 管道路由接入特征树（P8-S4a）

### 新增（Added）
- **`PathSweepSection`**（`Layered` | `Circular { radius }`）加入 `PathSweepParams`（serde default 保证旧项目可加载），并新增 `Circular` 模板步骤类型。
- 种入 **`Pipe-Path`** ComponentDef + 特征树模板；路由 `genrule: "pipe"` 改为实例化该模板（`PathSweep` 圆形截面），不再生成游离网格——路由仍记录在对象上（`route_points`/`pipe_radius`/`route_length`），且网格与 `gen_rule::pipe_route` 内核逐位一致（parity 测试）。
- 无路径直管保持遗留网格构建；标高驱动的“高度”调整仅作用于 layered 截面。

## [2026-10-29] — 管道路由（P8-S3c）

### 新增（Added）
- **路由管道**（`POST /api/genrule`，`genrule: "pipe"` + `path`）：圆形截面沿拾取的 N 点折线经 LinearComponent 内核扫掠——弯头连续过渡，而非两段独立圆柱。路由记录在对象上（`route_points` JSON、`pipe_radius`、`route_length`），对象类型为 `PipePlant`。
- 校验：`< 2` 点、闭合路径、零长度段、`radius ≤ 0` 均在**创建前**返回 `400`（不留孤儿）；选中系列的路由管不再落入直管目录路径。
- 遗留 `pipe`（无路径，`length` + `radius`）行为不变。

### 仍未关闭
- 分支、管件/弯头对象与管道特征树模板仍不在范围内；路由管是网格化 Linear 族路径（CODE_DEVIATIONS §6.3 记为过渡）。

## [2026-10-29] — 独立洞口对象（P8-S3b）

### 新增（Added）
- **`ObjectType::Opening`（116）** 映射 `IfcOpeningElement`（导入 + 导出）：宿主相对的**空腔体积**，经 `POST /api/genrule`（`genrule: "opening"`）创建，参数 `wall_id`、`opening_width`、`opening_height`、`position_x/z`。宿主必须是已存在的 `Wall`（否则 404/400）；洞口父关系挂到墙上并记录 `host_wall_id`。创建/删除走单一写入路径（撤销/重做覆盖）。
- Web：建筑类型列表新增「洞口」，复用门窗的宿主表单（目标墙 + 洞口尺寸 + 偏移）。

### 仍未关闭
- 宿主墙网格**不**重剪（特征树几何保持权威；与门窗同为过渡行为）。已在能力矩阵记录。

## [2026-10-29] — 轴网 UI 与视口（P8-S3a）

### 新增（Added）
- **轴网面板**（左侧停靠）：轴线列表/新增/编辑/删除（`label`、轴族、坐标、范围），对接 `/api/grids`；变更后触发场景重载。
- **视口渲染**：轴网以彩色轴线绘制（数字族/字母族区分），端部带轴号标签；范围 0/0 按 ±20 m 有界显示。纯基准叠加层——不参与拾取与网格同步。

## [2026-10-29] — 标高 UI 与 IFC 标高导出（P8-S3）

### 新增（Added）
- **创建面板标高选择器**：墙/板/楼面/屋顶提供底部/顶部楼层下拉（选项来自 `GET /api/objects`，按标高排序并以米标注）。取值经 `layered` genrule 与通用 `POST /api/objects` 传入；成对/不同由前端校验，顺序由服务端校验。
- **IFC 标高导出**：`IFCBUILDINGSTOREY` 以 schema 形状（10 属性）写出，原生 `Elevation` 属性承载 `OmniObject.elevation`（未设置写 `$`）；导出结果仍可被导入。

### 仍未关闭
- 目录 `Component`（Extrude 特征）放置尚未按标高约束重新求值；普通盒体几何仍仅获得基准。

## [2026-10-29] — 标高驱动竖向范围（P8-S2）

### 新增（Added）
- **`bottom_level_id` / `top_level_id`**（`OmniObject`，成对设置）：基高解析为底部楼层标高，并对路径驱动（`PathSweep`）几何把路径基高平移到该标高、扫掠高度置为 `top − bottom`；顶部须高于底部；无标高的楼层按 0 m 计。
- **楼层标高级联**：修改楼层 `elevation` 会在**一步撤销**内重新解析所有受约束对象（`Command::ModifyObject.cascade` 携带 before/after 镜像；redo 对称）。
- API：`POST`/`PUT /api/objects` 接受范围引用；`layered` genrule 变体在**创建前**校验（拒绝时不留孤儿对象）。
- 删除仍被 `level_id`/`bottom_level_id`/`top_level_id` 引用的楼层返回 **400**（"先解除挂接"）。

### 修复（Fixed）
- **layered genrule + 选中系列**不再报 "series not supported for this type"：该族始终走路径驱动模板路径，系列 id 仅作元数据。

### 仍未关闭
- 普通几何对象仅获得 `elevation` 基准（网格不重写）；目录 `Component`（Extrude 特征）放置尚未按标高约束重新求值；IFC 导出标高值仍为计划项。

## [2026-10-29] — 建筑基准：楼层标高与轴网（P8-S1）

### 新增（Added）
- **楼层标高**：`OmniObject.elevation`（可选，米，对应 IfcBuildingStorey.Elevation），创建/更新均可携带；web 创建面板为 `storey` 提供标高输入（允许负值表示地下室）。
- **标高挂接**：`OmniObject.level_id` —— 对象可挂接到既有 `BuildingStorey`；omcom 校验器拒绝未知 id 与非楼层目标（400 附理由）。`top_level_id`/`bottom_level_id` 高度自动调整仍为计划项（DATA_MODEL §5.8 注）。
- **轴网基准**（`Project.grids`，新模块 `crates/model/src/grid.rs`）：轴线是基准注记而非对象——`POST/GET /api/grids`、`PUT/DELETE /api/grids/{id}`，同轴族标签唯一（`along_x` 数字族 / `along_y` 字母族），列表排序输出，经三个新 op（omcom oneof 74–76、Action 231–233）撤销/重做，随项目落盘（serde default 保证旧 `.omnim` 文件可加载）。
- **Web**：storey 标高字段与校验；`createInitialForm('storey')` 现默认 `IfcBuildingStorey`（此前误为 `IfcWall`）且标高 `0`。

### 修复（Fixed）
- **`ModifyObject` 撤销现覆盖全部可修改字段** —— Wave 1 缺口：`ifc_class`/`tags` 编辑此前不可还原、redo 为空操作；命令现携带 after 镜像，撤销/重做对称（P8 字段顺带覆盖）。
- **`POST /api/objects` 校验失败返回 400 与校验理由**（此前是无提示的 500）。
- 文档：能力矩阵"78 条路由"为 Wave 1 前的陈旧值——路由数现已统一为 **83**（API.md 与矩阵，中英同步）。

## [2026-10-28] — 系列与连接强制性（Wave 4）

### 新增（Added）
- **系列门禁强制规格**（审计 P0-5）：系列已加载且构件可达时，定位 `SpecComponent` 强制 `ParamConstraint`（`fixed` 相等、`min`/`max` 边界 → 400 含理由），并把 `SpecComponent.material` 应用到实例（id → 名称忽略大小写；解析失败 → 400 并列出可用材质）。
- **`connect()` 加固**：拒绝自连与重复连接，支持 `?connection_type=`（默认 structural），并检查目录实例间连接器 `connection_type_code` 兼容性。
- **`ConnectorDef.up_x/y/z_expr`**（proto + model + `/api/catalog/{id}/connectors`）：法兰朝向字段，与 position/direction 一样按表达式解析。

### 修复（Fixed）
- 种子材质补齐管道规格引用的不锈钢牌号（`A312-TP304/TP316`）——强制执行把潜在的种子缺口变成了硬失败，故从源头修复。

### 仍未关闭
- 连接时的解析值朝向校验、`step` 强制、`from_point`/`to_point` 填充（CODE_DEVIATIONS §6.4）。

## [2026-10-28] — 几何路径收敛（Wave 3，layered 族）

### 新增（Added）
- **`FeatureType::PathSweep`** 特征 + `gen_rule::path_sweep` 门面（封装 LayerExtrusion 内核——分类之下的常截面原语，DATA_MODEL §1 治理规则 3）。与遗留构建器做逐位 parity 测试（直段/折段/封闭）。
- **路径驱动模板**（`Wall-Path` / `Slab-Path` / `Floor-Path` / `Roof-Path`）：单步 `layered_path_sweep`；拾取路径与 LayerEditor 层栈经 `TemplateContext` 传入（静态轮廓模板无法表达的实例级输入）。
- **`Project::instantiate_domain_object`**：产出**领域对象类型**（`Wall`/`Slab`/`Floor`/`Roof`）的特征树实例化，携带 `catalog_ref` + `param_values` —— 此前特征树只能产出 `ObjectType::Component`。
- genrule 的 **layered** 族改经上述模板实例化：同一内核、同一类型、同一溯源，所有入口一致。路径校验错误（零长度、退化面积、自相交）以内核原因使实例化失败。

### 仍属过渡（已记录）
- GenRule 矩形快速创建（`wall`/`slab` 无路径变体）、屋顶两点坡向、目录 extrude 型 pipe/road 模板（LinearComponent 收敛留给后续切片）。

## [2026-10-28] — 路径契约与创成形式授权（Wave 2）

### 新增（Added）
- **`path { points, closed }` 契约**：`/api/genrule` 的 `layered`、`road`、`line`；遗留 `path[]`/`boundary[]`/`alignment[]` 别名按历史闭合语义归一化；同一输入双拼写返回 400。
- **`(objectType, form)` 授权矩阵**（`gen_rule::matrix`，DATA_MODEL §1 治理规则 4）：已授权 wall×panel/region、slab/floor/roof×region、roof×panel（两点坡向）、road×linear、line×point；矩阵外组合返回 400 及契约理由。创建对象记录 `genesis_class`/`genesis_form` 属性。
- **共享纯几何层**（`gen_rule::path_geom`）：`iter_segments` / `merge_collinear` / `validate_path` 按开/闭分派——位于分类之下、无类语义（§6.4 边界注记已写成两个引擎的模块头契约）。
- **前端**：`CreationForm.form` 字段（墙 panel/region 下拉、屋顶子模式接入），唯一 `form → pickMode` 查表，`withGenesisForm` 辅助；统一 `addPathPreview`（region → 轮廓+填充，panel → 分层 ghost+miter，linear/point → 引导线）。

### 测试（Tests）
- `genrule_contract.rs`（9 个 seed 用例：契约/别名/region/profile/矩阵 400/闭合拒绝/歧义/蝴蝶结）、`path_geom` + `matrix` 单测、web `genesisForm.test.ts`（10 例）。全量：Rust 385，web 69。

## [2026-10-28] — 单一写入路径与持久化（Wave 1）

### 变更（Changed）
- **单一写入路径恢复**（审计 P0-2）：所有变更 REST handler 都构造 `OmniCommand` 并经 `Validator` + `Executor`，或在持锁时委托 `Executor`。直写 `Project` 从 **42 → 0**；新增 op 覆盖材质、草图/构件/目录细节、系列、生命周期、测量、管理区/分解、目录实例化与 `load_series`。
- **持久化默认开启**（审计 P0-3）：变更写入 `$OMNIM_PROJECT`（默认 `project.omnim`）；`OMNIM_EPHEMERAL=1` 关闭写入。`Project::save` 为原子写（`{path}.tmp` → rename，自动建父目录）。新增路由 `POST /api/project/save`（去重后 79 条）。
- **撤销/重做覆盖完整**：端点级测试位于 `crates/server/tests/write_paths.rs` 与 `instantiate_import.rs`，覆盖对象/属性/材质、草图、构件、目录定义、系列、生命周期、测量、管理区/分解、实例化与 IFC 导入。修复了连接删除、生命周期记录、记录关联三处原有的错误撤销/重做。
- **IFC 导入为单步事务**：`Command::ReplaceProject { before, after }`——undo 恢复导入前项目，redo 重放。**目录预览改为只读**（在一次性项目上构建）；目录实例化把对象与生成的草图记录为一条命令。
- **CI 守卫**：`scripts/check_write_paths.py`（要求 0 直写）与 `scripts/check_docs.py` 接入 CI；`scripts/test-all.sh` 现在依次跑两者、`cargo test` 与 web 单测。

### 修复（Fixed）
- 已记录例外：`section_handler`（仅缓存刷新锁）、`import_ifc`（单条整项目命令）、`POST /api/catalog/import`（会话级全局 `LIBRARY`，非项目状态）。见 [WRITE_PATHS](../architecture/WRITE_PATHS.zh-CN.md)。

## [2026-10-28] — Git 分支与工作流规范

### 新增
- 分支模型定稿：`main`（发布基线）+ `develop`（staging，推送至 `origin/develop`）；短期 `<type>/<phase>-<slug>` 分支；新规范先走 `docs/*` 再走 `feat/*`（文档先行）。见[分支与工作流指南](../guides/BRANCHING.zh-CN.md)。
- 提交规范（Conventional Commits，scope 取 crate/area 名）与合并策略：任务 squash 合入 `develop`；`release/*`/`hotfix/*` 以 merge commit 合入 `main`；每次 `main` 变动后立即回合并 `develop`。
- 阶段式 annotated tag（`phase-7` 基线、`phase-8`、`phase-8.1`、`phase-8-rc.1`）；项目仍不使用语义化版本。
- 配套工具：`.github/workflows/ci.yml`（fmt/clippy/test/web 构建/docs 检查）、PR base/head 守卫（`scripts/ci/branch_guard.py`）、PR 模板、`.gitattributes`、本地钩子（`.githooks/commit-msg`、`.githooks/pre-push`）、提交模板（`.gitmessage`）、一键配置（`scripts/setup-git.sh`）。

## [2026-10-27] — 文档重组与死代码清理

### 新增
- `docs/` 重组为 `architecture/`、`guides/`、`specification/`、`reference/`、`status/`、`RFC/`（每篇中英双语），新增文档门户（`docs/README.md`）。
- 新参考文档：全量 REST API 参考（`reference/API.md`，对照 `crates/server/src/lib.rs` 审计出 **78** 条去重路由）。
- 新规范：元件库与系列库（`specification/CATALOG_SERIES.md`）、数据流、架构决策记录（6 条种子 ADR）。
- 新指南：快速开始、构建、架构地图、测试。
- RFC-0001：Omcom 文本 DSL（草案）——把原来的"文本 DSL"愿景归位为未实现的设计提案。
- 首份端到端 CHANGELOG（本文件）。
- N 点拾取几何内核：分层墙/板生成保留拾取标高（`base_z`）、屋顶挤出剖面构建器、道路折线对齐（`Road.alignment`）、转角 miter、底面校验（面积/自交/共线，400 报错）、共线点合并；+9 项内核测试。
- Web 交互打磨：拾取中 Backspace 撤销上一点、按模式/点数的四态拾取提示、多边形闭合高亮段；道路创建提交拾取对齐线；+6 项状态机测试。
- 拾取预览重构：整条多段墙 ghost 预览（逐段盒体 + 转角 miter 与服务端内核一致、修正层厚 mm→m 换算——修复了 20 倍厚度错位）、hover 终点走与点击一致的吸附解析、带光照半透明材质、无效多边形底面（自交/退化）红色预览；预览生命周期拆分为"已确认标记/路径"与"逐帧 hover 组"；+10 项预览几何测试。

### 变更
- `PLATFORM_ARCH.md` 由云优先愿景式改写为对当前实现的如实描述（REST + JSON 文件持久化，无 WebSocket/DB/WASM/移动端）。
- `FORMAT_COMPAT.md` 修正：IFC 导入/导出为部分支持（手写解析器）；DXF/DWG/STEP-CAD/GIS/glTF 未实现。
- `ROADMAP.md` 状态修正（Phase 1 的文本 DSL 声明改述为 RFC-0001；每阶段附代码佐证）。
- `DATA_MODEL.md` 对照代码审计：修正约 25 处过时/不实声明（如已实现的 Torus/Dish 图元、真实 FeatureType 枚举、"规范-代码"分歧标注 🗓 计划中）。
- `OMCOM_REFERENCE.md` 重写：原为虚构文本 DSL 的参考；现忠实记录真实的类型化 OmniCommand 系统（proto/omcom.proto + crates/omcom Validator/Executor）。

### 删除
- `crates/renderer` —— 无人依赖的 wgpu/winit 演示 crate，从 workspace 移除；渲染由浏览器内 three.js 承担，原生查看器如需重启走 RFC。
- 未用依赖：`prost-types`（core）、`tower`（server）、`omnim-omcom`（amir）。
- 已声明未实现的 Action 枚举值（62/80/81/82 等）在 `proto/omcom.proto` 中标注为保留（编号保留、不复用）。
- 死前端组件：`CatalogBrowser.tsx`、`SeriesBrowser.tsx`、`OmcomConsole.tsx`、`ViewCube.tsx`（已被 OmniPanel / ViewCube3D 取代）。
- 仓库垃圾：web 一次性脚本（`fix_delim*.sh`、`test.sh`、误提交的 `web/dist/`）、过时的 `scripts/update_roadmap.py`、调试 `eprintln!`/`console.log`。
- 仓库根目录测试文件迁移至 `fixtures/ifc/`（文档同步）；`logo.png` 移至 `docs/img/` 并嵌入中英 README。

### 修复
- 整个 workspace 编译警告清零（未用变量/导入、多余 `mut`）。
- 文档内部链接全部校验（0 坏链）。
- 审计整改（docs/status/DOC_AUDIT_2026-10-27）：快速开始命令纠正（真实控制台语法、`/api/undo`、原始文本 IFC 导入）并加显著持久化警告；README 愿景/现状隔离；IFC_EXTENSION 按“部分 IFC”现实重写；ADR-0006 标记为“已接受（目标）——部分实现”并附偏差说明；新增 `architecture/WRITE_PATHS.md`；路由数纠正为 78；CODE_DEVIATIONS §6 记录审计 P0；中文 DATA_MODEL 对齐（+371 行：§5.6、§5.7.1、§16.4、§16a、§17、章节重编号、围栏修复）；DOMAINS/GLOSSARY 增加 proto 状态列；新增 `CAPABILITY_MATRIX` 与 `MODELER_HANDBOOK`；全部 71 篇文档加 front matter；新增 `scripts/check_docs.py`（链接/围栏/编号/双语对齐）。代码级 P0（单一写入路径、保存策略、几何收敛、系列强制性）已记入 ROADMAP 技术债待办。

### 未实现（已知缺口）
- 不变：仅 REST（无 WebSocket/实时协作）、JSON 文件持久化（无数据库/版本历史）、无 WASM 共享内核、无桌面/移动打包（见 `PLATFORM_ARCH` 未来方向章节）。

---

> **关于批次标签：** 以下历史条目保留当时的提交标签。`P8-Sx` 是批次 8 内的切片编号；`P9-Sx` 是前端产品化批次 7b 内的切片编号（**不是** Phase 9 / AMIR）。日历目标不再维护，当前状态、门禁与依赖见[路线图](ROADMAP.zh-CN.md)。

## [Phase 8 — 进行中]（批次标签）

### 新增
- 生产级目录数据：钢型材（IPE/HEA/HEB/CHS/SHS，按 EN 10365、GB/T 706）、管道等级（CS150、SS300 / ASME B36.10）、混凝土墙/梁/柱/板模板、带法兰等级的连接点定义。
- 材料映射到真实标准（EN 10025、GB/T 1591、ASTM A36）；构件模板经 BRep 正确性验证。

### 未实现（已知缺口）
- 领域专项操作（MEP、土方/路线、管道布线、运动副）、工程量统计、领域专属 UI 面板。

### 修复
- 见 [CODE_DEVIATIONS.md §1/§2](CODE_DEVIATIONS.md)：4 类构件分类法、目录毫米 vs. 米缩放——**均于 2026-08-11 RESOLVED**。

---

## [Phase 7 — 用户界面]（批次标签）— 完成

### 新增
- Project Workspace：three.js 视口（轨道/平移/缩放、选择、剖切、测量、线框/着色/X 光/仅边线视图模式）、特征树、可用构件面板（系列筛选/滑块/拖拽放置）、属性面板、Omcom 控制台（语法高亮/历史/Tab 补全）、AI 聊天面板。
- Library Manager（`/library-manager`）：ComponentDef 树、参数编辑器、特征模板分配、3D 预览、`.omnimlib` 导入/导出。
- SeriesStore Manager（`/series-manager`）：决策树编辑器、种子查看器、`.omnimseries` 加载/保存、拖拽映射、约束编辑器。
- UI 架构：Zustand、React Query、PanelRegistry、可调整布局、CSS Modules。

### 未实现（已知缺口）
- 场景内 N 点多边形/折线拾取（见 CODE_DEVIATIONS §3/§5）；AI 命令预览/接受工作流（延至 Phase 9，部分存在）。

---

## [Phase 6 / 6b — GenRule 重构与 Library 基础设施]（批次标签）— 完成

### 新增
- Library ↔ SeriesStore ↔ Project 三层分离；Library 为 session 级全局静态；项目私有 SeriesStore + `external_series_refs`。
- 系列关卡（`check_series_gate`）、GenRule→目录/系列实例化、实例上的 `CatalogRef`、默认模板注册中心、按目录取值域的参数验证。
- `.omnimlib` / `.omnimseries` 外部文件格式、系列解析优先级、session 自动加载。

### 变更
- `generate_geometry()` 弃用，由特征引擎取代；`POST /api/genrule` 现通过目录/系列系统创建对象。

---

## [Phase 5 — 目录构件建模]（批次标签）— 完成

### 新增
- 覆盖结构（IPE/HEA/HEB/CHS/SHS/角钢）、管道（直管、弯头、三通、大小头、法兰、阀门）、建筑（混凝土/门/窗）族别的 20+ 参数化目录构件；系列定义 CS150、SS300、Concrete-C30、Steel-Q355、Highway-GB。
- 截面库、ASME B36.10M 壁厚表、FeatureTemplate + FeatureTreeRegistry、实例化管线、REST `/api/catalog/instantiate` 与 `/api/catalog/preview`。

---

## [Phase 4 — 元件目录与系列库]（批次标签）— 完成

### 新增
- PARAGON 风格元件目录（ComponentDef/ParamDef/ConnectorDef、Category 层级）与 SPECON 风格系列库（选择器决策树、SpecComponent 约束、数值范围匹配）、选择引擎、连接点类型码兼容性、外部文件存储。

---

## [Phase 3 — 特征引擎与 BRep 内核]（批次标签）— 完成

### 新增
- Feature 作为一等实体（缓存 MeshGeometry、脏跟踪、重建管线、回滚/抑制）；9 种特征类型（Extrude、Revolve、Sweep、Loft、Boolean、Chamfer、Fillet、Pattern、Shell）。
- truck-BRep 集成（实体拉伸/旋转、沿路径扫掠、放样、BRep 布尔运算）、细分网格、带 meval 表达式的参数系统。
- Revit 风格 Component Editor UI（feature 面板/工具带、自动建草图工作流、拖拽排序、Rebuild All）。

---

## [Phase 2 — 约束求解器与草图]（批次标签）— 完成

### 新增
- 草图数据模型（SketchPlane、图元、11 种约束类型、SketchStore）；基于 slvs 的约束求解器，带自由度分析与过/欠约束报告；草图/特征/构件命令带撤销/重做；独立 Sketch Editor 网页；`EXTRUDE_SKETCH` / `REVOLVE_SKETCH` 生成 3D 网格。

---

## [Phase 1 — 核心数据模型与命令层 — 部分完成]（批次标签）

### 新增
- 统一数据模型（OmniObject 层级、属性/属性集、材质、覆盖 4 领域的 ObjectType）、项目生命周期与分解结构、行政分区层级、关系系统。
- `OmniCommand` 类型化 schema，纯作 serde-JSON 类型使用（无 protobuf 线上运行时）以及完整的类型化命令执行器，带完整撤销/重做。

### 未实现（已知缺口）
- **Omcom 文本 DSL / nom 解析器**——Web UI 控制台执行 JSON 命令加少量临时捷径。文本 DSL 为草案 RFC：[RFC-0001](../RFC/README.md)。

---

## 基线（当前运行时）

- Axum REST 服务器（**78** 条去重路由）+ JSON 文件（`.omnim`）持久化；**无 WebSocket/实时协作，无数据库/版本历史/审计追踪**。
- AMIR AI 引擎（OpenAI/Anthropic/Mock 提供方）：自然语言→OmniCommand 翻译、聊天、逆向模型描述。
- 手写 IFC（2x3/4）导入/导出，**实体覆盖不完整**；无 STEP/DXF/GIS/glTF 支持。
- Web UI：基于 three.js 的工作台、草图编辑器、构件编辑器、系列/库管理器、AI 聊天、Omcom 控制台。
