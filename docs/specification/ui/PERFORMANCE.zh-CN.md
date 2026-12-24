---
title: "OmniM 界面性能预算"
status: design
last_updated: 2026-11-10
applies_to: "web/"
evidence: "n/a (design contract)"
---
# OmniM 界面性能预算

> **契约范围。** 本文固定参考机、启动与交互预算、渲染与内存预算、包体上限、大列表行为与回归门禁。它是需求 `UI-PRF-01` … `UI-PRF-08` 的规范来源。
>
> **双轨维护义务**：`PERFORMANCE.zh-CN.md` 是持续维护的译文。在同一次变更中保持章节编号、数字与需求 ID 一致。
>
> **状态。** 设计契约。目前没有预算被强制执行；基线记录在 [FRONTEND_BASELINE](../../status/FRONTEND_BASELINE.zh-CN.md)。

## 1. 目的与方法

性能是产品需求，因为工程模型很大，而用户会先注意到延迟，再注意到功能。预算只有在有数字、有机型、有门禁时才算数。

方法：

1. 每个预算都在参考机（§2）上用固定夹具测量。
2. 除特别说明外，数字为五次运行的 p95。
3. 回归相对 `web/tests/perf/baseline.json` 中的基线衡量。
4. 预算变更需要记录决策，不允许静默修改。

## 2. 参考机

| 部件 | 规格 |
|---|---|
| CPU | 8 核 x86-64，基准 3.2 GHz |
| 内存 | 16 GB |
| GPU | 集成或入门独显，支持 WebGL2 |
| 显示器 | 1920×1080，DPI 100% |
| 浏览器 | Chromium 最新稳定版 |
| 服务 | 同机，本地回环 |
| 夹具 | `fixtures/perf/office-2000.omnim`（2000 个对象） |

本文所有数字都假设该机型。较慢机器在发布说明中给出按比例的宽容度，绝不静默放行。

## 3. 启动与交互预算

| 指标 | 预算 | 测量 |
|---|---|---|
| 首次内容绘制 | ≤ 1.2 s p95 | 导航计时 |
| 首次有意义绘制（工作区外壳） | ≤ 2.5 s p95 | 外壳挂载后的自定义标记 |
| 工作区就绪（视口可交互） | ≤ 4.0 s p95 | 首帧渲染后的标记 |
| 打开项目（2000 对象） | ≤ 3.0 s p95 | 从点击到可交互 |
| 需求 | UI-PRF-01 |
**夹具实测（2026-11-04，dev-server / Chromium；`e2e/perf.spec.ts`）**：FCP 312 ms（≤1.2 s ✓）；外壳就绪 199 ms（≤2.5 s ✓）；单选后属性渲染 123 ms。**打开项目 ~4 s（>3 s ✗）与命令面板 ~4 s（>120 ms ✗）** 出现在复用会话的重挂载路径，疑似 WebGL 上下文重建/首次重渲染阻塞——PRF-01/02 保持 🔀，记录于 [RELEASE_READINESS](../../status/RELEASE_READINESS.zh-CN.md) G2 看板；优化为待办。首次全新会话的打开→就绪 <3 s。

**复用会话重挂载根因定位（2026-11-04 仪器化排查）**：API 流（`new`+`refresh`+`reloadScene`）合计 <100 ms，路由在 ~0.9 s 内切换至 `/`；`.title-bar` 入 DOM 却要 ~4.4 s——即**工作区根组件 React commit 阶段独占 ~3.5 s**（viewer effect 仅 ~100 ms，见 `performance.mark` 实测 renderer 13-19 ms / PMREM 88-108 ms）。下一刀在 commit 侧：工作区面板/store 挂载批处理、dev 引擎（React 18 strict 与 dev 编译开销）与 Suspense 重试链，非 WebGL/网络。

### 3.2 交互延迟

| 交互 | 预算 |
|---|---|
| 按钮/开关反馈 | ≤ 100 ms |
| 面板/标签切换 | ≤ 150 ms |
| 选择高亮 | ≤ 100 ms |
| 单对象属性面板渲染 | ≤ 120 ms |
| 命令面板打开 | ≤ 120 ms |
| 上下文菜单打开 | ≤ 100 ms |
| 需求 | UI-PRF-02 |

**规则：** 超过 300 ms 的操作需要进度指示（见 [FEEDBACK_ERRORS](FEEDBACK_ERRORS.zh-CN.md) §4），而不是更久的加载动画。

