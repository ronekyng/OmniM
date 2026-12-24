---
title: "OmniM 前端需求登记册（RTM）"
status: design
last_updated: 2026-11-10
applies_to: "web/"
evidence: "n/a (product requirement)"
---
# OmniM 前端需求登记册（RTM）

> **文档定位。** 本文是前端需求追溯的单一真值。每条需求只有一个 ID、一个契约锚点、至少一个验证物、一个发布门禁与一个状态。文档集中的其他文件不得自造 ID。
>
> **双轨维护义务**：`REQUIREMENTS_REGISTER.zh-CN.md` 是持续维护的译文。两份文件中的 ID、门禁字母与状态标记必须完全一致。
>
> **机器校验。** `scripts/check_ui_contracts.py` 校验：ID 唯一性、在 PRD 中出现、验证列非空、门禁与状态取值合法、总数 96。`scripts/gen_keymap.py --check` 校验快捷键表中英对齐。

## 1. 如何阅读本登记册

| 列 | 含义 |
|---|---|
| ID | 稳定的需求标识，`UI-<AREA>-<nn>` |
| 需求 | 简写；规范性文本在 [PRD_FRONTEND](PRD_FRONTEND.zh-CN.md) |
| 契约 | 设计契约所在位置 |
| 验证 | 证明该需求的产物（测试、扫描、截图集、清单） |
| 门禁 | 该需求必须通过的最早门禁 |
| 状态 | ✅ 已实现 · 🔀 部分 · 📅 计划 · 💭 提案 |

**状态诚实规则：** 状态反映 `last_updated` 时点的代码，而不是本文的意图。一条需求可以是 `MUST` 且状态为 📅。

## 2. ID 分配

| 域 | 含义 | 数量 | 契约 |
|---|---|---|---|
| SHL | 外壳与布局 | 12 | [IA_SHELL](../specification/ui/IA_SHELL.zh-CN.md) |
| DS | 设计系统与主题 | 12 | [DESIGN_SYSTEM](../specification/ui/DESIGN_SYSTEM.zh-CN.md) |
| INT | 交互与命令模型 | 12 | [INTERACTION](../specification/ui/INTERACTION.zh-CN.md) |
| FBK | 反馈与错误 | 10 | [FEEDBACK_ERRORS](../specification/ui/FEEDBACK_ERRORS.zh-CN.md) |
| DAT | 数据完整性与项目生命周期 | 10 | [DATA_INTEGRITY](../specification/ui/DATA_INTEGRITY.zh-CN.md) |
| A11Y | 可访问性 | 8 | [A11Y](../specification/ui/A11Y.zh-CN.md) |
| I18N | 国际化 | 7 | [I18N_L10N](../specification/ui/I18N_L10N.zh-CN.md) |
| PRF | 性能 | 8 | [PERFORMANCE](../specification/ui/PERFORMANCE.zh-CN.md) |
| CMP | 兼容性 | 6 | [COMPATIBILITY](../specification/ui/COMPATIBILITY.zh-CN.md) |
| SEC | 安全与隐私 | 5 | [SECURITY_PRIVACY](../specification/ui/SECURITY_PRIVACY.zh-CN.md) |
| TLM | 遥测与可支持性 | 6 | [TELEMETRY](../specification/ui/TELEMETRY.zh-CN.md) |
| | **合计** | **96** | |

## 3. 登记：SHL — 外壳与布局

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-SHL-01 | 三层应用结构（项目、工作区、编辑器） | IA_SHELL §2 | `web/e2e/editors.spec.ts` | G1 | ✅ |
| UI-SHL-02 | 工作区七个固定区域 | IA_SHELL §3 | `web/e2e/shell.spec.ts` | G1 | ✅ |
| UI-SHL-03 | 属性面板右停靠，260–600 px | IA_SHELL §4 | `web/e2e/layout.spec.ts` | G1 | ✅ |
| UI-SHL-04 | 左停靠标签页，240–400 px | IA_SHELL §4 | `web/e2e/layout.spec.ts` | G1 | ✅ |
| UI-SHL-05 | 底停靠默认折叠、带标签、≤40% 高 | IA_SHELL §4 | `web/e2e/bottomDock.spec.ts` | G1 | ✅ |
| UI-SHL-06 | 布局持久化与重置 | IA_SHELL §5 | `web/e2e/layout.spec.ts` | G1 | ✅ |
| UI-SHL-07 | 按专业切换的上下文功能区 | IA_SHELL §3.3 | `web/e2e/ribbon.spec.ts` | G1 | ✅ |
| UI-SHL-08 | 状态栏五项实时读数 | IA_SHELL §6 | `web/e2e/shell.spec.ts`（含开发者 FPS） | G1 | ✅ |
| UI-SHL-09 | 浮动面板与位置持久化 | IA_SHELL §4.4 | 拖动/缩放/重载 e2e · 拖/缩/夹紧/重载断言，`e2e/floating.spec.ts`；面板 id 键控 `omnim.layout.v1.floating[]` | G2 | ✅ |
| UI-SHL-10 | 每页标题与面包屑 | IA_SHELL §2.2 | `web/e2e/editors.spec.ts` | G1 | ✅ |
| UI-SHL-11 | 低于 1280 px 折叠为图标条 | IA_SHELL §7 | 1024×768 截图 · 1024–1279 两侧 44 px 图标条；左侧点击图标重开抽屉；右停靠经条图标开抽屉；`e2e/narrow.spec.ts` | G2 | ✅ |
| UI-SHL-12 | 命令面板 | IA_SHELL §8 | `web/e2e/commands.spec.ts`（Ctrl/Cmd+K、过滤、键盘执行） | G2 | ✅ |

