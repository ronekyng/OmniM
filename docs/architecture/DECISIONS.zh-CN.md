---
title: "OmniM — 架构决策记录(Architecture Decision Records)"
status: current
last_updated: 2026-11-02
applies_to: "crates/, web/"
evidence: "audited against crates/server/src/lib.rs 2026-10-27"
---
# OmniM — 架构决策记录(Architecture Decision Records)

 OmniM 的架构决策记录(ADR)索引。

## 我们如何记录决策

我们采用**精简 MADR 风格**。每条 ADR 是一条编号且不可变的记录,放在本目录
(`docs/architecture/DECISIONS.md` 即索引;目前各 ADR 内联在本文件中——当某条超过一页时,
再拆分为 `adr/NNNN-name.md`)。

每条记录的格式:

- **编号与标题**(编号稳定,永不复用)
- **状态** —— 取值之一:Proposed(提案)/ Accepted(已接受)/ Superseded by ADR-XXXX(已被取代)/ Deprecated(已废弃)
- **Context(背景)** —— 迫使做出决策的因素(约束条件、客观事实、当下的代码现实)
- **Decision(决策)** —— 源码树或协议中实际做出的、可验证的那一个选择
- **Consequences(后果)** —— 什么变得更好、什么变得更糟、什么需要在将来重新决策

规则:

1. ADR 描述**已存在的东西**,而不是我们希望存在的东西。被计划阻塞的事项更适合先写成
   [RFC](../RFC/),直到代码把决策真正落实。
2. 被取代的 ADR **永不删除** —— 标记为 Superseded,内容原样保留。
3. 每条 ADR 至少点名一个体现它的代码文件或符号,让读者可以验证决策是真实的。

---

## ADR 索引

