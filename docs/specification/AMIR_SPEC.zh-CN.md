---
title: "AMIR 规范 (AI 中间表示层)"
status: design
last_updated: 2026-12-24
applies_to: "crates/amir, crates/server, web/, proto/"
evidence: "P9-S0..S6 已交付：crates/amir 多智能体编排/计划/风险/置信度与本地 RAG、crates/server 引用自动修正与预览期校验、web AiPlanPreview/aiPlan；测试见 crates/amir/src/{orchestrator,rag}.rs、crates/server/tests/amir_plan.rs、web/src/__tests__/aiPlan.test.ts、web/e2e/aiPlan.spec.ts"
---
# AMIR 规范 (AI 中间表示层)

## 1. 目的

AMIR (**A**I **M**iddle **I**ntermediate **R**epresentation) 是 OmniM 的 AI 翻译层，负责把**自然语言**转换为**类型化的 Omcom 命令**（`OmniCommand`，见 proto/omcom.proto）。

AMIR 的作用是纯粹的翻译——它不执行建模操作，也不定义指令格式，而是作为 AI 大模型与 Omcom 命令体系之间的桥梁：

```
自然语言 ──→ AMIR ──→ Omcom 命令（类型化 OmniCommand） ─→ Validator ─→ Executor ─→ 模型
(Prompt)                                                                        ↑
              │                                              模型状态 ──────────┘
模型状态 ─────┘ (反向解读 → 自然语言)
```

> 说明：「AMIR 输出 Omcom 文本 DSL」这一最初的构想保留为未来设计方向 —— 见
> [RFC-0001](../RFC/RFC-0001-omcom-text-dsl.zh-CN.md)。今日 AMIR 输出类型化命令，
> 代码库中也不存在文本解析器。

### 1.1 AMIR 不是什么

| AMIR 是 | AMIR 不是 |
|---------|-----------|
| 自然语言 → Omcom 命令的翻译器（类型化 OmniCommand） | 建模指令格式本身（那是 proto/omcom.proto） |
| AI 意图识别与参数提取器 | 指令执行引擎（那是 Executor） |
| 模型状态的自然语言解释器 | 撤销/重做管理器 |
| 多智能体协同编排器 | 验证器（那是 Omcom 层的职责） |

Omcom 是一个独立的分层，参见 [OMCOM_SPEC.md](OMCOM_SPEC.md)。

## 2. 核心设计原则

- **透明化**：AMIR 输出的是标准类型化 Omcom 命令，不引入 AI 特有的扩展
- **可追溯**：每条生成的 Omcom 指令都携带来源上下文（Actor = AI_AGENT）
- **高容错**：AI 可能出错，AMIR 层应通过结构化约束降低出错概率
- **领域适配**：不同工程领域（建筑、土木、工厂、机械）有各自的 prompt 模板
- **可解释**：AI 生成指令的理由以自然语言呈现给用户

## 3. 架构

```
┌─────────────────────────────────────────────────────────┐
│                     AMIR 层                               │
│                                                          │
│  ┌─────────────┐    ┌──────────────┐    ┌──────────────┐│
│  │ Prompt      │───▶│ 意图识别 &   │───▶│ Omcom 生成  ││
│  │ 解析器      │    │ 参数提取     │    │ (类型化命令)││
│  └─────────────┘    └──────────────┘    └──────┬───────┘│
│                  (JSON 结构化意图)              │        │
│  ┌─────────────┐    ┌──────────────┐          │        │
│  │ 模型状态    │◀───│ 逆向描述器   │◀─────────┘        │
│  │ 自然语言    │    │ (命令→自然)  │                    │
│  │ 解释        │    └──────────────┘                    │
│  └─────────────┘                                       │
│                                                          │
│  ┌──────────────────────────────────────────────────┐   │
│  │            多智能体编排器                         │   │
│  │  (建筑智能体 / 土木智能体 / 工厂智能体 / 机械)    │   │
│  └──────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────┘
        │
        ▼  类型化 OmniCommand
Validator (crates/omcom)
        │
        ▼
Executor → 模型
```

### 3.1 Prompt 解析器

**职责**：接收用户的自然语言输入，提取意图和参数。