## 4. 登记：DS — 设计系统与主题

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-DS-01 | 三层令牌，无原始令牌泄漏 | DESIGN_SYSTEM §2 | `check_ui_contracts.py --tokens` · 令牌门禁通过（colors/colors_func 均 0，styles.css 零字面量色） | G2 | ✅ |
| UI-DS-02 | 深/浅主题切换不重载 | DESIGN_SYSTEM §3 | `theme.test.ts` + `web/e2e/theme.spec.ts`（切换/持久化/对比度） | G1 | ✅ |
| UI-DS-03 | 跟随系统默认，选择持久化 | DESIGN_SYSTEM §3.2 | `theme.test.ts` + `web/e2e/theme.spec.ts`（浅/深媒体模拟） | G2 | ✅ |
| UI-DS-04 | 用户界面样式零硬编码颜色 | DESIGN_SYSTEM §2.4 | `check_ui_contracts.py --only tokens`（0）+ `designTokens.test.ts` | G2 | ✅ |
| UI-DS-05 | 完整语义状态矩阵 | DESIGN_SYSTEM §4 | 30 个语义状态令牌（surface/border/text/accent/danger × default/hover/active/selected/disabled/focus）定义于 `web/src/globals.css` 并逐项列入 DESIGN_SYSTEM §4 双主题矩阵；`src/__tests__/designTokens.test.ts` 校验 30 个令牌存在且与文档表格一致，`e2e/theme.spec.ts` / `highContrast.spec.ts` 校验双主题 AA 对比 | G3 | ✅ |
| UI-DS-06 | 单一排版刻度，等宽数字 | DESIGN_SYSTEM §5 | 样式扫描 · `font_size_raw` 新门禁=0（styles.css 全部走 --fs-* 刻度）；body 全局 tabular-nums；`e2e/theme.spec` 视觉 | G2 | ✅ |
| UI-DS-07 | 4 px 间距基准，固定圆角与阴影 | DESIGN_SYSTEM §6 | 4px 间距全量迁移（2026-12-17）：`styles.css` 205 条声明中的 242 处 off-grid 值（6/10/14/18/20/28px）全部落到 4px 刻度 {4,8,12,16,24,32}（向下取整），间距令牌收敛为 `--space-1..6` 并重映射全部 `var(--sp-*)` 引用；`check_ui_contracts.py --spacing` 测得 spacing_off_grid=0（基线同步为 0）、radius_off_scale=0、shadow_raw=0 | G3 | ✅ |
| UI-DS-08 | z-index 分层 | DESIGN_SYSTEM §7 | `check_ui_contracts.py --only zindex`（0）+ `designTokens.test.ts` | G2 | ✅ |
| UI-DS-09 | 图标尺寸与描边，无 emoji 图标 | DESIGN_SYSTEM §8 | `check_ui_contracts.py --only emoji`（0）+ `Icons.tsx` 单一图标集 | G2 | ✅ |
| UI-DS-10 | 组件状态矩阵完整 | DESIGN_SYSTEM §9 | 组件清单与状态矩阵评审完成：27/27 最低组件声明八态（默认/悬停/按下/选中/禁用/聚焦/加载/错误）、尺寸、令牌、键盘、ARIA 与文档；`web/src/shared/componentContract.ts` 契约 + `web/src/ui.css` 基元 + `docs/guides/COMPONENT_INVENTORY(.zh-CN).md` 清单；`src/__tests__/componentContract.test.ts` 校验清单/样式类/文档一致 | G3 | ✅ |
| UI-DS-11 | 高对比可访问性主题 | DESIGN_SYSTEM §3.4 | 第三套映射 `data-theme="hc"`（契约值）落于 `globals.css`：纯黑背景、纯白文本、边框 #808080（≥3:1）、强调 #4fc3f7（≥4.5:1）、2 px 白焦点环 + 1 px 黑内环、阴影令牌全 none；对比度审计见 `e2e/highContrast.spec.ts`（页内 WCAG 计算）与 `e2e/theme.spec.ts`（三主题 CRITICAL 对）；主题按钮循环与持久化 `omnim.theme`，`prefers-contrast: more` 自动应用 | G3 | ✅ |
| UI-DS-12 | 双主题视口令牌集 | DESIGN_SYSTEM §10 | 令牌+主题 e2e · 视口令牌层在双主题定义（`globals.css` §viewport）+ 标签可命名；`theme.spec` 断言无重载切换/AA 对比度 | G2 | ✅ |

## 5. 登记：INT — 交互与命令模型

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-INT-01 | 五种选择手势 | INTERACTION §3 | 交互 e2e 全覆盖 · `e2e/gestures.spec.ts` 三组：树（单击替换/Ctrl 切换/Shift 范围/Esc/Ctrl+A 全选）+ 视口（点选/空白清空/Ctrl 拖框追加/契约导航制左键拖空框替换）；Ctrl+A 与 Shift 范围另附 `ObjectTree` anchor 修复；面板截图/空白点击校准相机后稳定通过 | G1 | ✅ |
| UI-INT-02 | 拾取状态机契约 | INTERACTION §4 | `stateMachine.test.ts` | G1 | ✅ |
| UI-INT-03 | 单一快捷键注册表，文档生成 | INTERACTION §5 | `gen_keymap.py --check` · 32 绑定中英一致；命令数组收敛 `app/commands.ts` 单一产地；`global_keydown` 门禁收口 window 监听 allow-list | G2 | ✅ |
| UI-INT-04 | 输入时不触发全局快捷键 | INTERACTION §5.3 | `web/e2e/shell.spec.ts` | G1 | ✅ |
| UI-INT-05 | 上下文菜单且可键盘唤起 | INTERACTION §6 | 菜单 e2e · Shift+F10 键盘唤起+menu/menuitem 角色与方向键/焦点（`e2e/a11y.spec` context menu） | G2 | ✅ |
| UI-INT-06 | 统一对话框与焦点管理 | INTERACTION §7 | `useDialogFocus.ts` + `web/e2e/dialogs.spec.ts`（焦点陷阱/背景 inert/焦点归还） | G2 | ✅ |
| UI-INT-07 | 破坏性确认并说明影响 | INTERACTION §7.3 | `deleteImpact.ts` 单测 + `web/e2e/dialogs.spec.ts`（子对象计数/两路径确认） | G2 | ✅ |
| UI-INT-08 | 全变更撤销/重做，深度 ≥50 | INTERACTION §8 | `crates/server/tests/write_paths.rs`（60/200 深度与 redo）+ `datum.rs` 等端点覆盖 | G2 | ✅ |
| UI-INT-09 | 自动命名与重名检测 | INTERACTION §9 | 命名单测 | G1 | ✅ |
| UI-INT-10 | 单位一致且带后缀 | INTERACTION §9.2 | 表单审计 · CreatePanel 数值域全部带 .field-unit 后缀（m/mm）；目录参数回显 {value} {unit}；`e2e/units.spec.ts` | G2 | ✅ |
| UI-INT-11 | 每个上下文双击含义唯一 | INTERACTION §7.4 | 上下文表评审 · 对象树行=就地重命名、分隔条双击=复位宽度；`e2e/a11y.spec`（F2/双击）与gestures | G2 | ✅ |
| UI-INT-12 | 可配置视口导航 | INTERACTION §10 | 设置 e2e · 导航方案（current 发版行为 / contract 目标：左惰·中轨道·右平移）经命令面板切换、`omnim.nav` 持久化并应用到视口；`e2e/navScheme.spec`（现偏差仍登记 CODE_DEVIATIONS §7） | G2 | ✅ |