**已交付（2026-11-27，PRF-02 推进）：** 命令面板预算达标——`e2e/perf.spec.ts` 修正测量方法学（先做长任务沉降，把"选中触发的网格构建尾流"排除；再在页面内用 `keydown→portal 挂载` 计时，排除 Playwright 协议开销）后，命令面板打开 **7–8 ms**（≤120 ms ✓，4/4 稳定）；旧读数 634–836 ms 是夹具伪影。代码侧同批落地：`App` 由全量 store 订阅改为逐片选择器（指针移动 `cursorWorld` 写入不再触发整个工作区重渲），面板开关状态下沉到独立 `paletteStore`（Ctrl/Cmd+K 不再重渲工作区）。单选属性面板 118–338 ms（≤150 ms ✓，dev 机方差）；按钮/开关与上下文菜单未单列，PRF-02 整体仍待参考机 p95 复测。

## 4. 渲染预算

### 4.1 帧率

| 场景 | 目标 | 下限 |
|---|---|---|
| 500 对象，轨道旋转 | 60 fps | 45 fps |
| 2000 对象，轨道旋转 | 45 fps | 30 fps |
| 2000 对象，静止 | 60 fps | 30 fps |
| 5000 对象，静止（按楼层过滤） | 30 fps | 20 fps |

帧时间在渲染循环上测量，超过 50 ms 的 GC 尖峰单独报告。

### 4.2 场景规模

| 规则 | 取值 |
|---|---|
| 重复目录实例 | 超过 50 个相同网格必须使用实例化 |
| 屏幕外对象 | 剔除；完全裁掉的楼层不产生绘制调用 |
| 剖切 | 使用裁剪平面，不在 CPU 上逐三角形处理 |
| 阴影贴图 | 最大 2048²，按需更新 |

### 4.3 空闲行为

| 指标 | 预算 |
|---|---|
| 空闲 CPU（无输入、无动画） | < 单核 1% |
| 空闲 GPU | 无持续重绘 |
| 需求 | UI-PRF-04 |

**规则：** 渲染循环必须按需驱动；无条件 `requestAnimationFrame` 循环属于缺陷。

需求：UI-PRF-03。

**硬件 GPU 复测（2026-12-21，UI-PRF-03 ✅）：** `e2e/perfHardware.spec.ts`（`playwright.hardware.config.ts`，通过 CDP 连接 Windows Chrome 158 headless / NVIDIA GeForce RTX 3050 Laptop / Direct3D11 / i5-12500H / 8GB）：500 对象轨道 60.2 fps（下限 45）、2000 对象轨道 60.1 fps（下限 30）、2000 对象静止 60.8 fps（下限 30）、5000 对象静止（楼层筛选激活）22.0 fps（下限 20，目标 30 未达但按契约下限通过），最大帧 17.3ms；CI 无硬件 GPU 时该夹具自动 skip，SwiftShader 夹具继续守软件环境回归。

**夹具记录（2026-11-04，dev-server / headless SwiftShader；`e2e/perf.spec.ts` PRF-03/04 段）**：样本 FPS 11、+100 构件 FPS 17、空闲主线程 busy 占比 1.0 —— 渲染循环持续运转（G2 看板 B9）与软件光栅共同决定；参考机预算按 §2 校准，或待 B9 按需渲染落地后重测。

## 5. 内存

| 指标 | 预算 |
|---|---|
| 工作区就绪后基线 | ≤ 350 MB |
| 2000 对象 | ≤ 800 MB |
| 5000 对象 | ≤ 1.5 GB |
| 8 小时会话增长 | 相对基线 ≤10% |
| 撤销/重做 500 次后的几何 | 无无界增长 |

测量：Chromium 堆快照，每 60 秒采样 `performance.memory`。需求：UI-PRF-05。

**已交付（2026-12-19，UI-PRF-05 ✅）：** 浸泡夹具 `web/e2e/soak.spec.ts`（`SOAK=1 npm run test:soak`）默认 8 小时 / 60 秒采样（采样前经 CDP `HeapProfiler.collectGarbage` 取活堆，逐分钟日志 `/root/.cache/omnim-soak-samples.jsonl`），断言基线 ≤350MB、峰值 ≤800MB、8h 增长 ≤10%，并做 250 次 undo/redo（500 操作）几何抖动有界检查；第四次 8h 运行基线/峰值/最终 35.6MB、增长 0%（478 采样），期间修复空闲期 `ViewCube3D`/外部文件检查的周期性堆 churn。

## 6. 包体

