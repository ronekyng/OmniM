---
title: "OmniM phase-9 支持运行手册"
status: current
last_updated: 2026-12-25
applies_to: "web/, crates/server"
evidence: "RELEASE_CHECKLIST §4–§5；phase-9 发布（develop ae0b50c / tag phase-9）"
---
# OmniM phase-9 支持运行手册

> 依据 [RELEASE_CHECKLIST §4](RELEASE_CHECKLIST.zh-CN.md) 与 §5 编写；配套发布说明见 [RELEASE_NOTES_PHASE_9](RELEASE_NOTES_PHASE_9.zh-CN.md)。

## 1. 工单必填信息

| 字段 | 来源 |
|---|---|
| 应用版本 / 构建哈希 | 设置 → 关于（`__APP_VERSION__` / `__BUILD_HASH__`） |
| 服务端版本 | 设置 → 关于 / `GET /api/health` |
| 操作系统、浏览器、GPU 渲染器 | 设置 → 关于 / `environment.json` |
| 错误码 | 错误弹窗/诊断包 `commands.json`/`logs.txt` |
| 项目对象数与依赖报告 | 状态栏/`GET /api/project/dependencies` |

> 规则：未经用户同意且数据非机密时，支持不得索取项目文件；优先索取脱敏诊断包。

## 2. 场景处置

| 场景 | 第一步 | 升级处理 |
|---|---|---|
| 应用无法启动 | 检查服务可达性（`GET /api/health`）、`OMNIM_PORT`、`OMNIM_PROJECTS_DIR`、`OMNIM_PROJECT` | 索取诊断包；检查端口占用与非回环绑定警告 |
| 模型加载失败 | 检查模式版本（`mode_version=1`）、缺失依赖报告、快照目录 `.omnim.snapshots/` | 索取项目副本与依赖清单；先备份 `<name>.omnim.bak` |
| 保存失败 | 查看错误码：`OMNI-IO-0008` 外部变更、`OMNI-IO-0005` 路径越界、`OMNI-IO-0004` 写入失败；检查权限/磁盘 | 索取诊断包 + 服务端日志；外部变更使用“重新加载”或“另存为…” |
| 崩溃或白屏 | 定位面板/路由错误边界提示；记录最后操作；必要时用 `?` 上下文帮助确认区域 | 索取诊断包与脱敏日志；用示例项目复现 |
| 渲染异常 | 检查 WebGL2 能力、GPU 渲染器与软件渲染警告 | 对照 [COMPATIBILITY](../specification/ui/COMPATIBILITY.zh-CN.md) §2；3D 鼠标/移动端不支持说明 |
| 性能回退 | 询问对象数（是否 >5000）、浏览器、GPU 等级、是否软件渲染 | 对照 `web/tests/perf/README.md` 基线与 `scripts/perf_percentiles.py`；必要时运行浸泡/硬件夹具 |
| 权限不足（403） | 确认 `OMNIM_ROLE`（`viewer/modeler/admin`）与当前操作所需角色 | 提示调整角色或切换账号环境；错误码 `OMNI-AUTH-0001` |
| 遥测隐私问题 | 确认设置 → 常规中的遥测同意状态（默认关闭） | 关闭后清空缓冲；诊断导出不含几何/对象名 |
| AI 计划没有执行或被禁用 | 确认已配置 `AMIR_PROVIDER`/`AMIR_API_KEY`/`AMIR_MODEL`（未配置返回 `501`/`502`）；检查预览中的 `issues`、`can_apply` 与显式“应用计划”操作；引用修正见 `repairs` | 索取计划预览截图/错误码与诊断包；若为模型提供方错误检查 `502` 详情；本地指南检索可用 `AMIR_RAG=0|false|off` 关闭 |
| 等高线提取失败或结果为空 | 确认目标 id 是 `TerrainModel`，`interval` 为有限正数；确认地形高程范围内存在高程层（`POST /api/terrain/{id}/contours`） | `404` 检查地形对象；`400` 修正参数；范围内无层返回 200 空结果；重复调用会追加新对象，可单步撤销或删除既有 `ContourLine` |
| BOM 体积/质量为空或与旧版不同 | 检查是否为表面对象（TerrainModel 体积为 null）、材质密度是否可解析、`total_mass_kg` 仅在所有有体积行都有质量时为值；`total_volume_m3` 为精确网格合计，包围盒合计读 `total_bbox_volume_m3` | 索取 BOM 响应与材质配置；确认对象网格非空/非退化；向用户说明字段语义变更 |

