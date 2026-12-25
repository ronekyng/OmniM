---
title: "快速开始"
status: current
last_updated: 2026-10-29
applies_to: "repo"
evidence: "commands and paths verified in the repo 2026-10-27"
---
# 快速开始

[English](GETTING_STARTED.md) | [简体中文](GETTING_STARTED.zh-CN.md)

本指南带你从克隆仓库到可交互的 OmniM 会话，大约五分钟；同时告诉你接下来去哪里探索。

## 前置条件

| 工具 | 要求 | 说明 |
| --- | --- | --- |
| Rust 工具链 | 任意较新 stable（`rustc` 1.8x+ 即可；工作区使用 **edition 2021**） | 通过 [rustup](https://rustup.rs) 安装。用 `rustc --version` 检查。 |
| Node.js | 建议 **≥ 20**；本机 CI 环境运行 Node 24 | `scripts/dev-web.sh` 在有 nvm 时优先 `nvm use 24`，但任何较新的 LTS 均可。`web/package.json` 中未锁定 `engines` 字段。 |
| npm | 随 Node 安装 | 仅 Web UI 需要。 |
| 可选：`protoc` | 无需单独安装 | `crates/core/build.rs` 使用 `prost-build`，自带 protobuf 代码生成。 |

无需数据库，无需外部服务。数据保存在内存中，也可以写入普通 JSON 文件——**变更默认落盘**（覆盖范围见下方说明）。

> ⚠️ **持久化说明——2026-10-28 已更新。**
> 持久化现在**默认开启**：服务器在每次 executor 组变更后自动写 `$OMNIM_PROJECT`（未设置时为服务器工作目录下的 `project.omnim`）；也可随时用 `POST /api/project/save` 强制保存。
> 逃生开关：`OMNIM_EPHEMERAL=1`（或 `true`/`yes`）完全内存运行。
> 覆盖范围：所有变更端点都会落盘且可撤销（对象、属性、材质、草图、构件、目录定义、系列、生命周期、测量、管理区/分解、目录实例化、IFC 导入）。仅两处已记录例外：`.omnimlib` 导入到全局库、`section_handler` 的缓存刷新锁。见 [WRITE_PATHS.zh-CN.md](../architecture/WRITE_PATHS.zh-CN.md)。

## 五分钟快速上手

### 1. 构建并启动服务器

服务器二进制为 **`omnim`**（crate 名 `omnim-server`，位于 `crates/server`）。它启动 Axum HTTP 服务，默认监听 `127.0.0.1:3000`（回环地址——API 无认证；如需对外提供请显式设置 `OMNIM_HOST=0.0.0.0` 或其它地址）。

```bash
cargo run -p omnim-server --bin omnim
```

启动时会：

- 如存在则从 `~/.omnim/library.omnimlib` 加载元件库（否则回退到内置种子目录）；
- 从服务器工作目录下的 `project.omnim`（`cargo run` 时为 crate 目录）或 `$OMNIM_PROJECT` 加载项目，文件不存在时新建名为 "OmniM Project" 的项目（变更默认落盘——见上方警告）；
- 在 `/api/*` 下提供 REST 接口。

> 注意：有时习惯在二进制后输入的 `serve` 参数（即 `omnim serve`）目前会被忽略——直接运行 `omnim` 效果相同。

### 2. 启动 Web UI（第二个终端）

```bash
cd web
npm install
npm run dev
```

Vite 开发服务器监听 **http://localhost:5173**，并把 `/api/*` 代理到 `http://localhost:3000`，因此 UI 无需任何 CORS 配置即可与第一步的服务器通信。

用浏览器打开 <http://localhost:5173>。（也可以用 `scripts/dev-server.sh` 和 `scripts/dev-web.sh` 包装这两步——它们具体做什么见 [BUILDING.md](BUILDING.md)。）

### 3. 初步交互

界面加载后，按任意顺序尝试：

- **通过 UI 创建对象。** 用主工具栏 / 创建菜单添加一个组件或对象。它会出现在左侧对象树面板中；若有几何体，还会出现在 3D 视图中。点击树节点可在属性面板查看其属性。
- **试用 Omcom 控制台。** 打开底部命令/控制台面板。控制台接受：
  - 完整的 **JSON `OmniCommand`** 信封，或
  - 快捷命令 **`CREATE_OBJECT <type> <name>`**，例如：

    ```text
    CREATE_OBJECT WALL Wall-01
    ```

  - 快捷命令 `UNDO` 与 `REDO`。

  自由文本 DSL（`CREATE Object …`）**尚未实现**——仍是草案（[RFC-0001](../RFC/README.md)）。Omcom 控制台只是类型化命令执行器之上的一层薄客户端，不是另一套建模语言。

  也可以直接调用 HTTP 接口。执行命令需向 `/api/omcom` 提交完整 `OmniCommand` 信封：

  ```bash
  curl -X POST localhost:3000/api/omcom -H "Content-Type: application/json" \
    -d '{"version":"1.0","id":"demo-1","action":1,"operations":[{"create_object":{"type":"WALL","name":"Wall-01","description":"","geometry":null,"properties":[],"parent_id":""}}]}'
  ```

  撤销有独立端点——`/api/omcom` **不接受** `{"command":"UNDO"}`：

  ```bash
  curl -X POST localhost:3000/api/undo
  ```

- **试用 AI 聊天（免密钥 mock 供应商）。** AMIR 是 AI 指令层（`crates/amir`）。不做任何配置时，它会运行在**mock 供应商**上，无需 API key——打开底部停靠的 AI 标签（`web/src/app/components/OmniPanel.tsx`，`AiChat.tsx` 遵循同一契约），输入类似 *"create a wall named W1"* 的内容。响应先显示执行计划预览（步骤与智能体归属、置信度、风险、校验问题）；**点击“应用计划”之前不会修改模型**。命中本地工程指南时预览会列出引用来源（非强制标准正文），`AMIR_RAG=0` 可关闭；请求携带当前选择时，`selected` 引用会解析为所选对象并在预览显示自动修正记录；跨领域请求按领域智能体拆分并合并步骤。真实使用 OpenAI / Anthropic 需要环境变量密钥——见 [BUILDING.md](BUILDING.zh-CN.md)。
- **试用路径创建（Path）。** 选中工具后：画一段 **L 形墙**——点 3 个转角，回车 → 带转角 miter 的分层路径；画一块 **楼板**——点 3 个以上多边形角点，回到首点（或双击）闭合 → 分层底面；画一条 **特征线**——点 N 个点 → 沿折线的细导管。Backspace 撤销上一点，Escape 取消。视口上方的提示会跟着显示你的模式与已选点数。
- **导入 IFC 文件。** `fixtures/ifc/` 目录下有几个 `.ifc` 测试文件：`simple.ifc`、`part.ifc`、`part40.ifc`、`test.ifc`、`test_building.ifc`。用 UI 的导入功能，或者（在仓库根目录执行）：

  ```bash
  curl -X POST localhost:3000/api/import/ifc \
    --data-binary @fixtures/ifc/simple.ifc \
    -H 'Content-Type: text/plain'
  ```

  该端点接收**原始 IFC 文本**，不是 multipart 上传，因此 `curl -F` 不适用。然后查看 `/api/tree` 或对象树面板，确认导入结果。导入会直接把对象写入内存中的项目，不落盘（见上方持久化警告）。

## 接下来去哪里

- [BUILDING.md](BUILDING.md) — 工作区布局、环境变量、故障排查。
- [ARCHITECTURE_MAP.md](ARCHITECTURE_MAP.md) — 各 crate 的职责、依赖关系图，以及"要加 X 该改哪里"的路线。
- [TESTING.md](TESTING.md) — Rust 单元测试、服务器 API 集成测试、Web Vitest、`scripts/test-all.sh`。
- `docs/architecture/PLATFORM_ARCH.md` — 长篇平台架构文档。
- `README.md` — 项目愿景、三大核心层（元件库、系列库、Omcom）与路线图。
- **前端产品化** — 界面是可用原型，还不是商用外壳。诚实评分见 [FRONTEND_MATURITY](../status/FRONTEND_MATURITY.zh-CN.md)，96 条需求见 [PRD_FRONTEND](../product/PRD_FRONTEND.zh-CN.md)，今天可用的快捷键见 [KEYBOARD_MAP](../reference/KEYBOARD_MAP.zh-CN.md)。当前应用直接进入工作区并加载 `$OMNIM_PROJECT`；项目首页是契约要求，尚未实现。

## 停止服务

- 在各终端按 Ctrl-C，或：

```bash
scripts/stop-server.sh    # 释放 3000 端口（使用 fuser/lsof）
```