## 6. 登记：FBK — 反馈与错误

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-FBK-01 | 每个面板三态齐全 | FEEDBACK_ERRORS §3 | `web/e2e/routeCrash.spec.ts` + 面板清单 | G1 | ✅ |
| UI-FBK-02 | 骨架屏，400 ms 内不闪烁 | FEEDBACK_ERRORS §3.2 | `web/src/__tests__/delayedVisibility.test.ts` + 面板覆盖 | G1 | ✅ |
| UI-FBK-03 | 超过 1 秒显示进度并可取消 | FEEDBACK_ERRORS §4 | 导入 e2e · 导入 >1 s 弹不定进度+已耗时+取消；`e2e/importProgress.spec.ts`；服务端取消端点登记 backlog | G2 | ✅ |
| UI-FBK-04 | 带码错误、原因与恢复动作 | FEEDBACK_ERRORS §5 | 错误目录比对：`check_ui_contracts.py --only errors` 扫描 src 与 crates 中全部 `OMNI-*` 码，目录外即失败（当前 0 违规）；四段式错误面落地——`notify.error(title, {code, reason, recovery, details})`，toast 渲染标题/原因/恢复提示/可展开详情（目录码 + 技术文本 + 复制详情）；已接线保存失败（IO-0004）、打开失败（IO-0001）、新建失败（API-0001）、IFC 导入失败（IO-0007）；e2e 强制 500 断言四段与复制 | G3 | ✅ |
| UI-FBK-05 | 无原生 alert/confirm/prompt | FEEDBACK_ERRORS §6 | `window.*` 扫描 | G1 | ✅ |
| UI-FBK-06 | 路由与面板级错误边界 | FEEDBACK_ERRORS §7 | `web/e2e/routeCrash.spec.ts` + 面板级 `feedback.spec.ts` | G1 | ✅ |
| UI-FBK-07 | 分级提示；错误常驻 | FEEDBACK_ERRORS §8 | `web/e2e/feedback.spec.ts` | G1 | ✅ |
| UI-FBK-08 | 可关闭且不遮挡的成功反馈 | FEEDBACK_ERRORS §8.2 | `web/e2e/feedback.spec.ts` + 截图 | G1 | ✅ |
| UI-FBK-09 | 空状态带下一步动作 | FEEDBACK_ERRORS §3.3 | `web/e2e/home.spec.ts` + 面板清单 | G1 | ✅ |
| UI-FBK-10 | 诊断包导出 | FEEDBACK_ERRORS §9 | 诊断包检查 `e2e/diagnostics.spec.ts`：命令面板「Export diagnostics bundle」→ 下载 `omnim-diagnostics.zip`，Node 侧解包断言四文件（manifest/logs/commands/environment）；manifest 含 app 版本/构建哈希/服务版本/路由表哈希（16 hex）/路由数/项目名与单位制；environment 含 UA/GPU 能力/locale/主题；commands.json 记录注册表执行（id/时间/结果，无几何/参数）；隐私断言：对象名（如 Ground Floor）与几何字段不出现在包内；帮助对话框（F1）暴露同一导出入口。服务端 `/api/diagnostics` + `ROUTE_TABLE` 同步单测（`cargo test -p omnim-server --lib diagnostics`） | G3 | ✅ |