## 3. 合成工单演练记录

| 日期 | 场景 | 输入 | 结果 |
|---|---|---|---|
| 2026-12-25 | 保存失败 + 外部变更恢复 | 拦截 `/api/project/save` 返回 500；修改项目文件触发只读横幅（发布 CI 回归） | 四段式错误 `OMNI-IO-0004` 正常展示；外部变更 → Reload / Save as… 恢复（`e2e/errorDetails.spec.ts`、`e2e/externalChange.spec.ts`） |
| 2026-12-25 | AI 计划预览与人在回路 | 示例项目请求“create wall and column”、缺失目标删除、低置信度计划 | 预览不自动改模型；显式 Apply 才创建；缺失目标 Apply 禁用并显示 `not_found`；低置信度警告与 Discard；引用修正/来源/智能体归属可见（`e2e/aiPlan.spec.ts`、`e2e/axe.spec.ts`） |
| 2026-12-25 | 等高线提取异常与撤销 | 山丘地形 `interval=1`、无高程层地形、非法 `interval`、缺失/非地形 id，及撤销重做 | `ContourLine` 属性完整；单步撤销移除整批并重做恢复；空结果 200；非法参数 400；缺失/非地形 404；默认落盘可读回（`crates/server/tests/civil.rs`、`crates/model/src/civil.rs`） |

## 4. 已知问题登记（KI）

| ID | 摘要 | 影响 | 影响版本 | 临时方案 | 目标修复 | 责任人 |
|---|---|---|---|---|---|---|
| KI-2026-01 | ACR/VPAT 外部可访问性签核未完成（phase-9 沿用 phase-8 草稿） | 无临时方案（不影响日常使用） | phase-8、phase-9 | 参考 [ACR/VPAT 草稿](ACR_VPAT_PHASE_8_DRAFT.zh-CN.md) 与人工读屏记录；新增 AI 预览由双主题 axe 审计覆盖 | 下个次要版本前完成产品/法务签字 | 产品 / 无障碍 |
| KI-2026-02 | 5000 对象静止帧率 22 fps（≥20 契约下限，未达 30 目标） | 有（大数据量场景帧率偏低） | phase-8、phase-9 | 使用楼层筛选减少可见对象；升级硬件 GPU | 实例化/渲染批次优化 | 前端 |
| KI-2026-03 | 阶段 8 领域剩余范围：8-1 完整 IFC/MEP 与宿主墙重剪、8-2 路线/纵断面持久对象、8-3 管件特征模板/元件序列与 P&ID 未交付（8-2-S1 等高线已于 2026-12-25 交付） | 无（按能力矩阵范围使用即可） | phase-8、phase-9 | 参考 [ROADMAP §5.2](../status/ROADMAP.zh-CN.md) 已交付切片 | 下一阶段按 Q7 决定排期 | 后端 / 产品 |
| KI-2026-04 | 性能基线取自 CI 软件渲染环境（硬件 GPU Windows Chrome 仅覆盖帧率复测） | 有（不同机型预算余量不同） | phase-8、phase-9 | 参考 [PERFORMANCE §4/§8](../specification/ui/PERFORMANCE.zh-CN.md) 预算与矩阵 | 参考机 B9 统一复测时更新基线 | 前端 |

## 5. 支持边界与升级路径

1. 本地单用户服务无鉴权，禁止将 `OMNIM_HOST` 绑定到非回环地址；非回环时安全横幅常驻。
2. 所有变更端点由服务端角色矩阵与允许根目录强制；界面隐藏仅为可用性，不作为安全边界。
3. 诊断包脱敏字段见 [TELEMETRY](../specification/ui/TELEMETRY.zh-CN.md) §7；严禁包含几何/对象名。
4. 工单关闭前确认：版本、环境、错误码、复现步骤、是否已备份（`<name>.omnim.bak` 或 `.omnim.snapshots/`）。