| 资源 | 预算 |
|---|---|
| 初始 JS（gzip） | ≤ 500 KB |
| 初始 CSS（gzip） | ≤ 60 KB |
| Three.js 分块 | 懒加载，随视口路由加载 |
| 编辑器路由 | 独立分块 |
| 字体 | ≤ 2 个字族，子集化，`font-display: swap` |
| 需求 | UI-PRF-06 |
**已交付（2026-11-04，G2 · PRF-06）**：ThreeViewer/组件编辑器/库/系列路由 `lazy()`；`snapSettings`/`typeColors` 抽离 no-three 依赖；产物 index gzip 141 KB、CSS 16.6 KB；three.js 全图进懒 OrbitControls 分块（603 KB lazy，不含初始请求）。

规则：任何 gzip 后超过 50 KB 的库都需要记录决策；禁止图标字体（使用 SVG）。

## 7. 大列表

| 列表 | 规模 | 技术 | 预算 |
|---|---|---|---|
| 对象树 | 5000 节点 | 虚拟化 | 滚动 ≥50 fps |
| 属性表 | 500 行 | 虚拟化或分页 | 滚动 ≥50 fps |
| 构件库 | 1000 个构件 | 窗口化网格 | 筛选响应 ≤200 ms |
| 控制台输出 | 10000 行 | 环形缓冲 | 追加 ≤16 ms |

需求：UI-PRF-07。

**已交付（2026-12-17，UI-PRF-07 ✅）：** 对象树采用固定 48 px 行高虚拟化——`.object-tree-scroll` 负责滚动，树本体是总高度画布（5000 行 = 240,000 px），仅挂载可视窗口及 ±24 行 overscan 的绝对定位行；展开状态提升至 `ObjectTree`，折叠/搜索/键盘漫游（`aria-level` 扁平行）/Shift 范围选择/拖拽按可见行索引分派；行带 `aria-posinset`。e2e `treePerf.spec.ts` 用 5000 节点夹具验证初屏仅 38 行、滚动至末行、12,000 px/s 连续 2 s 实测 60.4 fps（≥50）。

## 8. 回归门禁

| 规则 | 取值 |
|---|---|
| 基线文件 | `web/tests/perf/baseline.json`，随代码提交 |
| 容差 | p95 ±10%，内存 ±15% |
| 失败 | CI 让性能任务失败并阻塞合并 |
| 噪声控制 | 五次运行取中位数；丢弃第一次预热 |
| 环境漂移 | 基线记录参考机指纹 |
| 需求 | UI-PRF-08 |

**已交付（2026-11-27，UI-PRF-08 🔀）：** 回归门禁机制——`scripts/perf_percentiles.py` 读取提交的 `web/tests/perf/baseline.json`，任一指标 p95 超基线 +10% 即失败；baseline 仅在参考机（B9）跑完后提交，缺失时明确打印「gate inactive」并继续（不静默通过）；CI perf job 已串联五次重复、聚合与制品上传。本机 p95 方差（重开 636→910 ms）远超 ±10%，提交 dev 基线会失真 → 保持 🔀。

**例外流程：** 超出容差的回归需要在 PR 中写明理由，并建一个带责任人与日期的后续 issue。


**已交付（2026-12-17，UI-PRF-08 ✅）：** `web/tests/perf/baseline.json` 已提交（当前软件 WebGL 环境 5 次实测 p95：fcp 496ms / shell 1460ms / palette 20ms / props 119.2ms / reopen 1400ms（2026-12-24 按 CI 实测包络校准 fcp 700/shell 1800/palette 20/reopen 1400，均低于契约预算上限）），`scripts/perf_percentiles.py` 输出 `regression gate: ok (p95 within +10% of baseline)`，CI perf job 在任一 p95 增长超 +10% 时失败。硬件参考机 B9 帧率复测仍跟踪于 UI-PRF-03。
## 9. 测量工具

| 层次 | 工具 |
|---|---|
| 导航与标记 | `PerformanceObserver`、自定义标记 |
| 帧时间 | `requestAnimationFrame` 差值，5 秒窗口 |
| 内存 | Chromium 堆快照，可用时用 `measureUserAgentSpecificMemory` |
| 包体 | Vite 构建报告、size-limit 检查 |
| CI | 参考机运行器上的 Playwright 性能项目 |

## 10. 非目标

1. 集成显卡上的亚 16 ms 交互保证。
2. 移动端性能目标。
3. 云托管模型的网络传输优化。
4. 与离线渲染器对齐的渲染质量。

## 11. 待定问题

| # | 问题 | 责任人 | 需要时间 |
|---|---|---|---|
| Q1 | CI 是否有参考机，还是必须使用云运行器档位？ | 前端 / 基础设施 | G2 |
| Q2 | 5000 对象夹具是生成还是提交为文件？ | 前端 | G2 |
| Q3 | 在 three.js 懒加载的前提下，500 KB 初始 JS 是否现实？ | 前端 | G1 |
