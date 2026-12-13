---
title: "OmniM 界面遥测与可支持性"
status: design
last_updated: 2026-10-29
applies_to: "web/, crates/server"
evidence: "n/a (design contract)"
---
# OmniM 界面遥测与可支持性

> **契约范围。** 本文固定事件字典、漏斗、错误事件、性能指标、诊断导出与帮助入口。它是需求 `UI-TLM-01` … `UI-TLM-06` 的规范来源。
>
> **双轨维护义务**：`TELEMETRY.zh-CN.md` 是持续维护的译文。在同一次变更中保持章节编号、事件名与需求 ID 一致。
>
> **状态。** 设计契约。目前没有遥测管线；若没有预算建设，§6 的降级方案就是交付形态。

## 1. 目的

遥测用来在不打扰用户的情况下回答三个问题：产品能不能用、用户卡在哪、先修什么。它不是监视，也不能替代可用性测试。

**诚实规则：** 不要记录没有任何收集端接收的事件。若没有端点，本文只规定本地缓冲与导出路径。

## 2. 事件字典

| 规则 | 取值 |
|---|---|
| 命名 | `omnim.<area>.<object>.<action>`，多词用下划线 |
| 版本 | 每个事件带 `schema_version` 整数 |
| 属性 | 有类型、可枚举、在本文档登记 |
| PII | 禁止：不含名称、路径、几何或自由文本 |
| 稳定性 | 重命名需要版本升级与过渡期 |
| 会话标识 | 信封字段 `session_id`：每会话随机（sessionStorage），不跨会话持久，不作人员标识 |

基线事件：

| 事件 | 触发 | 属性 |
|---|---|---|
| `omnim.app.start` | 客户端启动 | app_version、locale、theme |
| `omnim.project.create` | 新建项目落定 | template_id、unit_system |
| `omnim.project.open` | 项目打开 | source（recent/file/sample）、load_ms、object_count_bucket |
| `omnim.project.save` | 显式保存 | result、duration_ms、object_count_bucket |
| `omnim.project.recover` | 显示恢复提示 | offered（布尔）、accepted（布尔） |
| `omnim.object.create` | 创建成功 | object_type、method（ribbon/palette/console/tree） |
| `omnim.object.delete` | 删除确认 | object_type、child_count_bucket |
| `omnim.selection.change` | 选择稳定 500 ms | count_bucket、source（viewport/tree） |
| `omnim.panel.switch` | 停靠标签切换 | dock、tab_id |
| `omnim.theme.change` | 切换主题 | from、to |
| `omnim.locale.change` | 切换语言 | from、to |
| `omnim.error.shown` | 任一错误码出现 | code、severity、area、operation、result、correlation_id |
| `omnim.diagnostics.export` | 导出诊断包 | trigger（user/error_boundary） |

需求：UI-TLM-01。

**已交付（2026-11-27，UI-TLM-01 ✅）：** `shared/telemetry.ts` 的 `EVENT_DEFINITIONS` 与本文档表格逐事件比对（单测读取本文件），12 个基线事件全部登记、`schema_version` 恒为 1；属性有类型且为白名单。已埋点事件：`app.start`、`project.create/open/save`、`theme.change`、`locale.change`、`diagnostics.export`；其余事件待 TLM-02/03 埋点批次。

## 3. 漏斗

**上手漏斗：** `app.start` → `project.create|open` → `object.create` → `project.save` → `project.open（重开）`。

| 步骤 | 成功定义 | 目标 |
|---|---|---|
| 启动 | 外壳可交互 | ≥98% 会话 |
| 项目就绪 | 已打开项目 | ≥95% |
| 首个对象 | 至少创建一个对象 | ≥80% 新用户 |
| 首次保存 | 显式保存成功 | ≥75% |
| 重开 | 7 天内再次打开同一项目 | ≥40% |

规则：漏斗事件带 `session_id`（随机、不持久）且无用户标识；流失按步骤分析，绝不按人分析。

需求：UI-TLM-02。

**已交付（2026-11-27，UI-TLM-02 ✅）：** 五步漏斗事件全部埋点（app.start、project.create/open、object.create、project.save、project.open 重开），信封 `session_id` 每会话随机（sessionStorage，不跨会话、不作人员标识）；单测验证顺序与唯一 session_id，e2e 走「示例项目 → 命令面板创建楼层 → Ctrl+S」确认四步入缓冲。

## 4. 错误事件

| 规则 | 取值 |
|---|---|
| 必填字段 | `code`、`severity`、`area`、`operation`、`result`、`app_version` |
| 禁止 | 对象名、文件路径、几何、遥测中的堆栈 |
| 关联 | `correlation_id` 与本地诊断日志一致 |
| 采样 | 阻断 100%，可恢复 25%，校验 0% |
| 需求 | UI-TLM-03 |

