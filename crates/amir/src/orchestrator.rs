use crate::types::*;
use std::collections::HashMap;

/// Domain agent system prompt (P9-S6). Shared by the prompt parser and the
/// orchestrator so the agent registry stays in one place.
pub fn domain_agent_prompt(domain: &Domain) -> &'static str {
    match domain {
        Domain::Building => {
            "You are the Building domain agent for OmniM. Focus only on walls, beams, columns, slabs, doors, windows, stairs, storeys and roofs. Do not return operations for other domains."
        }
        Domain::Civil => {
            "You are the Civil domain agent for OmniM. Focus only on roads, bridges, tunnels, dams, culverts and retaining walls. Do not return operations for other domains."
        }
        Domain::Plant => {
            "You are the Plant domain agent for OmniM. Focus only on tanks, pumps, valves, heat exchangers, reactors, pipes and structural steel. Do not return operations for other domains."
        }
        Domain::Mechanical => {
            "You are the Mechanical domain agent for OmniM. Focus only on parts, assemblies, fasteners, gears, shafts, bearings and motors. Do not return operations for other domains."
        }
        Domain::General => {
            "You are the General engineering agent for OmniM. Handle cross-cutting operations that are not specific to building, civil, plant or mechanical domains."
        }
    }
}

/// Orchestrator — 多智能体编排器
///
/// 将用户意图经过三步处理：
/// 1. decompose/detect_domains — 跨领域任务识别与智能体路由
/// 2. detect_conflicts — 冲突检测
/// 3. plan — 多步执行规划
pub struct Orchestrator {
    domain_templates: HashMap<Domain, String>,
}

impl Orchestrator {
    pub fn new() -> Self {
        let mut domain_templates = HashMap::new();
        for domain in [
            Domain::Building,
            Domain::Civil,
            Domain::Plant,
            Domain::Mechanical,
            Domain::General,
        ] {
            let prompt = domain_agent_prompt(&domain).to_string();
            domain_templates.insert(domain, prompt);
        }

        Self { domain_templates }
    }

    pub fn get_domain_prompt(&self, domain: &Domain) -> &str {
        self.domain_templates
            .get(domain)
            .unwrap_or(&self.domain_templates[&Domain::General])
    }

    pub fn route(&self, intent: &ParsedIntent) -> DomainRouting {
        DomainRouting::Specific(intent.domain.clone())
    }

    /// Detect domain agents mentioned by an English/Chinese request.
    /// Returns domains in fixed order building → civil → plant → mechanical;
    /// empty means no specific domain keyword was found.
    pub fn detect_domains(&self, text: &str) -> Vec<Domain> {
        let lower = text.to_lowercase();
        let groups: [(Domain, &[&str]); 4] = [
            (
                Domain::Building,
                &[
                    "wall", "beam", "column", "slab", "door", "window", "floor", "building",
                    "storey", "roof", "stair", "墙", "梁", "柱", "板", "门", "窗", "楼", "建筑",
                ],
            ),
            (
                Domain::Civil,
                &[
                    "road",
                    "bridge",
                    "tunnel",
                    "dam",
                    "culvert",
                    "retaining",
                    "道路",
                    "桥",
                    "隧道",
                    "坝",
                    "涵洞",
                ],
            ),
            (
                Domain::Plant,
                &[
                    "pipe",
                    "tank",
                    "pump",
                    "valve",
                    "heat_exchanger",
                    "reactor",
                    "plant",
                    "管道",
                    "储罐",
                    "泵",
                    "阀",
                    "工厂",
                    "装置",
                ],
            ),
            (
                Domain::Mechanical,
                &[
                    "part", "assembly", "fastener", "gear", "shaft", "bearing", "motor", "机械",
                    "零件", "装配", "齿轮", "轴", "轴承", "电机",
                ],
            ),
        ];

        let mut out = Vec::new();
        for (domain, keywords) in groups {
            if keywords.iter().any(|kw| lower.contains(kw)) {
                out.push(domain);
            }
        }
        out
    }

    /// 分解：检测单个意图是否涉及多领域，必要时拆分为子意图
    pub fn decompose(&self, intent: &ParsedIntent) -> DecomposedIntent {
        let text = intent.original_text.to_lowercase();
        let mut domains = Vec::new();
        let keywords: Vec<(&str, Domain)> = vec![
            ("wall", Domain::Building),
            ("beam", Domain::Building),
            ("column", Domain::Building),
            ("floor", Domain::Building),
            ("building", Domain::Building),
            ("door", Domain::Building),
            ("window", Domain::Building),
            ("road", Domain::Civil),
            ("bridge", Domain::Civil),
            ("tunnel", Domain::Civil),
            ("dam", Domain::Civil),
            ("pipe", Domain::Plant),
            ("tank", Domain::Plant),
            ("pump", Domain::Plant),
            ("valve", Domain::Plant),
            ("gear", Domain::Mechanical),
            ("shaft", Domain::Mechanical),
            ("bearing", Domain::Mechanical),
            ("motor", Domain::Mechanical),
        ];

        for (kw, d) in &keywords {
            if text.contains(kw) && !domains.contains(d) {
                domains.push(d.clone());
            }
        }

        if domains.is_empty() || domains.len() == 1 {
            return DecomposedIntent {
                sub_intents: vec![intent.clone()],
                domains: vec![intent.domain.clone()],
            };
        }

        let sub_intents = domains
            .iter()
            .map(|d| {
                let mut sub = intent.clone();
                sub.domain = d.clone();
                sub
            })
            .collect();

        DecomposedIntent {
            sub_intents,
            domains,
        }
    }

