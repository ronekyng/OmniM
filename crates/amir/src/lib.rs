pub mod context;
pub mod feedback;
pub mod generator;
pub mod intent;
pub mod llm;
pub mod orchestrator;
pub mod prompt_parser;
pub mod rag;
pub mod reverse;
pub mod templates;
pub mod types;

use context::SessionManager;
use generator::OmcomGenerator;
use intent::IntentClassifier;
use llm::{create_provider, ProviderConfig};
use orchestrator::Orchestrator;
use prompt_parser::PromptParser;
use rag::RagIndex;
use reverse::ReverseParser;
use std::sync::Arc;

pub use types::*;

/// AMIR 引擎 — 一切从这里开始
pub struct AmirEngine {
    prompt_parser: PromptParser,
    intent_classifier: IntentClassifier,
    orchestrator: Orchestrator,
    generator: OmcomGenerator,
    reverse_parser: ReverseParser,
    session_manager: SessionManager,
    rag: RagIndex,
    rag_enabled: bool,
}

impl AmirEngine {
    /// 创建一个新的 AMIR 引擎实例
    pub fn new(config: AmirConfig) -> Result<Self, AmirError> {
        let provider = create_provider(&config.to_provider_config())?;
        let provider = Arc::from(provider);
        let rag_enabled = config.rag_enabled;

        Ok(Self {
            prompt_parser: PromptParser::new(Arc::clone(&provider)),
            intent_classifier: IntentClassifier::new(),
            orchestrator: Orchestrator::new(),
            generator: OmcomGenerator::new(),
            reverse_parser: ReverseParser::new(provider),
            session_manager: SessionManager::new(),
            rag: RagIndex::bundled(),
            rag_enabled,
        })
    }

    /// 正向翻译：自然语言 → Omcom 指令
    pub async fn translate(
        &self,
        text: &str,
        selected_ids: &[String],
    ) -> Result<AmirTranslateResponse, AmirError> {
        self.translate_with_context(text, selected_ids, None).await
    }

    /// 正向翻译（带项目上下文）
    pub async fn translate_with_context(
        &self,
        text: &str,
        selected_ids: &[String],
        project_context: Option<&str>,
    ) -> Result<AmirTranslateResponse, AmirError> {
        let (commands, plan, warnings) = self
            .build_plan_from_text(text, selected_ids, project_context)
            .await?;

        let mut errors = warnings;
        for step in &plan.steps {
            for issue in &step.issues {
                errors.push(issue.message.clone());
            }
        }

        let summary = self.reverse_parser.commands_to_nl(&commands).await?;
        let cmd_values: Vec<serde_json::Value> = commands
            .iter()
            .map(|c| serde_json::to_value(c).unwrap_or_default())
            .collect();

        Ok(AmirTranslateResponse {
            success: plan.can_apply && errors.is_empty(),
            commands: cmd_values,
            summary,
            errors,
            plan,
        })
    }

    /// 多轮对话
    pub async fn chat(
        &self,
        session_id: Option<String>,
        text: &str,
        selected_ids: &[String],
    ) -> Result<AmirChatResponse, AmirError> {
        self.chat_with_context(session_id, text, selected_ids, None)
            .await
    }

    /// 多轮对话（带项目上下文）
    pub async fn chat_with_context(
        &self,
        session_id: Option<String>,
        text: &str,
        selected_ids: &[String],
        project_context: Option<&str>,
    ) -> Result<AmirChatResponse, AmirError> {
        let session_id = self.session_manager.get_or_create(session_id);
        self.session_manager.add_user_message(&session_id, text);

        let context_text = self.session_manager.build_context(&session_id);

        let full_context = match project_context {
            Some(ctx) if !ctx.is_empty() => Some(format!(
                "{}\n\nPrevious conversation:\n{}",
                ctx, context_text
            )),
            _ => Some(format!("Previous conversation:\n{}", context_text)),
        };

        let (commands, plan, _warnings) = self
            .build_plan_from_text(text, selected_ids, full_context.as_deref())
            .await?;

        let summary = self.reverse_parser.commands_to_nl(&commands).await?;
        let cmd_values: Vec<serde_json::Value> = commands
            .iter()
            .map(|c| serde_json::to_value(c).unwrap_or_default())
            .collect();

        self.session_manager
            .add_assistant_message(&session_id, &summary);

        Ok(AmirChatResponse {
            session_id,
            reply: summary.clone(),
            commands: cmd_values,
            summary,
            plan,
        })
    }

