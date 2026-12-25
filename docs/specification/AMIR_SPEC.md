---
title: "AMIR Specification (AI Intermediate Representation)"
status: design
last_updated: 2026-12-24
applies_to: "crates/amir, crates/server, web/, proto/"
evidence: "P9-S0..S6 delivered: crates/amir multi-agent orchestration/plan/risk/confidence and local RAG, crates/server reference auto-repair and preview validation, web AiPlanPreview/aiPlan; tests in crates/amir/src/{orchestrator,rag}.rs, crates/server/tests/amir_plan.rs, web/src/__tests__/aiPlan.test.ts, web/e2e/aiPlan.spec.ts"
---
# AMIR Specification (AI Intermediate Representation)

## 1. Purpose

AMIR (**A**I **I**ntermediate **R**epresentation) is OmniM's AI translation layer responsible for converting **natural language** into **typed Omcom commands** (`OmniCommand`, proto/omcom.proto).

AMIR is purely a translator — it does not execute modeling operations nor define the instruction format. It serves as the bridge between LLMs and the Omcom command system:

```
Natural Language ──→ AMIR ──→ Omcom Commands (typed OmniCommand) ─→ Validator ─→ Executor ─→ Model
(Prompt)                                                                                  ↑
                      │                                            Model State ───────────┘
Model State ─────────┘ (Reverse Interpretation → natural language)
```

> Note: the original idea of AMIR emitting an "Omcom text DSL" is retained as a future
> design direction — see [RFC-0001](../RFC/RFC-0001-omcom-text-dsl.md). Today AMIR emits
> typed commands, and there is no text parser in the codebase.

### 1.1 What AMIR is NOT