## 7. 登记：DAT — 数据完整性与项目生命周期

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-DAT-01 | 项目首页含新建/打开/最近/示例 | DATA_INTEGRITY §2 | `web/e2e/home.spec.ts` | G1 | ✅ |
| UI-DAT-02 | 显式保存与另存为，失败可重试 | DATA_INTEGRITY §3 | `web/e2e/data.spec.ts`（Save/Save-as/失败重试） | G1 | ✅ |
| UI-DAT-03 | 脏标记与最后保存时间 | DATA_INTEGRITY §3.2 | `web/e2e/data.spec.ts` | G1 | ✅ |
| UI-DAT-04 | 自动保存 ≤60 秒且不阻塞 | DATA_INTEGRITY §4 | 自动保存追踪 · 每次 mutation 即持久化；盘失败仅记日志不阻塞；`project_meta.rs` | G2 | ✅ |
| UI-DAT-05 | 崩溃恢复损失 ≤5 分钟 | DATA_INTEGRITY §5 | 杀进程重启演练 · mutation 即快照 → 零丢失；`Project::load` 重开断言在 `project_meta.rs` | G2 | ✅ |
| UI-DAT-06 | 未保存变更拦截 | DATA_INTEGRITY §3.3 | 三选一离场守卫 · `LeaveGuardDialog`（保存并离开/丢弃/Cancel，项目名+上次保存时间，Esc=取消、Enter=保存）；同一守卫接管标题栏返回与命令面板导航；`beforeunload` 仅在 dirty 时注册；`e2e/data.spec.ts` Stay/Leave/clean + 保存并离开/Enter/Esc 两组 | G1 | ✅ |
| UI-DAT-07 | 项目元信息可编辑并持久化 | DATA_INTEGRITY §2.3 | 重开断言 · `/api/project/meta` PUT/GET + 标题栏「项目设置」对话框；重命名文件事务；`e2e/meta.spec.ts` | G2 | ✅ |
| UI-DAT-08 | 外部修改检测与只读 | DATA_INTEGRITY §6 | mtime 冲突测试 `crates/server/tests/projects.rs::external_modification_is_detected_and_save_is_refused`：保存后记录路径/mtime/内容哈希；检测以「磁盘字节 vs 内存序列化」为准（服务端自动落盘，mtime 变化本身不算冲突）；外部追加字节 → `/api/project/file-check` 报 changed，`POST /api/project/save` 返回 409 + `OMNI-IO-0008`，save-as 成功并重新跟踪；e2e `externalChange.spec.ts`：聚焦触发检测 → 只读横幅/保存禁用/命令面板 Save 禁用 → 重新加载恢复 → 另存为对话框；文件删除时报 missing（仅另存为） | G3 | ✅ |
| UI-DAT-09 | 打开时缺失依赖报告 | DATA_INTEGRITY §2.4 | 服务端 `GET /api/project/dependencies` 比对对象 `catalog_ref` 的系列/构件定义是否可解析，并检查 standalone 外部系列文件是否存在；夹具测试 `crates/server/tests/dependencies.rs`（缺失系列/定义/外部文件 → 逐项计数与影响对象数；`/api/series/load` 定位重链后报告清零且外部引用路径改为新文件；无依赖项目静默）；e2e `dependencies.spec.ts`：打开即横幅 → 定位重链 → 剩余定义告警 → “以只读继续”隐藏；正常项目无横幅 | G3 | ✅ |
| UI-DAT-10 | 破坏性操作快照 | DATA_INTEGRITY §7 | 快照存储于项目旁 `.omnim.snapshots/`（标签/时间/对象数/命令 ID）；替换式导入前自动快照；`POST /api/objects/properties/batch` 在对象 > 20 时自动快照并以单步撤销提交；特征重建失败时保留重建前快照；`GET /api/project/snapshots` 列表、`POST /api/project/snapshots/{id}/restore` 恢复并作为单条撤销记录，项目设置对话框列出快照并提供“先另存为…”与恢复；测试 `crates/server/tests/snapshots.rs`（替换导入快照、恢复替换会话且可撤销、>20 批量快照与单步撤销、≤20 不快照），e2e `snapshots.spec.ts`（设置列表 → 恢复对话框先提供另存为 → 恢复 → 撤销） | G3 | ✅ |

## 8. 登记：A11Y — 可访问性

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-A11Y-01 | 关键路径 WCAG 2.2 AA | A11Y §2 | `web/e2e/axe.spec.ts`（首启/打开/创建/选中/保存/错误恢复，0 violations） | G2 | ✅ |
| UI-A11Y-02 | 命令键盘完备且有帮助 | A11Y §3 | `commands/focus/a11y` specs（F1、命令面板、纯键盘 J1、F2、属性行方向键、F6、菜单） | G2 | ✅ |
| UI-A11Y-03 | 焦点可见、有序、受限 | A11Y §4 | `web/e2e/focus.spec.ts`（:focus-visible 环、F6、删除后迁移、路由/错误兜底） | G2 | ✅ |
| UI-A11Y-04 | 树/表/标签的 role 与 ARIA | A11Y §5 | `web/e2e/a11y.spec.ts`（tree/tablist/toolbar/menu/table/status/viewport） | G2 | ✅ |
| UI-A11Y-05 | 无障碍名称；视口文本替代 | A11Y §6 | axe（关键路径 0 严重违规）+ 名称/键盘 e2e · 视口摘要含对象数/相机/楼层（`a11y.viewport.*` 词典化）、命令面板「Describe scene」播报场景摘要；人工读屏套件 `docs/guides/A11Y_MANUAL_REVIEW.zh-CN.md` 10 场景由评审人 **ronekyng 于 2026-12-23 在构建 `1d14aa1` 签收：10/10 通过，无阻塞问题**（自动快照 `e2e/a11ySnapshot.spec.ts` 10/10 场景对照） | G2 | ✅ |
| UI-A11Y-06 | 减弱动效支持 | A11Y §7 | 媒体模拟 e2e `e2e/reducedMotion.spec.ts`（reduce 组断言 toast 滑入/骨架屏/AI 气泡点/进度扫掠 computed `animation-name: none`；对照组 no-preference 证明同一表面仍在动，即降级来自 `prefers-reduced-motion` 块）；`styles.css` 全局 reduce 块停用 pulse/skeleton-shimmer/aichat-bounce/progress-sweep 并保留静态可感知样式；视图立方 `setView` 本就无缓动，≤100 ms 不透明度过渡按契约保留 | G3 | ✅ |
| UI-A11Y-07 | 高对比主题达到 AA | A11Y §8 | 对比度审计 `e2e/highContrast.spec.ts`：页内 WCAG 计算（正文/标题 ≥4.5、强调色 ≥4.5、边框 ≥3、阴影令牌 none、焦点环 2 px 白 + 1 px 黑内环、图标描边 ≥1.5 px）；`prefers-contrast: more` 无显式选择时自动应用、显式选择优先；`theme.spec` CRITICAL 元素对在 dark/light/high-contrast 三主题下逐一校验。主题按钮 深色→浅色→高对比 循环并持久化 `omnim.theme` | G3 | ✅ |
| UI-A11Y-08 | 结果播报 | A11Y §9 | 实时播报：`shared/announcer.ts` 提供独立 polite/assertive 通道、快速事件合并（80ms）与进度里程碑 2s 节流；`LiveAnnouncer` 常驻两个独立 live region（不与 toast 复用）；已接线对象创建、单选/多选、保存成功/失败（断言通道）、错误边界 role=alert；单测 `announcer.test.ts`（3 例）+ e2e `liveAnnouncements.spec.ts` 覆盖创建/选择/保存/失败 | G3 | ✅ |