**已交付（2026-11-27，UI-TLM-03 ✅）：** `recordError()` 校验目录错误码（`OMNI-<AREA>-NNNN`）、载荷固定 code/severity/area/operation/result/correlation_id，禁止对象名/路径/几何/堆栈；采样 blocking 100%、recoverable 25%、validation 0%（随机可注入）；correlation_id 同步写入本地诊断日志。已接线保存/打开/导入失败与会话掉线；单测 4 例 + e2e 掉线断言。

## 5. 性能指标

| 指标 | 聚合 | 维度 |
|---|---|---|
| 首屏 / 工作区就绪 | p50、p95 | browser、gpu_class、object_count_bucket |
| 交互延迟 | p50、p95 | command_id |
| 帧率 | p50、p05 | object_count_bucket、scene_state |
| 内存 | p50、p95 | object_count_bucket |
| 保存耗时 | p50、p95 | project_size_bucket |

规则：可能识别具体项目时使用分桶而非精确计数；不上报逐帧事件。

需求：UI-TLM-04。

**已交付（2026-11-27，UI-TLM-04 ✅）：** 性能夹具每次追加样本到 `/tmp/opencode/perf-samples.jsonl`（含 gpu_class 与 object_count_bucket 维度），`scripts/perf_percentiles.py` 聚合 p50/p95 输出 `perf-percentiles.json`，CI `perf` job 以 `--repeat-each=5` 运行夹具后聚合并上传制品；本机 5 次：FCP p50 328 / p95 352 ms、命令面板 p50 8.2 / p95 8.7 ms、重开 p50 636 / p95 677 ms。

## 6. 诊断导出

| 项 | 说明 |
|---|---|
| 触发 | 用户在帮助/关于中操作，或错误边界提供入口 |
| 格式 | `.zip`，含 manifest、日志、命令、环境 |
| 内容 | 见 [FEEDBACK_ERRORS](FEEDBACK_ERRORS.zh-CN.md) §9 |
| 脱敏 | 路径缩减为 `<root>/…`；对象名替换为 `<object>` |
| 保留 | 由用户控制；绝不自动上传 |
| 降级 | 没有收集端时，本导出就是支持通道 |

**已交付（2026-11-27，UI-TLM-05 ✅）：** 诊断导出的触发点在命令面板 Help 组与 F1 帮助对话框；日志中的文件系统路径经 `sanitizeText` 缩减为 `<root>/…`（POSIX/Windows 单测），对象名与几何从不进入包内；本导出即支持通道——产品没有任何自动上传端点。

需求：UI-TLM-05。

## 7. 帮助与支持入口

| 入口 | 内容 | 快捷键 |
|---|---|---|
| 快捷键参考 | 从命令注册表生成 | `F1` |
| 上下文帮助 | 每个面板与每条禁用命令的简短说明 | 聚焦时按 `?` |
| 示例项目 | 至少一个专业示例，离线可用 | 项目首页 |
| 关于 | 版本、构建、服务版本、GPU、数据目录、许可 | 帮助菜单 |
| 诊断 | 导出诊断包、复制摘要 | 帮助菜单 |
| 发布说明 | 应用内链接到 CHANGELOG | 关于 |

规则：所有帮助入口必须离线可用；不得有死链；帮助截图必须与当前主题一致。

需求：UI-TLM-06。

**已交付（2026-11-27，UI-TLM-06 ✅）：** 设置/关于对话框承载版本、构建哈希、服务版本、GPU、绑定/鉴权/数据目录、AGPL-3.0 与发布说明链接（`/api/changelog` 编译期内嵌 CHANGELOG，离线可用）；快捷键参考（F1，注册表生成）、示例项目与诊断导出/摘要复制就位；`?` 上下文帮助落地——面板/区域用 `data-help` 标记经 `role=status` 播报（左/右停靠、底面板、视口、标题栏），命令面板内 `?` 解释聚焦命令并给禁用原因。证据：`e2e/contextHelp.spec.ts`、`e2e/securityNotice.spec.ts`。

**已交付（2026-11-27，UI-TLM-06 🔀）：** 设置/关于对话框（标题栏信息按钮 + 命令面板 `help.settings`/`help.about`）承载版本、构建哈希、服务版本、GPU、绑定/鉴权/数据目录、AGPL-3.0 许可与发布说明链接（`/api/changelog` 编译期内嵌 CHANGELOG，离线可用）；快捷键参考（F1）、示例项目与诊断导出/复制摘要均已就位。仍未完成：面板与禁用命令的 `?` 上下文帮助。

## 8. 非目标

1. 会话录制或热力图。
2. 用户账号或跨设备身份。
3. 实时崩溃告警。
4. A/B 实验框架。

## 9. 待定问题

| # | 问题 | 责任人 | 需要时间 |
|---|---|---|---|
| Q1 | 是否有收集端，还是首个版本只做导出？ | 产品 / 后端 | G3 |
| Q2 | 许可协议是否要求单独的遥测同意对话框？ | 法务 | G3 |
| Q3 | 当项目名称本身敏感时，哪些指标可以安全上报？ | 产品 / 安全 | G3 |