    /// Parse (possibly multi-step) LLM output, classify intents, generate typed
    /// commands, and assemble a previewable `AmirPlan` without executing it.
    async fn build_plan_from_text(
        &self,
        text: &str,
        selected_ids: &[String],
        project_context: Option<&str>,
    ) -> Result<(Vec<omnim_core::OmniCommand>, AmirPlan, Vec<String>), AmirError> {
        // P9-S4: retrieve local guidance first, then append it to the prompt
        // context. Retrieval is deterministic and never touches the network.
        let rag_hits = if self.rag_enabled {
            self.rag.search(text, 3)
        } else {
            Vec::new()
        };
        let sources: Vec<AmirSource> = rag_hits.iter().map(|hit| hit.source.clone()).collect();

        let mut prompt_context = project_context.unwrap_or_default().to_string();
        if !rag_hits.is_empty() {
            if !prompt_context.is_empty() {
                prompt_context.push_str("\n\n");
            }
            prompt_context.push_str(
                "Local engineering guidance (reference only; cite IDs; not normative code text):\n",
            );
            prompt_context.push_str(&RagIndex::format_context(&rag_hits));
        }
        let prompt_context_ref = if prompt_context.is_empty() {
            None
        } else {
            Some(prompt_context.as_str())
        };

        let detected_domains = self.orchestrator.detect_domains(text);
        let llm_steps = if detected_domains.len() > 1 {
            // P9-S6: cross-domain request — one scoped agent pass per detected
            // domain, merged in the orchestrator's fixed domain order.
            let mut merged = Vec::new();
            for domain in &detected_domains {
                let mut agent_steps = self
                    .prompt_parser
                    .parse_plan_for_agent(domain, text, selected_ids, prompt_context_ref)
                    .await?;
                for step in &mut agent_steps {
                    step.domain = domain.as_str().to_string();
                }
                merged.extend(agent_steps);
            }
            merged
        } else {
            self.prompt_parser
                .parse_plan(text, selected_ids, prompt_context_ref)
                .await?
        };

        let mut parsed_intents = Vec::with_capacity(llm_steps.len());
        for llm_step in llm_steps {
            let mut parsed = self.intent_classifier.classify(llm_step).await?;
            parsed.original_text = text.to_string();
            parsed_intents.push(parsed);
        }

        let (ordered_intents, conflicts, _plan) =
            self.orchestrator.orchestrate_explicit(&parsed_intents)?;

        let warnings: Vec<String> = conflicts
            .iter()
            .map(|c| format!("[{}] {}", Into::<&str>::into(&c.severity), c.message))
            .collect();

        let mut steps = Vec::new();
        let mut all_commands = Vec::new();

        for (i, intent) in ordered_intents.iter().enumerate() {
            let risk = intent_risk(&intent.intent);
            let mut issues = Vec::new();
            let (commands, summary) = match self.generator.generate(intent) {
                Ok(cmds) => {
                    let summary = self.reverse_parser.commands_to_nl(&cmds).await?;
                    (cmds, summary)
                }
                Err(AmirError::UnsupportedIntent(message)) => {
                    issues.push(AmirPlanIssue {
                        code: "unsupported_intent".into(),
                        message,
                    });
                    (Vec::new(), "No operation".to_string())
                }
                Err(e) => return Err(e),
            };

            let command_values = commands
                .iter()
                .map(|c| serde_json::to_value(c).unwrap_or_default())
                .collect::<Vec<_>>();
            all_commands.extend(commands);

            steps.push(AmirPlanStep {
                index: i + 1,
                agent: intent.domain.as_str().to_string(),
                summary,
                explanation: intent.explanation.clone(),
                confidence: intent.confidence.clamp(0.0, 1.0),
                risk,
                commands: command_values,
                issues,
            });
        }

        let confidence = if steps.is_empty() {
            0.0
        } else {
            steps.iter().map(|s| s.confidence).fold(1.0_f64, f64::min)
        };
        let risk = steps
            .iter()
            .map(|s| s.risk)
            .fold(AmirRisk::Low, AmirRisk::max);
        let can_apply = !steps.is_empty()
            && steps
                .iter()
                .all(|s| !s.commands.is_empty() && s.issues.is_empty());
        let requires_confirmation = !steps.is_empty();

        let plan = AmirPlan {
            steps,
            confidence,
            risk,
            can_apply,
            requires_confirmation,
            warnings: warnings.clone(),
            repairs: Vec::new(),
            sources,
        };

        Ok((all_commands, plan, warnings))
    }