    /// 冲突检测：检查一组意图之间的冲突
    pub fn detect_conflicts(&self, intents: &[ParsedIntent]) -> Vec<Conflict> {
        let mut conflicts = Vec::new();
        let mut create_targets: HashMap<String, Vec<usize>> = HashMap::new();
        let mut delete_targets: HashMap<String, Vec<usize>> = HashMap::new();

        for (i, intent) in intents.iter().enumerate() {
            match &intent.intent {
                Intent::CreateObject { name: Some(n), .. } => {
                    create_targets.entry(n.clone()).or_default().push(i);
                }
                Intent::DeleteObject { target_ref } => {
                    delete_targets
                        .entry(target_ref.clone())
                        .or_default()
                        .push(i);
                }
                _ => {}
            }
        }

        for (name, create_indices) in &create_targets {
            if let Some(delete_indices) = delete_targets.get(name) {
                let mut involved = create_indices.clone();
                involved.extend(delete_indices.clone());
                conflicts.push(Conflict {
                    severity: ConflictSeverity::Warning,
                    message: format!(
                        "Create and delete both reference '{}' — possible ambiguity",
                        name
                    ),
                    involved_intents: involved,
                });
            }
        }

        conflicts
    }

    /// 规划：确定意图的执行顺序
    pub fn plan(&self, intents: &[ParsedIntent]) -> Plan {
        let mut steps = Vec::new();
        let mut ordering_notes = Vec::new();

        let mut deferred: Vec<usize> = Vec::new();

        for (i, intent) in intents.iter().enumerate() {
            match &intent.intent {
                Intent::CreateObject { .. } => {
                    steps.push(PlanStepKind::Execute { intent_index: i });
                }
                Intent::SetProperty { .. } => {
                    steps.push(PlanStepKind::Execute { intent_index: i });
                }
                Intent::AddContainment { .. } => {
                    deferred.push(i);
                    ordering_notes.push(format!(
                        "Intent {} (containment) deferred — parent/child must exist first",
                        i
                    ));
                }
                Intent::DeleteObject { .. } => {
                    steps.push(PlanStepKind::Execute { intent_index: i });
                    ordering_notes.push(format!(
                        "Intent {} (delete) placed first to avoid resource conflicts",
                        i
                    ));
                }
                _ => {
                    steps.push(PlanStepKind::Execute { intent_index: i });
                }
            }
        }

        for i in deferred {
            steps.push(PlanStepKind::Execute { intent_index: i });
        }

        Plan {
            steps,
            ordering_notes,
        }
    }

    /// 完整编排：分解 → 冲突检测 → 规划
    pub fn orchestrate(
        &self,
        intents: &[ParsedIntent],
    ) -> Result<(Vec<ParsedIntent>, Vec<Conflict>, Plan), AmirError> {
        let mut all_intents = Vec::new();
        for intent in intents {
            let decomposed = self.decompose(intent);
            all_intents.extend(decomposed.sub_intents);
        }

        self.orchestrate_explicit(&all_intents)
    }

    /// 显式多步计划编排：不对每个步骤做启发式领域拆分，保留 LLM 的步骤，
    /// 只做冲突检测与计划排序（P9 多步规划）。
    pub fn orchestrate_explicit(
        &self,
        intents: &[ParsedIntent],
    ) -> Result<(Vec<ParsedIntent>, Vec<Conflict>, Plan), AmirError> {
        let conflicts = self.detect_conflicts(intents);
        for c in &conflicts {
            if c.severity == ConflictSeverity::Error {
                return Err(AmirError::ConflictError(c.message.clone()));
            }
        }

        let plan = self.plan(intents);

        let mut ordered = Vec::new();
        for step in &plan.steps {
            if let PlanStepKind::Execute { intent_index } = step {
                if *intent_index < intents.len() {
                    ordered.push(intents[*intent_index].clone());
                }
            }
        }

        Ok((ordered, conflicts, plan))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DomainRouting {
    Specific(Domain),
    All,
    None,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_domains_returns_fixed_order_for_cross_domain_text() {
        let orchestrator = Orchestrator::new();
        assert_eq!(
            orchestrator.detect_domains("create wall and pipe"),
            vec![Domain::Building, Domain::Plant]
        );
        assert_eq!(
            orchestrator.detect_domains("创建墙和管道"),
            vec![Domain::Building, Domain::Plant]
        );
        assert_eq!(
            orchestrator.detect_domains("create road and gear"),
            vec![Domain::Civil, Domain::Mechanical]
        );
        assert!(orchestrator
            .detect_domains("delete selected object")
            .is_empty());
    }
}
