//! Claude Code transcripts: `~/.claude/projects/**/*.jsonl`.
//!
//! Every assistant message carries a `usage` block. Streaming writes the same
//! message more than once, and resumed sessions copy old messages into new
//! files, so entries are keyed by `message.id` + `requestId`.

use std::path::PathBuf;
use std::sync::Arc;

use serde::Deserialize;

use super::{Entry, contains, for_each_line, hash_key, parse_ts};
use crate::model::{ProviderId, Tokens};
use crate::pricing::{ClaudeUsage, claude_cost};

pub fn files() -> Vec<(PathBuf, std::fs::Metadata)> {
    let mut out = Vec::new();
    for dir in crate::providers::claude::config_dirs() {
        crate::providers::codex::collect_jsonl(&dir.join("projects"), &mut out, 0);
    }
    out
}

#[derive(Deserialize)]
struct Line {
    timestamp: Option<String>,
    #[serde(rename = "requestId")]
    request_id: Option<String>,
    message: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    id: Option<String>,
    model: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize, Default)]
struct Usage {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    cache_creation_input_tokens: u64,
    #[serde(default)]
    cache_read_input_tokens: u64,
    cache_creation: Option<CacheCreation>,
    speed: Option<String>,
    inference_geo: Option<String>,
}

#[derive(Deserialize, Default)]
struct CacheCreation {
    #[serde(default)]
    ephemeral_5m_input_tokens: u64,
    #[serde(default)]
    ephemeral_1h_input_tokens: u64,
}

pub fn parse(path: &std::path::Path) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut models: Vec<Arc<str>> = Vec::new();
    let mut index: std::collections::HashMap<u64, usize> = std::collections::HashMap::new();
    for_each_line(path, |line| {
        if !contains(line, b"\"usage\"") || !contains(line, b"\"assistant\"") {
            return;
        }
        let Ok(l) = serde_json::from_slice::<Line>(line) else { return };
        let Some(msg) = l.message else { return };
        let (Some(usage), Some(model)) = (msg.usage, msg.model) else { return };
        if model.starts_with('<') {
            return; // "<synthetic>" placeholder messages
        }
        let Some(ts) = l.timestamp.as_deref().and_then(parse_ts) else { return };

        let (w5, w1) = match &usage.cache_creation {
            Some(c) if c.ephemeral_5m_input_tokens + c.ephemeral_1h_input_tokens > 0 => {
                (c.ephemeral_5m_input_tokens, c.ephemeral_1h_input_tokens)
            }
            _ => (usage.cache_creation_input_tokens, 0),
        };
        let cu = ClaudeUsage {
            input: usage.input_tokens,
            output: usage.output_tokens,
            cache_read: usage.cache_read_input_tokens,
            cache_write_5m: w5,
            cache_write_1h: w1,
            fast: usage.speed.as_deref() == Some("fast"),
            us_only: usage.inference_geo.as_deref() == Some("us"),
        };
        let tokens = Tokens { input: cu.input, output: cu.output, cache_read: cu.cache_read, cache_write: w5 + w1 };
        if tokens.total() == 0 {
            return;
        }
        let key = match (&msg.id, &l.request_id) {
            (Some(id), Some(req)) => hash_key(ProviderId::Claude, &[id, req]),
            (Some(id), None) => hash_key(ProviderId::Claude, &[id]),
            _ => 0,
        };
        let model_arc = match models.iter().find(|m| ***m == *model) {
            Some(m) => m.clone(),
            None => {
                let m: Arc<str> = Arc::from(model.as_str());
                models.push(m.clone());
                m
            }
        };
        let entry = Entry { key, ts, cost: claude_cost(&model, &cu), model: model_arc, tokens };
        // One message is written once per content block; keep the most complete copy.
        if key != 0 {
            if let Some(&i) = index.get(&key) {
                let existing: &mut Entry = &mut out[i];
                if entry.tokens.total() > existing.tokens.total() {
                    *existing = entry;
                }
                return;
            }
            index.insert(key, out.len());
        }
        out.push(entry);
    });
    out
}