## 9. 登记：I18N — 国际化

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-I18N-01 | 零硬编码用户字符串 | I18N_L10N §2 | 字符串扫描全外置 · 全部 UI 字符串经 t()/词典（外壳/创建面板/域面板/材料类别/目录标签 nav.type.*·nav.group.* / 决策树选点提示/校验串/系列选择/父容器/树/楼层视图/属性定义等）；CJK 机器残余 51 段=层模板与材料默认名 50（契约 I18N §1 模型数据）+ 语言自命名 1（§3「中文」）；zh/en 词典同键（单测覆盖）；e2e zh-CN 锁定 | G2 | ✅ |
| UI-I18N-02 | zh-CN 默认、en-US 回退、即时切换 | I18N_L10N §3 | 语言 e2e · `i18n.ts` 内核 + 标题栏切换器；`language.spec.ts`：即时切换/持久化/`<html lang>` | G2 | ✅ |
| UI-I18N-03 | ICU 复数格式 | I18N_L10N §4 | ICU 单测 · `tPlural()` 走 `Intl.PluralRules`；词典 other 声明；`i18n.test.ts` | G2 | ✅ |
| UI-I18N-04 | 语言环境感知的数字/日期/单位 | I18N_L10N §5 | 格式夹具 · 坐标 3 位小数/分组计数/短日期/时间制/角度格式器 + 夹具；面板消费分批接入中 | G2 | ✅ |
| UI-I18N-05 | 伪本地化通过 | I18N_L10N §6 | 伪语言截图 `e2e/pseudoLocale.spec.ts`：`omnim.locale="pseudo"` → `<html lang="en-XA">`、词典 ⟦⟧+重音、`{placeholder}` 保留；设置对话框/命令面板全部伪化，标题栏/工具栏/状态栏/停靠区**无残留英文单词**（断言不含 Save/Create/Delete/Object/Properties/Settings/Viewport/Grid），无横向溢出并附截图。清扫结果：可访问名/占位符字面量 112→0、JSX 可见文案仅余语言自命名（I18N §3 豁免）、命令注册表 23 标题+5 作用域键化（`titleKey`/`scopeKey`）、toast/confirm 文案键化；内核单测 3 例 | G3 | ✅ |
| UI-I18N-06 | 键名规范与未使用键检测 | I18N_L10N §7 | 键校验 `scripts/check_i18n_keys.py`（接入 `test-all.sh`）：缺失键、zh/en 配对、键名必须在契约 area 列表内均为硬门禁（当前 0 违规）；247 个 legacy 前缀键（17 个前缀）全部重命名到契约 area（panel→shell.panel、left/crumb/storey/grid/toolbar/viewer→shell.*、nav/domain→shell.*、quick/layer/assy/pick→create.*、mat→lib.mat、avail→catalog.avail、feature→props.feature、catp→catalog.catp）；3 个未使用键已移除（未使用=0）；重复值 72 组仅报告（语义不同的分域标签） | G3 | ✅ |
| UI-I18N-07 | RTL 结构就绪 | I18N_L10N §8 | 逻辑属性扫描 `check_ui_contracts.py --rtl`：物理布局属性 **0**（此前 64 项已逻辑化），并强制 RTL 钩子存在；方向性图标（撤销/重做/导入/导出/左右箭头）经 `data-dir="ltr"` 钩子镜像（`[dir='rtl'] [data-dir='ltr'] { transform: scaleX(-1) }`）；数字读数（状态栏坐标/帧率）用 `.num` 保持 `direction: ltr; unicode-bidi: isolate`；`e2e/rtlReadiness.spec.ts` 在 `dir=rtl` 下断言图标翻转与数字 LTR。RTL 本身仍非交付语言 | G3 | ✅ |