- **意图分类**：识别用户要执行的操作类型（创建对象、修改属性、删除元素等）
- **实体提取**：从自然语言中提取工程对象、属性、数值、单位等
- **上下文感知**：结合当前视口选择、历史对话等上下文信息
- **模糊消歧**：当用户输入存在歧义时，引导用户澄清

**输入**：自然语言文本（如"在楼层1上创建一堵 5 米长、3 米高的墙"）

**输出**：结构化的意图描述（JSON：意图 + 参数键值对）

### 3.2 Omcom 生成器

**职责**：将解析后的意图转换为类型化 OmniCommand 信封（`crates/amir/src/generator.rs`）。

- **指令映射**：意图 → 对应的 Omcom 动作与操作消息
- **多步规划**：复杂操作拆分为一组 OmniCommand 信封；多步请求按计划顺序保留为独立步骤，每步携带摘要、解释、置信度与风险等级
- **计划输出与预览**：生成 `AmirPlan`（见 §3.6），由服务端在返回前针对当前项目运行 Omcom Validator；**AMIR 绝不自动执行命令**
- **参数补全**：补充默认参数、计算隐含参数
- **引用解析**：将自然语言中的对象引用（"那堵墙"、"楼层1"）解析为对象 ID

**输入**：结构化的意图描述（JSON）

**输出**：序列化的 `OmniCommand` 信封（线上形式为 JSON），Actor = AI_AGENT

```
示例：

输入 (JSON 意图):
  {
    "intent": "create_object",
    "object_type": "wall",
    "name": "wall_1",
    ...
  }

输出 (OmniCommand):
  { "action": CREATE_OBJECT,
    "actor": { "id": "amir", "type": AI_AGENT },
    "operations": [ { "create_object": { ... } } ] }
```

### 3.3 逆向解析器

**职责**：将当前模型状态或对象选择转换为自然语言描述。

- **对象描述**：从对象类型、几何、属性生成自然语言描述
- **变更摘要**：对比模型基线，生成变更的自然语言摘要
- **模型解读**：将复杂的工程模型结构以自然语言解释给用户
- **Omcom → 自然语言**：将已有的 Omcom 命令序列翻译回自然语言，供用户理解和确认
  （这是原始愿景"模型 → 文本"方向；完整的 model→text 逆向解析器若获批，将由
  [RFC-0001](../RFC/RFC-0001-omcom-text-dsl.zh-CN.md) 补充）

**应用场景**：
- AI 回答"当前模型里有什么？"
- 导入模型后 AI 解读："这个 IFC 文件包含 3 层楼、20 堵墙、10 根柱子…"
- 操作预览："以下是对模型将要做的修改…"

### 3.4 多智能体编排器

**职责**：按领域协调专用智能体，完成跨领域任务（P9-S6 基线）。

- **领域智能体**：建筑（building）、土木（civil）、工厂（plant）、机械（mechanical）与通用（general）五个智能体，各自拥有领域系统提示与关键词路由。
- **领域检测**：从用户输入检测涉及的领域（英文/中文关键词）。检测到 0 或 1 个领域时走单次解析（保持现有行为）；检测到多个领域时逐领域调用对应智能体。
- **作用域约束**：每个领域智能体的系统提示包含 `[agent:<domain>]` 标记与本领域指令，只返回本领域步骤；该领域无操作时返回 `{"steps":[]}`，合并时跳过。
- **合并与排序**：按固定领域顺序（building → civil → plant → mechanical）合并步骤，随后统一执行冲突检测、计划排序、预览期校验与引用修正。
- **结果归属**：`plan.steps[].agent` 记录产出该步骤的领域智能体（`building` / `civil` / `plant` / `mechanical` / `general`）。
- **冲突解决**：在合并后的步骤集上检测冲突并排序；仍遵守 §3.5/§3.6 的人在回路与禁止自动执行约束。

### 3.5 验证反馈

**职责**：当 Omcom 验证失败时，将错误信息翻译回自然语言。

