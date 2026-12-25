---
title: "OmniM phase-8 发布说明"
status: current
last_updated: 2026-12-24
applies_to: "repo"
evidence: "main b0bfb5f / tag phase-8；G1 25/25、G2 37/37、G3 34/34"
---
# OmniM phase-8（2026-12-24）

> 依据 [RELEASE_CHECKLIST §2](RELEASE_CHECKLIST.zh-CN.md) 模板；对应 `main` 合并提交 `b0bfb5f` 与标签 `phase-8`。

## 亮点

- **前端产品化收口（7b）**：项目生命周期、产品级停靠外壳、主题/i18n、可访问性、错误反馈、数据完整性与性能预算全部过门禁；**G1 25/25、G2 37/37、G3 34/34**。
- **可度量、可回归的性能与内存**：按需渲染、5000 节点对象树虚拟化、CI 性能分位数门禁与 ±10% 回归基线；8 小时会话浸泡基线 35.6 MB、增长 0%。
- **领域能力基线（批次 8）**：生产级目录与材料标准、楼层标高/轴网/洞口、装配容器与 BOM、N 点管道路由与连接器、领域面板切片。

## 新增

- 项目首页与项目生命周期：新建/打开/最近/示例、保存/另存为、未保存变更三选一拦截、项目设置元信息（UI-DAT-01/02/03/06/07）
- 外部修改只读与恢复、打开时缺失依赖报告、破坏性操作命名快照（UI-DAT-08/09/10）
- 产品级外壳与设计系统：语义令牌、深色/浅色/高对比主题、双主题 AA 对比、30 个六态状态令牌、27 组件八态清单（UI-DS-02/03/04/05/07/10/11）
- 国际化：zh-CN/en-US 词典与即时切换、伪本地化诊断、硬编码清扫、键名规范与硬校验、RTL 结构就绪（UI-I18N-01..07）
- 可访问性：对象树/表格/标签/菜单/对话框语义与键盘、焦点管理、高对比、减弱动效、独立实时播报区域与人工读屏签收（UI-A11Y-01..08）
- 反馈与帮助：四段式带码错误、toast 分级、F1 快捷键参考、`?` 上下文帮助、诊断包导出与脱敏（UI-FBK-04/10、UI-TLM-05/06）
- 安全与隐私：仅限本机声明、`OMNIM_ROLE=viewer|modeler|admin` 角色门控、路径根/符号链接边界、CSP/安全头、遥测同意门（UI-SEC-01..05）
- 性能：5000 节点树虚拟化、命令面板/属性面板交互预算、运行时性能夹具与 CI 门禁、8h 内存浸泡（UI-PRF-01..08）
- 兼容性：WebGL2 能力门控、DPI/缩放矩阵、3D 鼠标策略、离线降级、Chromium/Firefox/WebKit 三引擎矩阵（UI-CMP-01..06）

## 变更

- 单用户本地服务默认角色为 `admin`；可通过 `OMNIM_ROLE` 降为 `modeler`/`viewer` 并按能力矩阵隐藏/拒绝变更操作
- 间距令牌统一到 4 px 刻度（`--space-1..6`），组件圆角/阴影全部走令牌
- 对象树在超过 5000 节点时只挂载可视窗口行；展开状态提升至树组件
- 属性面板选中即绘框架与骨架，数据随后到达
- 空出的任务分支在合并后删除；`main` 仅通过 `release/*` Merge commit 更新

## 修复

- Rust 构建兼容：CI 安装 `protoc`、固定 `CFLAGS=-std=gnu11`、修补 slvs 0.6.0 bindgen 与 clang 18 兼容
- 稳定性：BOM 集成测试不再依赖 HashMap 无序的目录首项；E2E CI 允许一次重试吸收偶发时序
- 内存：消除空闲期 `ViewCube3D` 每 100 ms 无条件 `setState` 与外部文件检查重复写状态导致的 8h 堆增长
- `ThreeViewer` resize 回声循环导致的空闲渲染；修复后空闲 CPU 占比为 0
- 性能门禁：丢弃第一次预热样本、按 CI 实测包络校准基线并输出失败指标注解

## 已知问题

- 见 [支持运行手册 §4](SUPPORT_RUNBOOK_PHASE_8.zh-CN.md)：`KI-2026-01` ACR/VPAT 外部签核待完成；`KI-2026-02` 5000 对象静止帧率为 22 fps（≥20 契约下限，未达 30 目标）；阶段 8 领域剩余能力见 [ROADMAP §5.2](../status/ROADMAP.zh-CN.md)。

## 兼容性

- 项目模式版本：`1`（与上一版本一致，无模式破坏）
- 服务端 API：与同 tag 客户端配套；新增只读/角色端点向后兼容
- 浏览器矩阵：Chromium（主参考）、Firefox、WebKit 三引擎本地矩阵通过（见 [COMPATIBILITY §2](../specification/ui/COMPATIBILITY.zh-CN.md)）
- 可访问性声明：见 [ACR/VPAT 草稿](ACR_VPAT_PHASE_8_DRAFT.zh-CN.md)（外部签核待完成）

## 升级说明

- **无需迁移**：项目文件模式未变；旧项目可直接打开。
- 若使用 `OMNIM_ROLE` 限制权限，请按角色矩阵配置；未设置时保持 `admin` 行为。
- 性能基线/CI 命令见 `web/tests/perf/README.md`；8h 浸泡运行方式见 `docs/specification/ui/PERFORMANCE.zh-CN.md` §5。