    /// 反向描述：模型 → 自然语言
    pub async fn describe(
        &self,
        object_ids: Option<&[String]>,
        format: &str,
    ) -> Result<DescribeResponse, AmirError> {
        let description = self.reverse_parser.describe(object_ids, format).await?;
        Ok(DescribeResponse { description })
    }

    /// 验证错误 → 自然语言
    pub fn explain_errors(&self, errors: &[String], context: Option<&str>) -> ExplainResponse {
        let explanations: Vec<String> = errors
            .iter()
            .map(|e| feedback::translate_error(e, context.unwrap_or("")))
            .collect();
        ExplainResponse { explanations }
    }
}

/// AMIR 配置
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AmirConfig {
    /// LLM 供应商： "openai" 或 "anthropic"
    pub provider: String,
    /// API key (可从环境变量读取)
    pub api_key: Option<String>,
    /// 模型名称（可选，使用供应商默认值）
    pub model: Option<String>,
    /// 自定义 base_url（可选，用于代理或自部署兼容 API）
    pub base_url: Option<String>,
    /// 温度参数
    pub temperature: Option<f64>,
    /// 最大 token 数
    pub max_tokens: Option<u32>,
    /// P9-S4: local guidance retrieval (default on; `AMIR_RAG=0|false|off` disables)
    #[serde(default = "default_rag_enabled")]
    pub rag_enabled: bool,
}

fn default_rag_enabled() -> bool {
    true
}

impl AmirConfig {
    /// 从环境变量创建配置
    pub fn from_env() -> Result<Self, AmirError> {
        let provider = std::env::var("AMIR_PROVIDER").unwrap_or_else(|_| "mock".to_string());
        let rag_enabled = std::env::var("AMIR_RAG")
            .map(|v| !matches!(v.to_lowercase().as_str(), "0" | "false" | "off" | "no"))
            .unwrap_or(true);

        Ok(Self {
            provider,
            api_key: std::env::var("AMIR_API_KEY").ok(),
            model: std::env::var("AMIR_MODEL").ok(),
            base_url: std::env::var("AMIR_BASE_URL").ok(),
            temperature: std::env::var("AMIR_TEMPERATURE")
                .ok()
                .and_then(|v| v.parse().ok()),
            max_tokens: std::env::var("AMIR_MAX_TOKENS")
                .ok()
                .and_then(|v| v.parse().ok()),
            rag_enabled,
        })
    }

    pub fn to_provider_config(&self) -> ProviderConfig {
        ProviderConfig {
            provider: self.provider.clone(),
            api_key: self.api_key.clone(),
            model: self.model.clone(),
            base_url: self.base_url.clone(),
            temperature: self.temperature.unwrap_or(0.1),
            max_tokens: self.max_tokens.unwrap_or(1024),
        }
    }
}