- **错误解释**：将验证器的结构化错误转换为用户易懂的自然语言
- **修正建议**：基于错误类型和上下文，给出修改建议（前端按 issue code 本地化展示）
- **预览期校验**：`/api/amir/translate` 与 `/api/amir/chat` 在返回计划前，对每条生成命令针对当前项目调用 Omcom Validator；问题写入对应步骤的 `issues`，有 issue 时 `can_apply=false`
- **自动修正与复验（P9-S5）**：服务端在预览校验前执行有界、确定性的引用修正（不调用 LLM 改写语义）：`selected` 在单选时解析为所选对象 ID；引用字段值若不匹配现有 ID、但唯一匹配项目对象名称（忽略大小写）则解析为该对象 ID。每次替换记录到 `plan.repairs[]`；修正后再次运行 Validator；多选、名称不唯一或仍无法解析时不改并保留 `issues`。
- **AI 重试边界**：通用 LLM 重写/多轮修正不在此基线自动执行；不得无提示改变语义、自动创建缺失对象或绕过 Validator
- **人在回路**：所有含命令的计划必须先预览；由用户在界面显式点击“应用”后，客户端才逐条提交 `/api/omcom`；多步、高风险或低置信度（< 0.8）计划额外显示警示

### 3.6 计划与预览协议

