use super::LlmProvider;
use crate::AmirError;
use async_trait::async_trait;
use std::collections::HashMap;

pub struct MockProvider {
    responses: HashMap<&'static str, String>,
    /// Per-domain agent responses keyed by (agent domain, lower-case phrase).
    agent_responses: HashMap<(&'static str, &'static str), String>,
}

impl MockProvider {
    pub fn new() -> Self {
        let mut responses = HashMap::new();

        responses.insert(
            "create a wall",
            r#"{"intent":"create_object","domain":"building","object_type":"wall","object_name":"Wall-1","parameters":{"length":5.0,"height":3.0,"thickness":0.2},"entities":[{"entity_type":"object_type","value":"wall"},{"entity_type":"dimension","value":"5m"},{"entity_type":"dimension","value":"3m"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create wall",
            r#"{"intent":"create_object","domain":"building","object_type":"wall","object_name":"Wall-1","parameters":{"length":5.0,"height":3.0,"thickness":0.2},"entities":[{"entity_type":"object_type","value":"wall"},{"entity_type":"dimension","value":"5m"},{"entity_type":"dimension","value":"3m"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create wall 5m",
            r#"{"intent":"create_object","domain":"building","object_type":"wall","object_name":"Wall-1","parameters":{"length":5.0,"height":3.0,"thickness":0.2},"entities":[{"entity_type":"object_type","value":"wall"},{"entity_type":"dimension","value":"5m"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create a beam",
            r#"{"intent":"create_object","domain":"building","object_type":"beam","object_name":"Beam-1","parameters":{"length":6.0,"width":0.3,"height":0.5},"entities":[{"entity_type":"object_type","value":"beam"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create beam",
            r#"{"intent":"create_object","domain":"building","object_type":"beam","object_name":"Beam-1","parameters":{"length":6.0,"width":0.3,"height":0.5},"entities":[{"entity_type":"object_type","value":"beam"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create a column",
            r#"{"intent":"create_object","domain":"building","object_type":"column","object_name":"Column-1","parameters":{"height":3.0,"width":0.4,"depth":0.4},"entities":[{"entity_type":"object_type","value":"column"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create column",
            r#"{"intent":"create_object","domain":"building","object_type":"column","object_name":"Column-1","parameters":{"height":3.0,"width":0.4,"depth":0.4},"entities":[{"entity_type":"object_type","value":"column"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create slab",
            r#"{"intent":"create_object","domain":"building","object_type":"slab","object_name":"Slab-1","parameters":{"length":10.0,"width":8.0,"thickness":0.2},"entities":[{"entity_type":"object_type","value":"slab"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create road",
            r#"{"intent":"create_object","domain":"civil","object_type":"road","object_name":"Road-1","parameters":{"length":100.0,"width":7.0,"thickness":0.3},"entities":[{"entity_type":"object_type","value":"road"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "create pipe",
            r#"{"intent":"create_object","domain":"plant","object_type":"pipe","object_name":"Pipe-1","parameters":{"length":10.0,"radius":0.15},"entities":[{"entity_type":"object_type","value":"pipe"}],"confidence":0.95}"#.into(),
        );

        responses.insert(
            "delete",
            r#"{"intent":"delete_object","domain":"general","target_ref":"selected","entities":[{"entity_type":"object_reference","value":"selected"}],"confidence":0.9}"#.into(),
        );

        responses.insert(
            "modify",
            r#"{"intent":"modify_object","domain":"general","target_ref":"selected","parameters":{"name":"Modified-1"},"entities":[{"entity_type":"object_reference","value":"selected"}],"confidence":0.85}"#.into(),
        );

        responses.insert(
            "fire rated wall guidance",
            r#"{"intent":"create_object","domain":"building","object_type":"wall","object_name":"RatedWall","parameters":{"length":5.0,"height":3.0,"thickness":0.2},"entities":[],"confidence":0.93,"explanation":"Follows local guidance STD-WALL-01: start rated walls at 200 mm thickness."}"#.into(),
        );
        responses.insert(
            "create wall and column",
            r#"{"steps":[
              {"intent":"create_object","domain":"building","object_type":"wall","object_name":"PlanWall","parameters":{"length":5.0,"height":3.0,"thickness":0.2},"entities":[],"confidence":0.92,"explanation":"Create the requested wall first."},
              {"intent":"create_object","domain":"building","object_type":"column","object_name":"PlanColumn","parameters":{"height":3.0,"width":0.4,"depth":0.4},"entities":[],"confidence":0.88,"explanation":"Add the requested column next."}
            ]}"#.into(),
        );
        responses.insert(
            "delete selected object",
            r#"{"intent":"delete_object","domain":"general","target_ref":"selected","entities":[],"confidence":0.9,"explanation":"Delete the currently selected object."}"#.into(),
        );
        responses.insert(
            "delete wall by name",
            r#"{"intent":"delete_object","domain":"building","target_ref":"ByNameWall","entities":[],"confidence":0.9,"explanation":"Delete the wall referenced by name."}"#.into(),
        );
        responses.insert(
            "delete missing wall",
            r#"{"intent":"delete_object","domain":"building","target_ref":"missing-wall","entities":[],"confidence":0.91,"explanation":"Delete the referenced wall."}"#.into(),
        );
        responses.insert(
            "maybe create a wall",
            r#"{"intent":"create_object","domain":"building","object_type":"wall","object_name":"UnsureWall","parameters":{"length":5.0,"height":3.0,"thickness":0.2},"entities":[],"confidence":0.45,"explanation":"The request is ambiguous."}"#.into(),
        );
        responses.insert(
            "user input: create a wall",
            r#"{"intent":"create_object","domain":"building","object_type":"wall","object_name":"MainWall","parameters":{"length":5.0,"height":3.0,"thickness":0.2},"entities":[{"entity_type":"object_type","value":"wall"}],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "user input: create a wall named mainwall",
            r#"{"intent":"create_object","domain":"building","object_type":"wall","object_name":"MainWall","parameters":{"length":5.0,"height":3.0},"entities":[{"entity_type":"object_type","value":"wall"}],"confidence":0.95}"#.into(),
        );

        responses.insert(
            "undo",
            r#"{"intent":"undo","domain":"general","entities":[],"confidence":0.95}"#.into(),
        );
        responses.insert(
            "redo",
            r#"{"intent":"redo","domain":"general","entities":[],"confidence":0.95}"#.into(),
        );

        responses.insert(
            "how many",
            r#"{"intent":"query_model","domain":"general","parameters":{"query":"count all objects"},"entities":[],"confidence":0.8}"#.into(),
        );

        let mut agent_responses = HashMap::new();
        agent_responses.insert(
            ("building", "create wall and pipe"),
            r#"{"intent":"create_object","domain":"building","object_type":"wall","object_name":"AgentWall","parameters":{"length":5.0,"height":3.0,"thickness":0.2},"entities":[],"confidence":0.92,"explanation":"Building agent: create the requested wall."}"#.into(),
        );
        agent_responses.insert(
            ("plant", "create wall and pipe"),
            r#"{"intent":"create_object","domain":"plant","object_type":"pipe","object_name":"AgentPipe","parameters":{"length":10.0,"radius":0.15},"entities":[],"confidence":0.9,"explanation":"Plant agent: route the requested pipe."}"#.into(),
        );

        Self {
            responses,
            agent_responses,
        }
    }

    fn match_response(&self, variant: &str) -> Option<String> {
        // Deterministic longest-key match: "create wall and column" must not
        // be shadowed by the shorter "create wall" entry regardless of the
        // HashMap iteration order.
        self.responses
            .iter()
            .filter(|(key, _)| variant.contains(*key))
            .max_by_key(|(key, _)| key.len())
            .map(|(_, value)| value.clone())
    }

    fn agent_domain(system_prompt: &str) -> Option<&str> {
        let inner = system_prompt.split("[agent:").nth(1)?;
        inner.split(']').next().map(str::trim)
    }

    fn match_agent_response(&self, domain: &str, variant: &str) -> Option<String> {
        self.agent_responses
            .iter()
            .filter(|((d, key), _)| *d == domain && variant.contains(*key))
            .max_by_key(|((_, key), _)| key.len())
            .map(|(_, value)| value.clone())
    }

    fn find_agent_response(&self, domain: &str, prompt: &str) -> Option<String> {
        let input = Self::current_user_input(prompt).unwrap_or(prompt);
        let lower_input = input.to_lowercase();
        let normalized_input = lower_input
            .replace(" a ", " ")
            .replace(" an ", " ")
            .replace(" the ", " ");
        let normalized_input = normalized_input
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        self.match_agent_response(domain, &lower_input)
            .or_else(|| self.match_agent_response(domain, &normalized_input))
    }

    fn current_user_input(prompt: &str) -> Option<&str> {
        let lower = prompt.to_lowercase();
        let idx = lower
            .rfind("user input: ")
            .or_else(|| lower.rfind("user: "))?;
        let rest = prompt.get(idx..)?;
        rest.split_once(": ").map(|(_, value)| value.trim())
    }

    fn find_mock_response(&self, system_prompt: &str, prompt: &str) -> Option<String> {
        if let Some(domain) = Self::agent_domain(system_prompt) {
            if let Some(found) = self.find_agent_response(domain, prompt) {
                return Some(found);
            }
        }
        // Multi-turn chat prompts embed previous conversation + project context
        // before the latest "User input:" line; match the latest input first so
        // an older turn cannot shadow the current request.
        if let Some(input) = Self::current_user_input(prompt) {
            let lower_input = input.to_lowercase();
            let normalized_input = lower_input
                .replace(" a ", " ")
                .replace(" an ", " ")
                .replace(" the ", " ");
            let normalized_input = normalized_input
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if let Some(found) = self
                .match_response(&lower_input)
                .or_else(|| self.match_response(&normalized_input))
            {
                return Some(found);
            }
        }

        let lower = prompt.to_lowercase();
        let normalized = lower
            .replace(" a ", " ")
            .replace(" an ", " ")
            .replace(" the ", " ");
        let normalized = normalized.split_whitespace().collect::<Vec<_>>().join(" ");

        if let Some(found) = self
            .match_response(&lower)
            .or_else(|| self.match_response(&normalized))
        {
            return Some(found);
        }

        for prefix in &["user input: ", "user: "] {
            if let Some(rest) = lower.strip_prefix(prefix) {
                let rest_normalized = rest
                    .replace(" a ", " ")
                    .replace(" an ", " ")
                    .replace(" the ", " ");
                let rest_normalized = rest_normalized
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                if let Some(found) = self
                    .match_response(rest)
                    .or_else(|| self.match_response(&rest_normalized))
                {
                    return Some(found);
                }
            }
        }

        None
    }

    fn fallback_response(&self, user_prompt: &str) -> String {
        serde_json::json!({
            "intent": "unknown",
            "domain": "general",
            "original_text": user_prompt,
            "parameters": {},
            "modifications": {},
            "entities": [],
            "confidence": 0.0,
        })
        .to_string()
    }
}

#[async_trait]
impl LlmProvider for MockProvider {
    async fn structured_completion(
        &self,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<serde_json::Value, AmirError> {
        let response = self
            .find_mock_response(system_prompt, user_prompt)
            .unwrap_or_else(|| self.fallback_response(user_prompt));

        serde_json::from_str(&response)
            .map_err(|e| AmirError::ParseError(format!("Mock parse error: {}", e)))
    }

    async fn completion(
        &self,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<String, AmirError> {
        Ok(self
            .find_mock_response(system_prompt, user_prompt)
            .unwrap_or_else(|| format!("Mock response for: {}", user_prompt)))
    }

    fn provider_name(&self) -> &str {
        "mock"
    }
}