| ADR | 标题 | 状态 |
|---|---|---|
| [ADR-0001](#adr-0001-protobuf-仅作类型-schema传输层-json不使用-grpc) | Protobuf 仅作类型 schema(传输层 JSON,不使用 gRPC) | Accepted |
| [ADR-0002](#adr-0002-二维草图约束采用-slvs-库) | 二维草图约束采用 slvs 库 | Accepted |
| [ADR-0003](#adr-0003-brep-建模采用-truck-内核) | BRep 建模采用 truck 内核 | Accepted |
| [ADR-0004](#adr-0004-json-文件持久化单-project-rwlock) | JSON 文件持久化(单 Project,RwLock)及其已知局限 | Accepted |
| [ADR-0005](#adr-0005-手写-ifc-解析器而非-ifc-crate) | 手写 IFC 解析器,而非 ifc crate | Accepted（含一条实现说明） |
| [ADR-0006](#adr-0006-所有变更路径统一走-executorvalidator) | 所有变更路径统一走 Executor/Validator | Accepted — Implemented (2026-10-28) |
| [ADR-0007](#adr-0007-双主题令牌分层) | 双主题令牌分层（原始 → 语义 → 组件） | 已实现（2026-11-02） |
| [ADR-0008](#adr-0008-停靠式外壳优先于浮动面板) | 停靠式外壳优先于浮动面板 | Accepted（设计） |
| [ADR-0009](#adr-0009-可扩展的面板注册表) | 可扩展的面板注册表（标签元数据） | Accepted（设计） |
| [ADR-0010](#adr-0010-基于键的-i18n-与-icu) | 基于键的 i18n 与 ICU 格式化 | Accepted（设计） |
| [ADR-0011](#adr-0011-单一命令注册表) | 单一命令注册表作为快捷键与菜单真值 | Accepted（设计） |
| [ADR-0012](#adr-0012-界面契约的文档即代码) | 界面契约的文档即代码 | Accepted（设计） |

---

### ADR-0001. Protobuf 仅作类型 schema(传输层 JSON,不使用 gRPC)

**状态:** Accepted

**背景**
OmniM 的数据模型需要在 Rust 引擎与 JS 浏览器客户端间共享,并尽量避免运行时 schema 分歧。
传统答案是二进制 protobuf 走 gRPC;但它要求每种客户端语言都跑代码生成、需要 HTTP/2 服务器栈、
线上载荷难以人工排查,也与当前简洁的开发循环(Vite + Vite 代理 + Axum)相冲突。

**决策**
把 `.proto` 文件当作**类型真相的唯一来源**(`proto/omnim.proto`, `proto/omcom.proto`),
用 `prost` 生成 Rust 类型(`omnim-omcom`/`omnim-core`),并在 `web/src/shared/types.ts` 里镜像
**TypeScript 类型**。线上所有 HTTP 载荷一律是 **serde-JSON** 字节,而非 protobuf 二进制。
**任何地方都不使用 gRPC。** 那些与 protobuf 枚举难以自然映射的领域类型直接留在 Rust+serde 侧
(`omnim-model`/`omnim-sketch`),不进 proto。

**后果**
- (+) 一处集中、人类可读的 schema 位置;diff 与评审都容易。
- (+) 用 curl / 浏览器 DevTools 排查载荷非常轻松。
- (−) 载荷比二进制 protobuf 更大。
- (−) 传输层没有自动 schema 校验;漂移只能靠手工维护的 TS 类型兜底 —— 这是已知的代价。
- (−) proto 级枚举穷举与字段号安全性在运行时没有强制校验。
- 若云时代需要二进制传输,类型层已经就位(规划的演进方向)。

---

### ADR-0002. 二维草图约束采用 slvs 库

**状态:** Accepted

**背景**
草图编辑器需要真实的几何约束求解(共点、距离、平行、半径,作用于线、圆、弧、工作平面)。
自研求解器的算法负担很重;Rust 生态有 `slvs` —— 对久经考验的 SolveSpace 几何内核的惯用绑定。

**决策**
使用 `slvs = "0.6.0"` crate(`omnim-sketch/src/solver.rs`)驱动二维约束求解。草图实体建模为
`slvs` 的 handle(`EntityHandle<Point>` / `LineSegment` / `Circle` / `ArcOfCircle` / `Workplane`),
外加 OmniM 自己在 `lib.rs`/`profile.rs` 里的包装数据。OmniM 不自己实现约束数学。

**后果**
- (+) 无需自己持有算法即可获得生产级二维约束求解。
- (+) OmniM 草图概念与 SolveSpace 原语之间映射清晰。
- (−) 概念渗漏:solver 的实体类别进入了 OmniM 的类型词汇。
- (−) 绑定于求解器的能力与语义;不支持的约束类型需要上游升级。
- (−) slvs 的 handle 无法直接序列化进 `.omnim` JSON —— 草图必须按 OmniM schema 持久化,
  加载时再重建 handle。

---

### ADR-0003. BRep 建模采用 truck 内核

**状态:** Accepted

**背景**
工程对象需要实体建模(拉伸、轮廓成体、布尔、壳/实体/线框)以及用于显示的网格剖分。
Rust 开源选项中,`truck` 提供 B-rep;其余方案更小、更不完整;OCCT 绑定存在,但 C++/FFI
复杂度与纯 Rust crate 布局相冲突。

**决策**
在 `omnim-model/src/brep.rs` 的全部实体/BRep 工作与 `mesh_gen.rs` 的网格生成中,采用
**truck** 家族 —— `truck-modeling`, `truck-polymesh`, `truck-topology`, `truck-base`。
OmniM 不重写 CSG 或 NURBS 数学。

**后果**
- (+) 拥有真正的 BRep 语义(Shell/Solid/Wire),却不绑定庞大的 C++ 内核。
- (+) `truck-polymesh` 的产物与 three.js 需要的网格交付格式天然吻合。
- (−) 受限于 truck 的功能范围;一些 CAD 级操作在上游仍未成熟或缺失。
- (−) `truck_modeling` 各版本会传递引入;跨 crate 升级必须一起做。

---

### ADR-0004. JSON 文件持久化(单 Project,RwLock)及其已知局限

**状态:** Accepted

**背景**
当前部署目标是单用户本地服务器。最简单正确的持久化就是:把整个应用状态同步到一个文件里。
多用户、数据库版本历史、分支管理等需求都是**规划中**,尚未实现
(见 [PLATFORM_ARCH.zh-CN.md §9](PLATFORM_ARCH.zh-CN.md#9-未来方向尚未实现))。

**决策**
把**整个 `Project`** 持久化为单个 `.omnim` JSON 文件。启动时从 `OMNIM_PROJECT`(默认仓库根目录的
`project.omnim`)读取。保存**默认开启**（2026-10-28）：除非 `OMNIM_EPHEMERAL=1`，否则
`save_path = Some(project_file)`。**每次接受的变更都会自动保存**，经 `mutation::persist`；
`Project::save` 为原子写（`{path}.tmp` → rename），`POST /api/project/save` 可显式落盘。
没有增量日志、没有 WAL、没有快照轮转。`Arc<RwLock<Project>>` 守护状态
(见 `server/src/lib.rs`, `model/src/project.rs`)。见 [WRITE_PATHS.zh-CN.md](WRITE_PATHS.zh-CN.md)。

**后果**
- (+) 极易检查、diff、拷贝,甚至手工编辑;零基础设施。
- (+) 即使版本不匹配,状态也可读取(serde 默认值填补空缺)。
- (−) 每次保存整体重写文件是 O(项目大小);原子 tmp+rename 防止截断,但大项目保存仍可能阻塞请求 ——
  目前尚未使用原子重命名的落盘模式。
- (−) 没有多进程安全:两个服务器共享同一文件会互相破坏。
- (−) 没有真正的历史。撤销/重做只存在于 `Executor` 的内存状态。
- **这些局限把 OmniM 当前限定在桌面/本地部署形态。** 云端/DB 支持是规划,不是现状。

---

### ADR-0005. 手写 IFC 解析器,而非 ifc crate

**状态:** Accepted

**背景**
OmniM 必须读入并产出 IFC/STEP 文件(IFC 2x3 / IFC 4 子集)。生态里的 IFC crate 要么只覆盖读取路径,
要么拖入繁重依赖,要么把领域限定在特定 schema;它们也让 OmniM 需要的"部分覆盖"语义难以实现
(我们只关心能消费/产出的那些实体)。

**决策**
在 `omnim-ifc` 中**手工编写**解析器与序列化器(不依赖任何 IFC crate)。解析器映射我们选定的
IFC 2x3/4 记录与几何子集,在 `lib.rs`/`geometry.rs` 中显式控制。不支持的实体被**跳过**,
而不是整体失败。ADR 的原意是让导入内容被转换成 `OmniCommand`,
从而不绕过变更管线(见 ADR-0006);**当前实现并未这样做**(见下方实现说明)。

**后果**
- (+) 零外部 IFC 依赖;对产生/消费哪个子集有精确控制。
- (+) 错误信息可读;映射与我们的对象模型直接对齐。
- (−) 持续成本:IFC 覆盖面只随我们手工编码的速度增长。
- (−) 对非标准 IFC 生产者的健壮性有限(解析器以 `fixtures/ifc/` 的真实样例文件测试,
  如 `simple.ifc`, `test_building.ifc`, `part.ifc`)。
- 若 schema 覆盖需求超出可手工维护的范围,应重新审视此决策。

> **实现说明(2026-10-27)。** `POST /api/import/ifc` **不会**把文件转换成 `OmniCommand`。
> `import_ifc`(`crates/server/src/lib.rs`)解析 IFC 文本后,把得到的对象、材料、生命周期记录
> **更新（2026-10-28）：** 导入仍解析 IFC 文本并直接插入对象/材料/生命周期记录（`mode=replace` 整体覆盖），
> 但现在会记录 `Command::ReplaceProject { before, after }`：导入是**单步可撤销事务**，且会落盘。
> 它仍是批量例外，而不是逐实体命令流。见 [WRITE_PATHS.zh-CN.md](WRITE_PATHS.zh-CN.md)。
> 该偏差记录于 [CODE_DEVIATIONS.zh-CN.md §6](../status/CODE_DEVIATIONS.zh-CN.md#6-写入路径持久化与几何路径偏差--known2026-10-27),
> 端点矩阵见 [WRITE_PATHS.zh-CN.md](WRITE_PATHS.zh-CN.md)。

---

### ADR-0006. 所有变更路径统一走 Executor/Validator

**状态:** Accepted — Implemented（2026-10-28）

**背景**
变更的来源有多个:REST 处理器、web UI 中的 Omcom 控制台、以及 AI 意图引擎(AMIR 生成的
`OmniCommand`)。如果每种来源直接改 `Project`,会导致撤销语义不一致、校验逻辑重复,
并给 AI 幻觉一个悄然篡改状态的通道。

**决策**
变更管线**只有一条**:构造 `OmniCommand` → `Validator::validate(&cmd, &Project)` →
`Executor::execute(&cmd, &mut Project)` → 记录撤销/重做历史。**每个**来源
(`omnim-server` 处理器、`omnim-omcom` 控制台路径、`omnim-amir` 生成输出)都构造
`OmniCommand`,并走同一个 Validator/Executor。任何路径都不得绕道写 `Project`(只读助手除外)。

**后果**
- (+) 无论变更来自何方,撤销/重做语义完全一致。
- (+) AI 生成的命令与人工命令走同一套校验:**幻觉出来的或危险的命令会大张旗鼓地失败**,
  错误经 `amir::feedback` 回传给 AI,而不是腐蚀状态。
- (+) 以后添加业务规则或审计钩子只需要改一处。
- (−) 每次变更多一次命令构造 + 校验的开销 —— 在单 Project 内存模型的尺度上可接受。
- (−) 服务器处理器代码更啰嗦(要构造命令结构体);为正确性接受的取舍。

**偏差(2026-10-27)——状态是目标,不是现状。**

对 `crates/server/src/lib.rs` 的静态扫描([DOC_AUDIT_2026-10-27](../status/DOC_AUDIT_2026-10-27.zh-CN.md)附录 A)发现:

- **55** 个 handler 持有 `project.write()`;
- 其中只有 **13** 个出现 executor;
- 约 **42** 个直接修改 `Project`,不产生撤销条目;
- 只有 **5** 个调用 `Project::save(...)` —— 且没有任何 executor 路径的 handler 保存。默认
  `project.omnim` 路径下 `save_path` 为 `None`,因此默认启动完全不落盘。

代表性的直接写端点:`update_object`、`transform_object`、`set_parent`、`connect`、`create_material` /
`assign_material`、`update_sketch` / `solve_sketch`、`update_sketch_entity`、`import_ifc`、
`instantiate_from_catalog`,以及全部系列编辑 handler。完整矩阵见 [WRITE_PATHS.zh-CN.md](WRITE_PATHS.zh-CN.md);
偏差记录于 [CODE_DEVIATIONS.zh-CN.md §6](../status/CODE_DEVIATIONS.zh-CN.md#6-写入路径持久化与几何路径偏差--known2026-10-27)。
恢复该不变量是路线图事项,本条 ADR 目前不能把它当作既成事实。

**实现（2026-10-28）——偏差已关闭。**

Wave 1 已恢复该不变量。所有变更 REST handler 现在构造 `OmniCommand` 并调用
`mutation::apply`（少数自持锁的 handler 直接委托 `Executor::execute` / `record_*`）。
`mutation::persist` 在每次成功变更后原子落盘。`scripts/check_write_paths.py` 报告
**0** 个白名单外的 `project.write()`，并已接入 CI。

仍有两处已记录例外，但都不在管线之外写 `Project`：
`import_ifc` 记录单条 `Command::ReplaceProject { before, after }`（整项目事务）；
`POST /api/catalog/import` 修改的是会话级全局 `LIBRARY`（`.omnimlib` 批量导入），不是 `Project`。
当前矩阵见 [WRITE_PATHS.zh-CN.md](WRITE_PATHS.zh-CN.md)。


### ADR-0007. 双主题令牌分层

**状态**：Accepted（2026-11-02 实现：令牌收敛到 `globals.css`，组件字面量颜色为 0）。

**背景**：`styles.css` 有 712 处硬编码颜色，令牌块在 `globals.css` 中重复。产品需要深色与浅色主题，但不能有两套视觉语言。

**决策**：三层令牌（原始 → 语义 → 组件）。主题是 `<html>` 上 `[data-theme]` 对语义层的重定义。组件只能消费语义或组件令牌。3D 场景从同一主题派生的 `ViewerPalette` 取值。

**后果**：一次性迁移约 4,000 行 CSS；扫描（`check_ui_contracts.py --tokens`）阻止字面量回流；高对比成为第三套语义映射，而不是第三套设计。

**替代方案**：CSS-in-JS 主题（引入大依赖）；只做深色（否决：投影与打印需要浅色）。

### ADR-0008. 停靠式外壳优先于浮动面板

**状态**：Accepted（设计）——尚未实现。

**背景**：属性面板默认是居中浮层（`appStore.ts:89`），选中对象就遮住视口。布局是组件局部状态，刷新即丢失。

**决策**：七个固定区域，停靠与视口是兄弟关系，可调宽、可折叠。浮动模式保留为逃生通道。布局按用户存入 `localStorage`，绝不写入项目文件。

**后果**：壳体重写必须先于面板美化；`layoutStore` 取代临时状态。

**替代方案**：美化浮动面板（解决不了遮挡）；可拆浏览器窗口（超出范围）。

### ADR-0009. 可扩展的面板注册表

**状态**：Accepted（设计）——部分实现。

**背景**：`PanelRegistry` 已能按位置与顺序注册面板，但没有标签、图标、默认宽度或持久化钩子。

**决策**：为 `PanelRegistration` 增加 `icon`、`tabGroup`、`defaultWidth`、`minWidth`、`collapsible`、`keepMounted`，并保持既有注册向后兼容。

**后果**：面板作者只声明一次意图；外壳负责标签、分隔条与恢复逻辑。

**替代方案**：在外壳中硬编码面板（否决：阻挡领域面板）；插件 API（为时过早）。

### ADR-0010. 基于键的 i18n 与 ICU

**状态**：Accepted（设计）——尚未实现。

**背景**：31 个文件中有 858 段内联中文；没有语言切换，也没有回退。

**决策**：把所有用户可见字符串外置到按语言划分的词典，通过 `t(key)` 访问。复数、数字、日期与单位使用 ICU MessageFormat。默认 `zh-CN`，回退 `en-US`。

**后果**：大规模机械迁移；扫描阻止新增字面量；伪本地化成为发布检查；对象名前缀按契约保持 ASCII。

**替代方案**：运行时翻译（不可靠）；第三方 i18n 库（可以，但词典契约比库更重要）。

### ADR-0011. 单一命令注册表

**状态**：Accepted（设计）——尚未实现。

**背景**：快捷键在 `App.tsx` 用 `switch` 处理，控制台、草图编辑器、对象树与 AI 面板各自实现按键处理。菜单、功能区、上下文菜单重复实现可用性判断。

**决策**：一个注册表定义命令（`id`、`labelKey`、`group`、`shortcut`、`enabled`、`run`）。菜单、功能区、命令面板、上下文菜单都从它渲染。KEYBOARD_MAP 镜像它并在 CI 校验。

**后果**：文档无法静默漂移；加载时即可发现冲突；草图编辑器必须迁移到同一注册表。

**替代方案**：组件各自监听（当前状态，易漂移）；第三方热键库（仍然需要命令模型）。

### ADR-0012. 界面契约的文档即代码

**状态**：Accepted（设计）——部分实现。

**背景**：此前的文档描述过不存在的功能（见 2026-10-27 审计），并引用过已删除的文件。

**决策**：每条界面需求都有 ID、契约锚点、验证物、门禁与状态。`check_docs.py` 强制结构与双语对齐；`check_ui_contracts.py` 强制 ID 与债务规则；`gen_keymap.py --check` 强制快捷键表一致。

**后果**：CI 成为文档真值的仲裁者；新增需求有固定成本；债务计数可见且必须下降。

**替代方案**：仅靠评审纪律的散文文档（已经失败过一次）。

### ADR-0013. 3D 鼠标明确不支持（v1）

**状态**：Accepted。

**背景**：3Dconnexion 等 3D 鼠标需要专用导航适配器与设备测试矩阵；本版本没有设备可测，也不应在试错中让用户发现缺口（COMPATIBILITY §5）。

**决策**：本版本明确不支持 3D 鼠标。关于对话框始终声明该策略；若浏览器已授予 WebHID/WebUSB 且能识别 3Dconnexion 厂商标识（`0x256f`），额外显示"检测到设备但不支持"的说明。视口导航保持鼠标/触控板/键盘三通道。

**后果**：无静默失败；未来接入需新增导航适配器、设备矩阵与失焦/多设备仲裁测试。

**替代方案**：等待浏览器原生 3D 输入 API（尚不存在且无法测试）。