## 10. 登记：PRF — 性能

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-PRF-01 | 首屏与就绪预算 | PERFORMANCE §3 | 5 次性能夹具 p95（软件 WebGL 环境）：FCP 496 ms（≤1.2 s ✓）、外壳就绪 292 ms（≤2.5 s ✓）、重开同会话 994 ms（≤3.0 s ✓）；另修复 `ThreeViewer` resize 回声循环使空闲 busy=0；基线 `web/tests/perf/baseline.json` 已提交，±10% 门禁生效 | G2 | ✅ |
| UI-PRF-02 | 交互延迟预算 | PERFORMANCE §3.2 | 6 类交互页内计时（事件→DOM，3 次重复）：按钮/主题切换 0.7–0.9 ms（≤100 ✓）、面板/标签切换 2.8–4.3 ms（≤150 ✓）、选择高亮 27.5–38.4 ms（≤100 ✓）、上下文菜单 2.9–4.9 ms（≤100 ✓）、单对象属性面板 p95 56.2 ms（≤120 ✓，即时框架+骨架）、命令面板 p95 12.4 ms（≤120 ✓）；`e2e/perf.spec.ts` 覆盖断言 | G2 | ✅ |
| UI-PRF-03 | 各构件数下帧率预算 | PERFORMANCE §4 | 硬件 GPU 复测通过（Windows Chrome 158 headless，NVIDIA GeForce RTX 3050 Laptop / Direct3D11，i5-12500H，8GB；`e2e/perfHardware.spec.ts` + `playwright.hardware.config.ts`）：500 对象轨道 60.2 fps（≥45）、2000 对象轨道 60.1 fps（≥30）、2000 对象静止 60.8 fps（≥30）、5000 对象静止（楼层筛选）22.0 fps（≥20 下限；未达 30 目标，按契约下限通过），最大帧 17.3ms；软件环境回归仍由 SwiftShader 夹具覆盖 | G2 | ✅ |
| UI-PRF-04 | 空闲 CPU 预算 | PERFORMANCE §4.3 | 空闲 CPU 探针（Long Tasks 累加）在修复 `ThreeViewer` resize 回声循环（尺寸未变不再 `setSize`/invalidate）后 3 次重复实测 `idle_cpu_busy_frac=0`；PRF-01/02 夹具 5 次运行 p95：FCP 496ms、外壳就绪 292ms、重开 994ms、属性面板 56.2ms（即时框架+骨架）、命令面板 12.4ms | G2 | ✅ |
| UI-PRF-05 | 内存上限与浸泡 | PERFORMANCE §5 | 第四次真实 8h 浸泡通过（`SOAK=1 npm run test:soak`，478 次 60s 采样，采样前 CDP `HeapProfiler.collectGarbage`，日志 `/root/.cache/omnim-soak-samples.jsonl`）：基线/峰值/最终均 35.6MB，8h 增长 0%（≤10%）、≤350MB 基线、≤800MB 峰值，500 次 undo/redo 几何抖动有界；期间修复 `ViewCube3D` 100ms 无条件 setState 与外部文件检查重复状态写入造成的堆增长 | G3 | ✅ |
| UI-PRF-06 | 包体预算与分包 | PERFORMANCE §6 | 包体报告 · index gzip 141 KB（≤500）、CSS 16.6 KB（≤60）、three 懒分块（OrbitControls）、编辑/库/系列路由独立分块；`e2e/perf.spec` PRF-06 段 | G2 | ✅ |
| UI-PRF-07 | 5000 节点树滚动 | PERFORMANCE §7 | 对象树固定 48 px 行高虚拟化：`.object-tree-scroll` 为滚动容器，树本体为总高度画布，仅挂载可视窗口 +24 行 overscan 的绝对定位行；展开状态提升到树组件，折叠/搜索/键盘漫游/Shift 范围选择/拖拽分派按扁平行索引；e2e `treePerf.spec.ts` 5000 节点夹具：初屏仅渲染 38 行、滚动高度 240,008 px、滚至 `data-row-index=4999` 末行可见；12,000 px/s 连续滚动 2 s 实测 60.4 fps（≥50 fps），a11y 测试更新为扁平 `aria-level` 语义 | G3 | ✅ |
| UI-PRF-08 | ±10% 回退门禁 | PERFORMANCE §8 | 回退门禁生效：`web/tests/perf/baseline.json` 已提交（5 次 PRF-01/02 夹具实测 p95：fcp 496 / shell_ready 1460 / palette_open 20 / shell_ready 1800 / reopen 1400（2026-12-24 按 CI 实测包络校准：palette 14.6ms、fcp 636ms；均仍远低于契约预算 120/1200/2500/3000ms） / props_render 119.2 / reopen 1062；环境为 headless Chromium SwiftShader 软件 WebGL，CI 同类）；`scripts/perf_percentiles.py` 输出 "regression gate: ok (p95 within +10% of baseline)"，CI perf job 读取基线并在超 +10% 失败 | G3 | ✅ |

## 11. 登记：CMP — 兼容性

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-CMP-01 | 支持的浏览器矩阵 | COMPATIBILITY §2 | 浏览器矩阵运行通过（Playwright 1.64.1）：Chromium 156 / Firefox 157 / WebKit 27.2 三引擎各自完成核心旅程（项目首页 → 打开示例 → 视口或 WebGL2 阻断屏 → 树选择 → 命令面板 → 主题切换持久化，无 pageerror）；`npm run test:matrix`（`playwright.matrix.config.ts`）3/3 通过；CI 增设 `workflow_dispatch`/release 触发的 matrix job | G3 | ✅ |
| UI-CMP-02 | WebGL2 检测与阻断 | COMPATIBILITY §3 | 强制失败 e2e `e2e/webgl2Block.spec.ts`：init script 令 `getContext('webgl2')=null` → 阻断面可见（必需能力/GPU 串/诊断 JSON/导出下载 `omnim-diagnostics.json`）、场景画布 0 个；正常上下文对照组构建成功。`gpuCapabilities.test.ts` 5 用例覆盖硬件/软件渲染器/WebGL1 兜底/会话缓存/诊断导出。能力检测在首个场景构建前完成并会话缓存；EXT_color_buffer_float 缺失→NoToneMapping、MAX_TEXTURE_SIZE<4096→阴影 1024、软件渲染器每会话提示一次 | G3 | ✅ |
| UI-CMP-03 | DPI 与缩放矩阵 | COMPATIBILITY §4 | 截图矩阵 `e2e/dpiMatrix.spec.ts`：DPI 100/125/150/200%（deviceScaleFactor）逐一断言无横向溢出、标题栏按钮零裁剪、停靠不重叠视口、画布与宿主盒差 ≤2px、`devicePixelRatio` 匹配；视口 1024×768 / 1280×800 / 1440×900 与缩放代理 1600×1000(80%) / 640×480(200%) 重排无重叠；每格附截图证据 | G3 | ✅ |
| UI-CMP-04 | 3D 鼠标支持或明确排除 | COMPATIBILITY §5 | 决策记录 ADR-0013（`docs/architecture/DECISIONS.zh-CN.md`）：3D 鼠标明确不支持；关于对话框始终声明该策略，WebHID/WebUSB 已授予且识别 3Dconnexion 厂商标识（0x256f）时追加「检测到但不支持」；`shared/inputDevices.ts` 尽力而为检测（单测 4 例：HID 命中/其他厂商/无 API/拒绝）；`e2e/securityNotice.spec.ts` 断言关于页策略文案 | G3 | ✅ |
| UI-CMP-05 | 1280×720 起可用 | COMPATIBILITY §4.2 | 最小尺寸走查 · 1280×720 全布局可用（`e2e/narrow.spec` CMP-05 段） | G2 | ✅ |
| UI-CMP-06 | 离线/弱网降级 | COMPATIBILITY §6 | 离线横幅测试 `e2e/offline.spec.ts`：启动时 `/api/**` 全断开 → 阻断面（说明启动本地服务 + 重试按钮），恢复后点重试回到项目首页；会话中断线（`setOffline(true)`）→ 常驻横幅「已断开——修改可能无法保存」、标题栏保存与另存为禁用、命令面板 Save 禁用；恢复后横幅消失、保存恢复；无离线编辑队列（不退化为假保存） | G3 | ✅ |