| AMIR is | AMIR is NOT |
|---------|-------------|
| Natural language → Omcom command translator (typed OmniCommand) | The modeling instruction format itself (that's proto/omcom.proto) |
| AI intent recognition & parameter extraction | The instruction execution engine (that's Executor) |
| Natural language interpreter of model state | Undo/redo manager |
| Multi-agent orchestration coordinator | Validator (that's Omcom's responsibility) |

Omcom is a separate layer — see [OMCOM_SPEC.md](OMCOM_SPEC.md).

## 2. Core Design Principles

- **Transparency**: AMIR outputs standard typed Omcom commands, no AI-specific extensions
- **Traceability**: Each generated command carries source context (Actor = AI_AGENT)
- **Error Tolerance**: AI may make mistakes; AMIR reduces error probability through structured constraints
- **Domain Adaptation**: Different engineering domains (Building, Civil, Plant, Mechanical) have their own prompt templates
- **Explainability**: AI-generated instruction reasoning is presented in natural language to users

## 3. Architecture

```
┌──────────────────────────────────────────────────────────┐
│                     AMIR Layer                             │
│                                                            │
│  ┌─────────────┐    ┌──────────────┐    ┌──────────────┐  │
│  │ Prompt      │───▶│ Intent       │───▶│ Omcom Gen    │  │
│  │ Parser      │    │ Recognition  │    │ (typed cmds) │  │
│  └─────────────┘    └──────────────┘    └──────┬───────┘  │
│                  (JSON structured intent)      │          │
│  ┌─────────────┐    ┌──────────────┐          │          │
│  │ Model State │◀───│ Reverse      │◀─────────┘          │
│  │ Natural     │    │ Description  │                     │
│  │ Language    │    │ (cmds→NL)    │                     │
│  └─────────────┘    └──────────────┘                     │
│                                                            │
│  ┌──────────────────────────────────────────────────┐     │
│  │            Multi-Agent Orchestrator               │     │
│  │  (Building / Civil / Plant / Mechanical Agents)   │     │
│  └──────────────────────────────────────────────────┘     │
└──────────────────────────────────────────────────────────┘
        │
        ▼  Typed OmniCommand
Validator (crates/omcom)
        │
        ▼
Executor → Model
```

### 3.1 Prompt Parser

**Responsibilities**: Receive user natural language input, extract intent and parameters.

- **Intent Classification**: Identify the operation type the user wants to perform
- **Entity Extraction**: Extract engineering objects, properties, values, units from natural language
- **Context Awareness**: Incorporate current viewport selection, conversation history, etc.
- **Ambiguity Resolution**: Guide users to clarify ambiguous input

**Input**: Natural language text (e.g., "Create a 5m long, 3m high wall on Floor 1")

**Output**: Structured intent description (JSON: intent + key-value parameters)

### 3.2 Omcom Generator

**Responsibilities**: Convert parsed intent into typed OmniCommand envelopes (`crates/amir/src/generator.rs`).

- **Instruction Mapping**: Intent → corresponding Omcom action + operation messages
- **Multi-Step Planning**: Decompose complex operations into OmniCommand envelopes; multi-step requests keep one plan step per operation, carrying summary, explanation, confidence and risk
- **Plan Output and Preview**: Produce an `AmirPlan` (§3.6) that the server validates against the current project with the Omcom Validator before responding; **AMIR never executes commands automatically**
- **Parameter Completion**: Fill in default parameters, compute implicit parameters
- **Reference Resolution**: Resolve natural language object references ("that wall", "Floor 1") to object IDs

**Input**: Structured intent description (JSON)

**Output**: Serialized `OmniCommand` envelopes (JSON on the wire), Actor = AI_AGENT

```
Example:

Input (JSON intent):
  {
    "intent": "create_object",
    "object_type": "wall",
    "name": "wall_1",
    ...
  }

Output (OmniCommand):
  { "action": CREATE_OBJECT,
    "actor": { "id": "amir", "type": AI_AGENT },
    "operations": [ { "create_object": { ... } } ] }
```

### 3.3 Reverse Parser

**Responsibilities**: Convert current model state or object selection into natural language descriptions.

- **Object Description**: Generate human-readable descriptions from object type, geometry, and properties
- **Change Summary**: Diff model baselines and generate natural language summaries of changes
- **Model Interpretation**: Explain complex engineering model structures to users in natural language
- **Omcom → Natural Language**: Translate existing Omcom instruction sequences back to natural language for user understanding and confirmation (this is the "model → text direction" of the original vision; a model→text reverse *parser* would be added by [RFC-0001](../RFC/RFC-0001-omcom-text-dsl.md) if approved)

**Use Cases**:
- AI answering "What's in the current model?"
- Post-import AI interpretation: "This IFC file contains 3 floors, 20 walls, 10 columns..."
- Operation preview: "The following changes will be applied to the model..."

### 3.4 Multi-Agent Orchestrator

**Responsibilities**: Coordinate domain-specific agents for cross-domain tasks (P9-S6 baseline).

- **Domain Agents**: five agents — Building (`building`), Civil (`civil`), Plant (`plant`), Mechanical (`mechanical`) and General (`general`) — each with its own domain system prompt and keyword routing.
- **Domain Detection**: detect domains mentioned in the user input (English/Chinese keywords). Zero or one detected domain keeps the single-pass parse (existing behavior); multiple domains run one agent pass per domain.
- **Scope Constraint**: each domain agent's system prompt carries an `[agent:<domain>]` marker plus domain instructions and must return only that domain's steps; if nothing applies it returns `{"steps":[]}`, which is skipped during merging.
- **Merging and Ordering**: merge steps in fixed domain order (building → civil → plant → mechanical), then run conflict detection, plan ordering, preview-time validation and reference repair on the merged set.
- **Attribution**: `plan.steps[].agent` records the producing domain agent (`building` / `civil` / `plant` / `mechanical` / `general`).
- **Conflict Resolution**: conflicts are detected and ordered over the merged steps; human-in-the-loop and no-auto-execution rules in §3.5/§3.6 still apply.

### 3.5 Validation Feedback

**Responsibilities**: When Omcom validation fails, translate error information back to natural language.

- **Error Explanation**: Convert structured validator errors into user-friendly natural language
- **Correction Suggestions**: Provide modification suggestions based on error type and context (frontend localises by issue code)
- **Preview-Time Validation**: `/api/amir/translate` and `/api/amir/chat` run the Omcom Validator for every generated command against the current project before responding; problems go into the step's `issues`, and any issue sets `can_apply=false`
- **Auto-Correct and Re-validate (P9-S5)**: before preview validation the server performs a bounded, deterministic reference repair pass (no LLM semantic rewrite): `selected` resolves to the selected object ID when exactly one object is selected; a reference value that is not an existing ID but uniquely matches a project object name (case-insensitive) resolves to that object's ID. Each replacement is recorded in `plan.repairs[]`, then the Validator runs again; multiple selections, ambiguous names or unresolved references are left untouched and keep their `issues`.
- **AI Retry Boundary**: general LLM rewriting/multi-turn correction is not auto-executed in this baseline; it must not silently change semantics, auto-create missing objects or bypass the Validator
- **Human-in-the-Loop**: Every plan with commands is previewed first; the client submits `/api/omcom` per command only after the user explicitly clicks Apply; multi-step, high-risk or low-confidence (< 0.8) plans show an additional warning

### 3.6 Plan and Preview Protocol

Alongside the compatibility fields `commands`/`summary`/`reply`, `/api/amir/translate` and `/api/amir/chat` responses must carry `plan`: the execution plan produced by AMIR. See the [API reference](../reference/API.md#amir-endpoints) for the response shape.

| Field | Meaning |
|---|---|
| `steps[].index` | Step number (1-based) |
| `steps[].agent` | Producing domain agent: `building` / `civil` / `plant` / `mechanical` / `general` |
| `steps[].summary` | Natural-language summary of the step's commands |
| `steps[].explanation` | Model-provided rationale (optional) |
| `steps[].confidence` | 0..1; defaults to 0.5 |
| `steps[].risk` | `low` / `medium` / `high` |
| `steps[].commands[]` | `OmniCommand` JSON array for the step |
| `steps[].issues[]` | `{code, message}`; raw validator message plus stable code |
| `confidence` | Minimum confidence across steps (conservative) |
| `risk` | Highest risk across steps |
| `can_apply` | `true` only when every step has at least one command and no issues |
| `requires_confirmation` | `true` whenever the plan has steps; the UI must require explicit confirmation before applying |
| `warnings` | Non-blocking orchestration/conflict warnings |
| `repairs[]` | Auto-correction records: `{step, field, from, to, reason}`; `reason` is `selected_ref` or `name_match` |
| `sources[]` | Matched local guidance citations: `{id, title, source, snippet}`; empty when nothing matches (§4.3) |

**Risk classification:**

- `low`: create object/sketch/feature, define/publish component, create series, export, query, undo/redo.
- `medium`: modify, move, set property, relationship additions, lifecycle records, work orders, schedule/cost/progress updates.
- `high`: delete object/lifecycle record, remove containment, boolean operation, import file, unknown intent.

**Stable issue codes:** `not_found`, `empty_name`, `invalid_type`, `out_of_range`, `permission_denied`, `duplicate`, `unsupported_intent`, `malformed_command`, `validation_failed`.

**Client obligations:**

1. After receiving a response, render only the plan preview (steps with agent attribution, commands, confidence, risk, issues, warnings, auto-correction records, cited sources); **never auto-call `/api/omcom`**.
2. Disable Apply and show issues when `can_apply=false`; when `requires_confirmation=true` the user must explicitly click Apply.
3. Apply step commands in order and collect warnings; stop on the first failed command, show the error and refresh model state for commands that already succeeded.
4. Show visible warnings with accessible text for low confidence (`confidence < 0.8`), high risk or multi-step plans (colour must not be the only signal).
5. Show auto-correction records in the preview (escaped rendering) and keep explicit Apply confirmation; requests should carry the current selection (`selected_ids`) so `selected` references can resolve.

## 4. AI Integration

### 4.1 LLM Integration Methods

AMIR supports multiple LLM integration methods:

| Method | Use Case | Advantage | Disadvantage |
|--------|----------|-----------|-------------|
| Function Calling | OpenAI / Anthropic | Structured output, high reliability | Cloud-dependent |
| Local LLM | Llama 3 / Qwen | Data stays on-premises, offline capable | Relatively weaker capability |
| Prompt Template | All LLMs | Universal compatibility | Unstable output, needs validation |

### 4.2 Structured Output

AMIR uses JSON internally for structured intent representation, and the **final output is typed Omcom commands** (serialized OmniCommand). The pipeline:

1. LLM returns structured JSON (via function calling or JSON mode)
2. AMIR processes the JSON intent
3. AMIR generates typed OmniCommand envelopes as the final output

```
LLM Output (JSON structured intent):
  {
    "intent": "create_wall",
    ...
  }

AMIR Output (OmniCommand envelopes, JSON):
  { "action": CREATE_OBJECT, "actor": {"type": "AI_AGENT"}, ... }
```

### 4.3 RAG Enhancement

For engineering standards and specification queries, AMIR uses a **local, opt-out lexical retrieval baseline** (P9-S4):

- **Local corpus**: bundled project-authored guidance at `fixtures/standards/omnim-engineering-guidance.md`, split into chunks by `## [ID] Title` with keyword lines; it is non-normative example guidance and does not reproduce or replace copyrighted standard text. Deployers may replace the corpus and rebuild the index.
- **Retrieval**: deterministic in-process BM25-style lexical search (ASCII words + CJK character/keyword tokens), top 3 with a minimum relevance threshold; no external embedding service, network access or vector database.
- **Injection and citations**: matched clauses are injected into the LLM prompt context by ID/title/source/text; the response's `plan.sources[] = [{id, title, source, snippet}]` contains only matched clauses for UI attribution.
- **Privacy boundary**: retrieval and corpus reads stay local in the server process; no new telemetry or logs record queries/clauses. With a cloud LLM provider, matched clauses are sent to that provider as part of the prompt context (same as project context). Set `AMIR_RAG=0|false|off` to disable retrieval completely.
- **UI obligations**: the plan preview lists cited sources (ID, title, path, snippet), renders all text escaped as untrusted content (no `dangerouslySetInnerHTML`), and labels them as local guidance rather than normative code text.
- **Non-goals**: no vector embeddings, reranking, external standard crawling or compliance certification in this baseline; retrieved hits do not weaken Omcom Validator checks.

## 5. Reverse Parsing (Model → Commands)

The reverse direction (model state or an object selection → natural language descriptions,
and conceptually a model → Omcom command log) enables:
- AI interpretation of existing designs and project records
- Natural language inspection of imported models and lifecycle data
- Change detection and diffing
- Instruction-level versioning (a full model→OmniCommand-script reverse parser is part of the original vision captured in [RFC-0001](../RFC/RFC-0001-omcom-text-dsl.md); "model → text" renderability there)

### Reverse Parsing Strategy
1. **Geometry Simplification**: Convert complex geometry to parametric representations where possible
2. **Object Classification**: Identify and classify objects to appropriate ObjectType
3. **Property Extraction**: Extract properties and property sets
4. **Relation Detection**: Discover containment and connection relationships
5. **Instruction Sequencing**: Order operations logically (create → modify → connect)

## 6. Versioning and Compatibility

As a pure translation layer, AMIR's version relates to its LLM integration interface:
- **AMIR v1**: Function Calling-based structured output, generating Typed OmniCommand commands
- Version compatibility is guaranteed by the corresponding Omcom schema (`omcom.proto`)

## 7. Open Questions

- Should AMIR run on client or server, or hybrid?
- How to evaluate the quality and correctness of AI-generated Omcom commands?
- Should AI-generated instructions have priority ordering or permission control?
- How to handle context maintenance in multi-turn conversations?
