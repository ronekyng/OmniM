//! Local standards/guidance retrieval baseline (P9-S4, AMIR_SPEC §4.3).
//!
//! Deterministic in-process BM25-style lexical search over the bundled,
//! project-authored guidance corpus. No network, no external embedding
//! service, no vector database — the privacy boundary stays local.

use crate::types::AmirSource;
use std::cmp::Ordering;
use std::collections::HashSet;

/// Bundled corpus files (path, contents). The path is both the citation
/// source and the stable identifier prefix.
const CORPUS: &[(&str, &str)] = &[(
    "fixtures/standards/omnim-engineering-guidance.md",
    include_str!("../../../fixtures/standards/omnim-engineering-guidance.md"),
)];

const MIN_SCORE: f64 = 2.0;

#[derive(Debug, Clone)]
struct StandardChunk {
    id: String,
    title: String,
    source: String,
    body: String,
    keywords: Vec<String>,
}

/// One retrieval hit: UI citation plus the full clause body for prompt context.
#[derive(Debug, Clone)]
pub struct RagHit {
    pub source: AmirSource,
    pub body: String,
    pub score: f64,
}

/// In-memory index over local guidance clauses.
#[derive(Debug, Clone)]
pub struct RagIndex {
    chunks: Vec<StandardChunk>,
}

impl RagIndex {
    /// Build the hidden bundled index (default; no filesystem or network read at runtime).
    pub fn bundled() -> Self {
        Self::from_documents(CORPUS)
    }

    /// Build an index from `(source_path, markdown)` documents.
    pub fn from_documents(docs: &[(&str, &str)]) -> Self {
        let mut chunks = Vec::new();
        for (path, text) in docs {
            chunks.extend(parse_corpus(path, text));
        }
        Self { chunks }
    }

    /// Deterministic local lexical search; returns at most `top_k` hits above
    /// the relevance floor, ordered by score then stable clause ID.
    pub fn search(&self, query: &str, top_k: usize) -> Vec<RagHit> {
        if top_k == 0 || self.chunks.is_empty() {
            return Vec::new();
        }

        let q_tokens: HashSet<String> = tokenize(query).into_iter().collect();
        if q_tokens.is_empty() {
            return Vec::new();
        }
        let q_tokens: Vec<String> = {
            let mut list: Vec<String> = q_tokens.into_iter().collect();
            list.sort();
            list
        };

        let docs_tokens: Vec<Vec<String>> = self
            .chunks
            .iter()
            .map(|chunk| {
                tokenize(&format!(
                    "{} {} {}",
                    chunk.title,
                    chunk.body,
                    chunk.keywords.join(" ")
                ))
            })
            .collect();
        let n = self.chunks.len() as f64;
        let avgdl = docs_tokens.iter().map(|t| t.len()).sum::<usize>() as f64 / n.max(1.0);
        let avgdl = avgdl.max(1.0);

        let mut scored: Vec<(f64, usize)> = Vec::new();
        for (i, tokens) in docs_tokens.iter().enumerate() {
            let dl = tokens.len() as f64;
            let mut score = 0.0;
            for term in &q_tokens {
                let tf = tokens.iter().filter(|t| *t == term).count();
                if tf == 0 {
                    continue;
                }
                let df = docs_tokens
                    .iter()
                    .filter(|doc| doc.iter().any(|t| t == term))
                    .count() as f64;
                let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
                let k1 = 1.2;
                let b = 0.75;
                let denom = tf as f64 + k1 * (1.0 - b + b * dl / avgdl);
                score += idf * (tf as f64 * (k1 + 1.0)) / denom;
            }
            if score >= MIN_SCORE {
                scored.push((score, i));
            }
        }

        scored.sort_by(|(sa, ia), (sb, ib)| {
            sb.partial_cmp(sa)
                .unwrap_or(Ordering::Equal)
                .then_with(|| self.chunks[*ia].id.cmp(&self.chunks[*ib].id))
        });

        scored
            .into_iter()
            .take(top_k)
            .map(|(score, i)| {
                let chunk = &self.chunks[i];
                RagHit {
                    source: AmirSource {
                        id: chunk.id.clone(),
                        title: chunk.title.clone(),
                        source: chunk.source.clone(),
                        snippet: snippet(&chunk.body),
                    },
                    body: chunk.body.clone(),
                    score,
                }
            })
            .collect()
    }