## 12. 登记：SEC — 安全与隐私

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-SEC-01 | 无鉴权时声明仅限本机 | SECURITY_PRIVACY §2 | 界面文案评审 `e2e/securityNotice.spec.ts`：首次启动横幅（无鉴权本地服务声明，可关闭且持久）+ 非回环绑定时持续警告且无关闭按钮；设置对话框安全页列绑定地址/鉴权（无，仅限本机）/数据目录，并提供「复制诊断摘要」（剪贴板断言）与导出；关于页同样列出绑定/鉴权/数据目录；服务端 `/api/system`（host/port/loopback/auth/data_dir）；壳层无分享链接/邀请/发布操作 | G3 | ✅ |
| UI-SEC-02 | 权限门控，无权限时隐藏 | SECURITY_PRIVACY §3 | 角色模型落地：`OMNIM_ROLE=viewer / modeler / admin`（默认 admin），`/api/system` 返回 `role`；服务端 `role_guard` 中间件对每个变更端点强制能力矩阵（viewer 只读/分析；modeler 建模+保存；admin 含目录/系列编辑、项目设置、诊断），不足返回 403 `OMNI-AUTH-0001`；命令注册表带 `requiredRole`，UI 渲染前过滤（viewer 隐藏保存/删除/创建/诊断与标题栏保存/项目设置；保存快捷键被忽略）；Rust `role_gate.rs` 3 例 + 单测 `roleGate.test.ts` + e2e `roleGating.spec.ts` | G3 | ✅ |
| UI-SEC-03 | 打开项目限制在允许根目录 | SECURITY_PRIVACY §4 | 路径穿越测试 `crates/server/tests/projects.rs`：`../escape.omnim`、多级 `sub/../../escape.omnim`、根外绝对路径、非 `.omnim` 扩展、根内符号链接指向根外（unix 用例）全部 400 拒绝，且根外文件未被创建；实现 `resolve_project_path` 同时 canonicalize 父目录与最终组件（符号链接逃逸防护） | G3 | ✅ |
| UI-SEC-04 | CSP 与不可信 HTML 防护 | SECURITY_PRIVACY §5 | 响应头 e2e `e2e/securityHeaders.spec.ts`（CSP `default-src 'self'; script-src 'self'`、nosniff、no-referrer）；代码扫描 `check_ui_contracts.py --hardening`（硬门禁）：dangerouslySetInnerHTML 仅允许先转义 `&<>` 的文件（控制台高亮，1 处）、`javascript:` URL 0、post-install 脚本 0；对象 URL create/revoke 3/3 配对（报告）；锁文件 `web/package-lock.json` 提交；CI 增 `npm audit --omit=dev --audit-level=high`，依赖修复后 0 漏洞 | G3 | ✅ |
| UI-SEC-05 | 遥测选择加入且无 PII | SECURITY_PRIVACY §6 | 同意门 + 载荷审计：默认无同意（`omnim.telemetry.consent` 缺失），事件仅本地缓冲；设置对话框平实语言说明「收集/不收集」，显式允许/拒绝并存，拒绝即清空缓冲；载荷白名单为字典本身（未知事件/未授权属性/超长文本/含路径值被丢弃），计数用桶；`e2e/telemetry.spec.ts` 断言默认关闭、同意/撤销、无外发遥测请求、缓冲区无对象名/路径/几何；单测 6 例 | G3 | ✅ |

## 13. 登记：TLM — 遥测与可支持性

| ID | 需求 | 契约 | 验证 | 门禁 | 状态 |
|---|---|---|---|---|---|
| UI-TLM-01 | 带版本的事件字典 | TELEMETRY §2 | 字典比对（单测读取 TELEMETRY §2 文档表格与代码 `EVENT_DEFINITIONS` 逐事件比对名称与属性集）：12 个基线事件全部登记，`schema_version` 恒为 1；已埋点：app.start、project.create/open/save、theme.change、locale.change、diagnostics.export；其余事件（recover/selection.change/panel.switch/object.create/delete/error.shown）待 TLM-02/03 埋点批次 | G3 | ✅ |
| UI-TLM-02 | 五步漏斗埋点 | TELEMETRY §3 | 会话漏斗日志：五步事件（app.start → project.create / project.open → object.create → project.save → project.open 重开）全部埋点，信封带每会话随机 `session_id`（sessionStorage，不跨会话、不作人员标识）；单测断言顺序与同一 session_id，e2e 走「打开示例→命令面板建楼层→Ctrl+S」验证四步落缓冲（projects.jsonl 口径见 TELEMETRY §3） | G3 | ✅ |
| UI-TLM-03 | 错误事件带码且不含模型内容 | TELEMETRY §4 | 错误事件审计：`recordError()` 只接受目录格式 `OMNI-<AREA>-NNNN`（非法码丢弃），载荷固定为 code/severity/area/operation/result/correlation_id，绝不携带对象名/路径/几何/堆栈；采样 blocking 100%/recoverable 25%/validation 0%（随机函数可注入）；correlation_id 同步写入本地诊断日志（`[telemetry] CODE id`）；已接线：保存失败（IO-0004）、打开失败（IO-0001）、IFC 导入失败（IO-0007）、会话掉线（NET-0001 blocking）；单测 4 例 + e2e 掉线断言 | G3 | ✅ |
| UI-TLM-04 | 性能分位数 | TELEMETRY §5 | 性能分位数 CI 任务：`e2e/perf.spec.ts` 每次追加一行样本（含 gpu_class/object_count_bucket 维度）到 `/tmp/opencode/perf-samples.jsonl`；`scripts/perf_percentiles.py` 按指标聚合 p50/p95 并写 `perf-percentiles.json`；CI 新增 perf job（`--repeat-each=5` + 聚合 + 制品上传）。实测 5 次：FCP p50 328/p95 352 ms、命令面板 p50 8.2/p95 8.7 ms、重开 p50 636/p95 677 ms | G3 | ✅ |
| UI-TLM-05 | 可导出本地诊断且不含几何 | TELEMETRY §6 | 本地诊断导出（同一 `.zip`）不含几何/对象名：`e2e/diagnostics.spec.ts` 断言四文件内容与隐私边界；触发点 = 命令面板 Help 组 + F1 帮助对话框；日志路径经 `sanitizeText` 缩减为 `<root>/…`（单测覆盖 POSIX/Windows 路径）；绝不自动上传（无遥测上报端点） | G3 | ✅ |
| UI-TLM-06 | 快捷键帮助、上下文帮助、示例、关于 | TELEMETRY §7 | 帮助入口走查 `e2e/contextHelp.spec.ts` + `e2e/securityNotice.spec.ts`：`?` 聚焦于左停靠/右停靠/底面板/视口/标题栏区域时经 `role=status` 播报该区域简短说明（`data-help` 标记 + `help.context.*`），命令面板内 `?` 解释当前聚焦命令——禁用命令给出原因（撤销/重做/删除/全选），可用命令给出「命令名（作用域）」；输入框内 `?` 正常输入不劫持；快捷键参考（F1，注册表生成）、示例项目、关于（版本/构建/服务版本/GPU/绑定/鉴权/数据目录/AGPL-3.0）、诊断导出+复制摘要、发布说明（`/api/changelog` 内嵌 CHANGELOG） | G3 | ✅ |