impl Default for AmirConfig {
    fn default() -> Self {
        Self {
            provider: "mock".to_string(),
            api_key: None,
            model: None,
            base_url: None,
            temperature: Some(0.1),
            max_tokens: Some(1024),
            rag_enabled: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_engine() -> AmirEngine {
        AmirEngine::new(AmirConfig::default()).expect("mock engine")
    }

    #[tokio::test]
    async fn multi_step_chat_builds_previewable_plan_without_executing() {
        let engine = mock_engine();
        let resp = engine
            .chat(None, "create wall and column", &[])
            .await
            .expect("chat plan");

        assert_eq!(resp.plan.steps.len(), 2);
        assert_eq!(resp.plan.steps[0].agent, "building");
        assert_eq!(resp.plan.steps[1].agent, "building");
        assert_eq!(resp.plan.steps[0].index, 1);
        assert_eq!(resp.plan.steps[1].index, 2);
        assert!(resp.plan.steps[0].summary.contains("Wall"));
        assert!(resp.plan.steps[1].summary.contains("Column"));
        assert_eq!(resp.plan.steps[0].commands.len(), 1);
        assert_eq!(resp.plan.steps[1].commands.len(), 1);
        assert!(resp.plan.steps[0].explanation.is_some());
        assert!((resp.plan.confidence - 0.88).abs() < 1e-9);
        assert_eq!(resp.plan.risk, AmirRisk::Low);
        assert!(resp.plan.can_apply);
        assert!(resp.plan.requires_confirmation);
        assert!(resp.plan.warnings.is_empty());
        assert_eq!(resp.commands.len(), 2);
    }

    #[tokio::test]
    async fn rag_attaches_citations_and_can_be_disabled() {
        let engine = mock_engine();
        let resp = engine
            .chat(None, "fire rated wall guidance", &[])
            .await
            .expect("rag plan");
        assert!(!resp.plan.sources.is_empty());
        assert_eq!(resp.plan.sources[0].id, "STD-WALL-01");
        assert!(resp
            .plan
            .sources
            .iter()
            .all(|source| source.source.starts_with("fixtures/standards/")
                && !source.source.starts_with("http")));
        assert!(resp.plan.sources[0].snippet.contains("200 mm"));
        assert!(resp.plan.steps[0].summary.contains("RatedWall"));

        let disabled = AmirEngine::new(AmirConfig {
            rag_enabled: false,
            ..Default::default()
        })
        .expect("mock engine without rag");
        let resp = disabled
            .chat(None, "fire rated wall guidance", &[])
            .await
            .expect("plan without rag");
        assert!(resp.plan.sources.is_empty());
    }

    #[tokio::test]
    async fn cross_domain_request_uses_domain_agents() {
        let engine = mock_engine();
        let resp = engine
            .chat(None, "create wall and pipe", &[])
            .await
            .expect("multi-agent plan");

        assert_eq!(resp.plan.steps.len(), 2);
        assert_eq!(resp.plan.steps[0].agent, "building");
        assert_eq!(resp.plan.steps[1].agent, "plant");
        assert!(resp.plan.steps[0].summary.contains("AgentWall"));
        assert!(resp.plan.steps[1].summary.contains("AgentPipe"));
        assert!(resp.plan.steps[0]
            .explanation
            .as_deref()
            .unwrap_or("")
            .contains("Building agent"));
        assert!(resp.plan.steps[1]
            .explanation
            .as_deref()
            .unwrap_or("")
            .contains("Plant agent"));
        assert!((resp.plan.confidence - 0.9).abs() < 1e-9);
        assert_eq!(resp.plan.risk, AmirRisk::Low);
        assert!(resp.plan.can_apply);
        assert!(resp.plan.requires_confirmation);
        assert_eq!(resp.commands.len(), 2);
    }

    #[tokio::test]
    async fn delete_plan_is_high_risk_and_explained() {
        let engine = mock_engine();
        let resp = engine
            .translate("delete missing wall", &[])
            .await
            .expect("translate plan");

        assert_eq!(resp.plan.steps.len(), 1);
        assert_eq!(resp.plan.risk, AmirRisk::High);
        assert_eq!(resp.plan.steps[0].risk, AmirRisk::High);
        assert!((resp.plan.confidence - 0.91).abs() < 1e-9);
        assert_eq!(resp.errors.len(), 0);
    }

    #[tokio::test]
    async fn low_confidence_plan_carries_model_confidence() {
        let engine = mock_engine();
        let resp = engine
            .chat(None, "maybe create a wall", &[])
            .await
            .expect("low confidence plan");

        assert!((resp.plan.confidence - 0.45).abs() < 1e-9);
        assert_eq!(resp.plan.risk, AmirRisk::Low);
        assert!(resp.plan.can_apply);
        assert!(resp.plan.requires_confirmation);
    }

    #[tokio::test]
    async fn unknown_intent_becomes_non_applicable_plan_issue() {
        let engine = mock_engine();
        let resp = engine
            .translate("unrecognised gibberish request", &[])
            .await
            .expect("plan with issue");

        assert_eq!(resp.plan.steps.len(), 1);
        assert_eq!(resp.plan.steps[0].issues[0].code, "unsupported_intent");
        assert!(!resp.plan.can_apply);
        assert!(!resp.success);
        assert!(!resp.errors.is_empty());
    }
}
