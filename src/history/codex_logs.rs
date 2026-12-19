//! Codex rollout logs: `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`.
//!
//! Newer Codex versions write one `token_usage_record` per model response
//! (keyed by `response_id`). Older versions only emit `token_count` events,
//! which can repeat. Those are de-duplicated with the running total.

use std::sync::Arc;

use serde_json::Value;

use super::{Entry, contains, for_each_line, hash_key, parse_ts};
use crate::model::{ProviderId, Tokens};

fn tokens(u: &Value) -> Tokens {
    let n = |k: &str| u[k].as_u64().unwrap_or(0);
    let input = n("input_tokens");
    let cached = n("cached_input_tokens");
    Tokens {
        // OpenAI counts cached tokens inside input_tokens.
        input: input.saturating_sub(cached),
        output: n("output_tokens"),
        cache_read: cached,
        cache_write: n("cache_write_input_tokens"),
    }
}

pub fn parse(path: &std::path::Path) -> Vec<Entry> {
    let mut records = Vec::new();
    let mut counts = Vec::new();
    let mut model: Arc<str> = Arc::from("gpt (unknown)");
    let mut last_total: Option<u64> = None;
    let file_tag = path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();

    for_each_line(path, |line| {
        let is_ctx = contains(line, b"\"turn_context\"");
        let is_rec = !is_ctx && contains(line, b"\"token_usage_record\"");
        let is_cnt = !is_ctx && !is_rec && contains(line, b"\"token_count\"");
        if !(is_ctx || is_rec || is_cnt) {
            return;
        }
        let Ok(v) = serde_json::from_slice::<Value>(line) else { return };
        let p = &v["payload"];
        if is_ctx {
            if let Some(m) = p["model"].as_str().filter(|m| !m.is_empty())
                && *model != *m
            {
                model = Arc::from(m);
            }
            return;
        }
        let Some(ts) = v["timestamp"].as_str().and_then(parse_ts) else { return };
        if is_rec && v["type"].as_str() == Some("token_usage_record") {
            let t = tokens(&p["usage"]);
            if t.total() == 0 {
                return;
            }
            let key = match p["response_id"].as_str() {
                Some(r) => hash_key(ProviderId::Codex, &[r]),
                None => 0,
            };
            records.push(Entry { key, ts, model: model.clone(), tokens: t, cost: None });
        } else if is_cnt && p["type"].as_str() == Some("token_count") {
            let info = &p["info"];
            let total = info["total_token_usage"]["total_tokens"].as_u64();
            if total.is_some() && total == last_total {
                return; // repeated event
            }
            last_total = total;
            let t = tokens(&info["last_token_usage"]);
            if t.total() == 0 {
                return;
            }
            let key = hash_key(ProviderId::Codex, &[&file_tag, &total.unwrap_or(0).to_string()]);
            counts.push(Entry { key, ts, model: model.clone(), tokens: t, cost: None });
        }
    });
    if records.is_empty() { counts } else { records }
}