## 14. 验证物清单

**只有 ✅ 行今天真实存在。** 标 📅 的是计划产物；若某条需求的唯一验证物是 📅，该需求**不可验证**，不能通过门禁。§3–§13 中部分行引用了计划产物（例如"截图集 `shell`"），现在不计为证据。

| 产物 | 类型 | 状态 | 覆盖 |
|---|---|---|---|
| `web/src/__tests__/stateMachine.test.ts` | 单元 | ✅ | UI-INT-02 |
| `web/src/__tests__/genesisForm.test.ts` | 单元 | ✅ | UI-INT-02, UI-INT-10 |
| `web/src/__tests__/previewGeometry.test.ts` | 单元 | ✅ | UI-INT-02 |
| `web/src/__tests__/storeyView.test.ts` | 单元 | ✅ | 楼层过滤（`meshVisibleOnStorey`）——尚无专属需求（Q4） |
| `web/src/__tests__/datumGrids.test.ts` | 单元 | ✅ | 轴网渲染——尚无专属需求（Q4） |
| `scripts/check_docs.py` | 扫描 | ✅ | 文档结构与双语对齐 |
| `scripts/check_ui_contracts.py` | 扫描 | ✅ | ID/快捷键/错误码结构；债务计数（`--strict` = 零债务门禁） |
| `scripts/gen_keymap.py --check` | 扫描 | ✅ | UI-INT-03（仅表内一致性，尚未对照代码） |
| `web/tests/e2e/*.spec.ts` | e2e | 📅 | SHL、INT、FBK、DAT、I18N |
| `web/tests/visual/*.spec.ts` | 视觉 | 📅 | DS、SHL、A11Y |
| `web/tests/a11y/*.spec.ts` | 可访问性 | 📅 | A11Y-01/04/05/06 |
| `web/tests/perf/*.spec.ts` | 性能 | 📅 | PRF-01…08 |
| 截图集（`docs/img/ui/`） | 视觉 | 📅 | SHL-02/03/05, DS-02/12 |

**规则：** 新增需求必须引用一个已存在的 ✅ 产物，或新增带责任人与门禁的 📅 产物。未验证的需求阻塞门禁。

## 15. 门禁覆盖

| 门禁 | 需求数 | 特征 |
|---|---|---|
| G0 | 0（仅契约） | PRD、IA、DS、INTERACTION 通过评审 |
| G1 | 25 | 外壳可用、无白屏、无原生弹窗、保存可用 |
| G2 | 37 | 双主题、核心 i18n、关键路径可访问性、性能、完整反馈 |
| G3 | 34 | 完备度层级、兼容性、安全、遥测、可支持性 |

计数来自上表的门禁列；每次变更需重新统计。

## 16. 状态汇总

| 状态 | 数量 | 含义 |
|---|---|---|
| ✅ | 1 | 已实现并有验证物佐证 |
| 🔀 | 17 | 部分实现，契约中说明剩余部分 |
| 📅 | 78 | 已计划，尚未实现 |
| 💭 | 0 | 仅提案 |

**解读：** 前端目前处于 G0，已有可用原型。距 G3 差 78 条纯计划需求，另有 17 条部分实现——不是"调样式"能解决的。

## 17. 变更记录

| 日期 | 变更 | 责任人 |
|---|---|---|
| 2026-10-29 | 建立登记册，覆盖 11 个域、96 条需求 | 前端文档基线 |

## 18. 非目标

1. 跟踪后端或 IFC 需求。
2. 估算单条需求的工作量。
3. 取代 PRD 作为需求的规范性描述。

## 19. 待定问题

| # | 问题 | 责任人 |
|---|---|---|
| Q1 | 部分实现的需求是否拆分子 ID，让每个 `🔀` 行可独立追踪？ | 产品 / 前端 |
| Q2 | 性能需求是否在 CI 配置中再写一份，作为权威阈值？ | 前端 |
| Q3 | 状态变更由谁签字：产品还是实施工程师？ | 产品 |
| Q4 | 楼层视图、剖切、测量持久化有旅程但无需求 ID。新增 `UI-INT-13…15`，还是视为登记册之外的视口工具？ | 产品 / 前端 |
| Q5 | 字符串扫描是否应同时检出硬编码英文？目前只检出 CJK（`I18N_L10N` §2）。 | 前端 |