    /// Render hits for prompt context with stable IDs so the model can cite them.
    pub fn format_context(hits: &[RagHit]) -> String {
        hits.iter()
            .map(|hit| format!("[{}] {}\n{}", hit.source.id, hit.source.title, hit.body))
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

fn parse_corpus(source_path: &str, text: &str) -> Vec<StandardChunk> {
    let mut chunks = Vec::new();
    let mut current: Option<(String, String, Vec<String>, Vec<String>)> = None;

    let flush = |current: &mut Option<(String, String, Vec<String>, Vec<String>)>,
                 chunks: &mut Vec<StandardChunk>| {
        if let Some((id, title, body_lines, keywords)) = current.take() {
            let body = body_lines.join("\n").trim().to_string();
            chunks.push(StandardChunk {
                source: format!("{}#{}", source_path, id),
                id,
                title,
                body,
                keywords,
            });
        }
    };

    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("## [") {
            flush(&mut current, &mut chunks);
            if let Some((id, title)) = rest.split_once("] ") {
                current = Some((
                    id.trim().to_string(),
                    title.trim().to_string(),
                    Vec::new(),
                    Vec::new(),
                ));
            }
            continue;
        }
        if let Some((_, _, body_lines, keywords)) = current.as_mut() {
            if let Some(rest) = trimmed.strip_prefix("Keywords:") {
                *keywords = rest
                    .split(',')
                    .map(|k| k.trim().to_string())
                    .filter(|k| !k.is_empty())
                    .collect();
            } else {
                body_lines.push(line.to_string());
            }
        }
    }
    flush(&mut current, &mut chunks);
    chunks
}

fn is_cjk(ch: char) -> bool {
    matches!(ch as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF)
}

fn is_cjk_stop(ch: char) -> bool {
    matches!(
        ch,
        '的' | '了'
            | '吗'
            | '呢'
            | '是'
            | '在'
            | '和'
            | '与'
            | '及'
            | '对'
            | '请'
            | '帮'
            | '我'
            | '你'
            | '它'
            | '这'
            | '那'
            | '要'
            | '有'
            | '个'
            | '一'
    )
}

fn is_stop_word(token: &str) -> bool {
    matches!(
        token,
        "the"
            | "and"
            | "for"
            | "with"
            | "that"
            | "this"
            | "from"
            | "are"
            | "was"
            | "were"
            | "have"
            | "has"
            | "had"
            | "not"
            | "but"
            | "you"
            | "your"
            | "can"
            | "will"
            | "should"
            | "would"
            | "could"
            | "into"
            | "about"
            | "when"
            | "what"
            | "which"
            | "where"
            | "how"
            | "why"
            | "who"
            | "a"
            | "an"
            | "of"
            | "to"
            | "in"
            | "on"
            | "at"
            | "by"
            | "as"
            | "or"
            | "is"
            | "be"
            | "it"
            | "if"
            | "do"
            | "does"
            | "did"
            | "my"
            | "we"
            | "our"
            | "use"
            | "using"
            | "need"
            | "needs"
            | "please"
            | "guidance"
            | "standard"
            | "standards"
    )
}

fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut ascii = String::new();

    let flush_ascii = |ascii: &mut String, tokens: &mut Vec<String>| {
        if ascii.len() >= 2 && !is_stop_word(ascii) {
            tokens.push(std::mem::take(ascii));
        } else {
            ascii.clear();
        }
    };

    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            ascii.push(ch.to_ascii_lowercase());
        } else {
            flush_ascii(&mut ascii, &mut tokens);
            if is_cjk(ch) && !is_cjk_stop(ch) {
                tokens.push(ch.to_string());
            }
        }
    }
    flush_ascii(&mut ascii, &mut tokens);
    tokens
}

fn snippet(body: &str) -> String {
    let single = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if single.chars().count() <= 180 {
        single
    } else {
        let mut out: String = single.chars().take(180).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrieves_wall_fire_guidance_with_citation() {
        let index = RagIndex::bundled();
        let hits = index.search("fire rated wall thickness", 3);
        assert!(!hits.is_empty());
        assert_eq!(hits[0].source.id, "STD-WALL-01");
        assert!(hits[0].source.source.starts_with("fixtures/standards/"));
        assert!(hits[0].source.source.ends_with("#STD-WALL-01"));
        assert!(hits[0].source.snippet.contains("200 mm"));
        assert!(hits[0].score >= MIN_SCORE);
    }

    #[test]
    fn retrieves_cjk_keywords() {
        let index = RagIndex::bundled();
        let hits = index.search("防火墙厚度", 3);
        assert!(!hits.is_empty());
        assert_eq!(hits[0].source.id, "STD-WALL-01");
    }

    #[test]
    fn unrelated_query_returns_no_sources() {
        let index = RagIndex::bundled();
        assert!(index.search("banana spaceship", 3).is_empty());
        assert!(index.search("", 3).is_empty());
        assert!(index.search("wall", 0).is_empty());
    }

    #[test]
    fn top_k_and_order_are_deterministic() {
        let index = RagIndex::bundled();
        let hits = index.search("pipe routing connector branch tee", 2);
        assert!(hits.len() <= 2);
        assert_eq!(hits[0].source.id, "STD-PIPE-01");
        let again = index.search("pipe routing connector branch tee", 2);
        let ids: Vec<&str> = hits.iter().map(|h| h.source.id.as_str()).collect();
        let ids_again: Vec<&str> = again.iter().map(|h| h.source.id.as_str()).collect();
        assert_eq!(ids, ids_again);
    }

    #[test]
    fn prompt_context_lists_ids_and_clause_text() {
        let index = RagIndex::bundled();
        let hits = index.search("earthwork cut fill contour", 3);
        assert!(!hits.is_empty());
        let context = RagIndex::format_context(&hits);
        assert!(context.contains("[STD-TOPO-01]"));
        assert!(context.contains("earthwork"));
    }
}