`/api/amir/translate` 与 `/api/amir/chat` 的响应除兼容字段 `commands`/`summary`/`reply` 外，必须携带 `plan`：
AMIR 生成的执行计划。响应结构形状见 [API 参考](../reference/API.zh-CN.md#amir-端点)。

| 字段 | 含义 |
|---|---|
| `steps[].index` | 步骤序号（1 起） |
| `steps[].agent` | 产出该步骤的领域智能体：`building` / `civil` / `plant` / `mechanical` / `general` |
| `steps[].summary` | 该步骤命令的自然语言摘要 |
| `steps[].explanation` | 来自模型的理由（可选） |
| `steps[].confidence` | 0..1；缺省 0.5 |
| `steps[].risk` | `low` / `medium` / `high` |
| `steps[].commands[]` | 该步骤的 `OmniCommand` JSON 数组 |
| `steps[].issues[]` | `{code, message}`；校验器原始信息与稳定错误码 |
| `confidence` | 所有步骤置信度的最小值（保守取法） |
| `risk` | 所有步骤风险的最高值 |
| `can_apply` | 仅当每步至少一条命令且所有步骤均无 issue 时为 `true` |
| `requires_confirmation` | 计划含步骤即为 `true`；界面必须显式确认后才能应用 |
| `warnings` | 编排/冲突检测产生的非阻断警告 |
| `repairs[]` | 自动修正记录：`{step, field, from, to, reason}`；`reason` 为 `selected_ref` 或 `name_match` |
| `sources[]` | 本地工程指南命中引用：`{id, title, source, snippet}`；无命中为空（见 §4.3） |

**风险分级规则：**

- `low`：创建对象/草图/特征、定义与发布构件、创建系列、导出、查询、撤销/重做。
- `medium`：修改、移动、设置属性、新增包含关系/连接、生命周期记录、工单、排程/成本/进度更新。
- `high`：删除对象/生命周期记录、移除包含关系、布尔运算、导入文件、未知意图。

**稳定 issue code：** `not_found`、`empty_name`、`invalid_type`、`out_of_range`、`permission_denied`、`duplicate`、`unsupported_intent`、`malformed_command`、`validation_failed`。

**客户端义务：**

1. 收到响应后只渲染计划预览（步骤与智能体归属、命令、置信度、风险、issue、警告、自动修正记录、引用来源），**不得自动调用 `/api/omcom`**。
2. `can_apply=false` 时禁用“应用”按钮并展示问题；`requires_confirmation=true` 时必须由用户显式点击“应用”。
3. 应用后逐条执行并汇总 warnings；任一命令失败即停止并显示错误，同时刷新模型状态以反映已成功的前置命令。
4. 低置信度（`confidence < 0.8`）、高风险或多步计划需显示可见警示与可访问文本（颜色不是唯一信号）。
5. 自动修正记录需在预览中可见（转义渲染），并保持显式“应用”确认；请求应带上当前选择（`selected_ids`）以支持 `selected` 引用解析。

## 4. AI 集成

### 4.1 LLM 集成方式

AMIR 支持多种 LLM 集成方式：

| 方式 | 适用场景 | 优势 | 劣势 |
|------|---------|------|------|
| Function Calling | OpenAI / Anthropic | 结构化输出，可靠性高 | 依赖云端 |
| 本地 LLM | Llama 3 / Qwen | 数据不出域，离线可用 | 能力相对较弱 |
| Prompt Template | 所有 LLM | 通用性强 | 输出不稳定，需二次校验 |

### 4.2 结构化输出

AMIR 内部使用 JSON 进行结构化意图表示，**最终输出是类型化的 Omcom 命令**（序列化
OmniCommand）。完整管线：

1. LLM 返回结构化 JSON（通过 Function Calling 或 JSON Mode）
2. AMIR 处理 JSON 意图
3. AMIR 生成类型化 OmniCommand 信封作为最终输出

```
LLM 输出 (JSON 结构化意图):
  {
    "intent": "create_wall",
    ...
  }

AMIR 输出 (OmniCommand 信封, JSON):
  { "action": CREATE_OBJECT, "actor": {"type": "AI_AGENT"}, ... }
```

### 4.3 RAG 增强

针对工程标准和规范查询，AMIR 使用**本地、可关闭的词法检索基线**（P9-S4）：

- **本地语料**：内置项目自编工程指南 `fixtures/standards/omnim-engineering-guidance.md`，按 `## [ID] Title` 分块并记录关键词；它是非规范性示例指南，不抄录或替代版权标准正文。部署方可替换语料后重建索引。
- **检索方式**：进程内确定性 BM25 风格词法检索（ASCII 词 + 中文单字/关键词），取 top 3 并设置最低相关阈值；不调用外部 embedding 服务、不访问网络、不使用向量数据库。
- **注入与引用**：命中的条款以 ID/title/source/text 注入 LLM prompt 上下文；响应中的 `plan.sources[] = [{id, title, source, snippet}]` 只包含命中条款，供界面显示来源。
- **隐私边界**：检索与语料读取都在服务端本地完成，不新增遥测或日志记录查询/条款；若配置云端 LLM 供应商，命中条款会随请求上下文发送给该供应商（与项目上下文同理）。设置 `AMIR_RAG=0|false|off` 可完全关闭检索。
- **界面义务**：计划预览展示来源列表（ID、标题、路径、摘要），所有文本按不可信内容转义渲染（禁止 `dangerouslySetInnerHTML`），并标注“本地指南引用，非强制标准正文”。
- **非目标**：本次基线不做向量嵌入、重排、外部标准抓取或合规认证；检索命中不改变 Omcom Validator 的硬校验。

## 5. 反向解析 (模型 → 命令)

模型状态或对象选择可转换回自然语言描述（概念上也包含模型 → Omcom 命令日志），这使：
- AI 能够解读现有设计
- 对导入模型与生命周期数据做自然语言检索
- 变更检测和差异比较
- 指令级版本控制（完整的 model → OmniCommand 脚本逆向解析器属于原始愿景，见
  [RFC-0001](../RFC/RFC-0001-omcom-text-dsl.zh-CN.md)；其中描述了"模型 → 文本"的可渲染性）

### 反向解析策略
1. **几何简化**：尽可能将复杂几何转换为参数化表示
2. **对象分类**：识别并分类对象到适当的 ObjectType
3. **属性提取**：提取属性和属性集
4. **关系检测**：发现包含和连接关系
5. **指令排序**：按逻辑顺序排列操作（创建 → 修改 → 连接）

## 6. 版本与兼容性

AMIR 本身作为一个纯翻译层，其版本与 LLM 集成接口相关：
- **AMIR v1**：基于 Function Calling 的结构化输出，生成类型化 OmniCommand 命令
- 版本兼容性由对应的 Omcom schema（`omcom.proto`）保证

## 7. 开放问题

- AMIR 应该在客户端执行还是服务器端执行，还是混合？
- 如何评估 AI 生成 Omcom 指令的质量和正确性？
- 是否需要对 AI 生成的指令进行优先级排序或权限控制？
- 如何处理多轮对话中的上下文维护？
