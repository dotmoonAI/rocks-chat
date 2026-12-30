//! Talking to an AI through its API key: what to send, and how to read the answer while it comes in.
use serde_json::{Value, json};

/// Plan: ChatGPT paid by the person's own ChatGPT plan, a newer way of asking.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Claude, OpenAi, Plan }
/// How somebody gets in: a key; a sign-in on their own page or a key; an address on the same Wi-Fi with the port it usually has.
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Door { Key, ChatGpt, OpenRouter, Near(u16) }
/// `mark`: the plain white symbol on the long-press card, empty for his first letter. `only`: which models of that server are him. `words`: what else people search for.
pub struct Provider { pub id: &'static str, pub name: &'static str, pub base: &'static str, pub kind: Kind, pub mark: &'static str, pub color: u32, pub hint: &'static str, pub door: Door, pub only: &'static str, pub words: &'static str }
pub static PROVIDERS: [Provider; 27] = [
    Provider { id: "anthropic", name: "Claude", base: "https://api.anthropic.com/v1", kind: Kind::Claude, mark: "claude", color: 0xe5744a, hint: "sk-ant-", door: Door::Key, only: "", words: "anthropic opus sonnet haiku fable" },
    Provider { id: "openai", name: "ChatGPT", base: "https://api.openai.com/v1", kind: Kind::OpenAi, mark: "openai", color: 0x2fbf92, hint: "sk-", door: Door::ChatGpt, only: "", words: "openai gpt" },
    Provider { id: "gemini", name: "Gemini", base: "https://generativelanguage.googleapis.com/v1beta/openai", kind: Kind::OpenAi, mark: "gemini", color: 0x4c7dff, hint: "AIza", door: Door::Key, only: "", words: "google" },
    Provider { id: "xai", name: "Grok", base: "https://api.x.ai/v1", kind: Kind::OpenAi, mark: "grok", color: 0x4b4b57, hint: "xai-", door: Door::Key, only: "", words: "xai x" },
    Provider { id: "meta", name: "Muse", base: "https://api.meta.ai/v1", kind: Kind::OpenAi, mark: "", color: 0x1fa2ff, hint: "", door: Door::Key, only: "", words: "meta" },
    Provider { id: "deepseek", name: "DeepSeek", base: "https://api.deepseek.com/v1", kind: Kind::OpenAi, mark: "", color: 0x3457d5, hint: "sk-", door: Door::Key, only: "", words: "" },
    Provider { id: "mistral", name: "Mistral", base: "https://api.mistral.ai/v1", kind: Kind::OpenAi, mark: "", color: 0xff8a1f, hint: "", door: Door::Key, only: "", words: "magistral codestral" },
    Provider { id: "moonshot", name: "Kimi", base: "https://api.moonshot.ai/v1", kind: Kind::OpenAi, mark: "", color: 0x2d3142, hint: "sk-", door: Door::Key, only: "", words: "moonshot" },
    Provider { id: "qwen", name: "Qwen", base: "https://dashscope-intl.aliyuncs.com/compatible-mode/v1", kind: Kind::OpenAi, mark: "", color: 0x7c4dff, hint: "sk-", door: Door::Key, only: "qw", words: "alibaba" },
    Provider { id: "llama", name: "Llama", base: "https://api.groq.com/openai/v1", kind: Kind::OpenAi, mark: "", color: 0x8f7bff, hint: "gsk_", door: Door::Key, only: "llama", words: "meta groq" },
    Provider { id: "groq", name: "Groq", base: "https://api.groq.com/openai/v1", kind: Kind::OpenAi, mark: "", color: 0xf0563c, hint: "gsk_", door: Door::Key, only: "", words: "fast" },
    Provider { id: "openrouter", name: "OpenRouter", base: "https://openrouter.ai/api/v1", kind: Kind::OpenAi, mark: "star", color: 0xff9a3c, hint: "sk-or-", door: Door::OpenRouter, only: "", words: "everything all" },
    Provider { id: "ollama", name: "Ollama", base: "", kind: Kind::OpenAi, mark: "", color: 0xeae4d8, hint: "", door: Door::Near(11434), only: "", words: "local computer" },
    Provider { id: "ollama-cloud", name: "Ollama Cloud", base: "https://ollama.com/v1", kind: Kind::OpenAi, mark: "", color: 0xb9cbe0, hint: "", door: Door::Key, only: "", words: "" },
    Provider { id: "hermes", name: "Hermes Agent", base: "", kind: Kind::OpenAi, mark: "", color: 0xf0c04a, hint: "", door: Door::Near(8642), only: "", words: "nous research local" },
    Provider { id: "glm", name: "GLM", base: "https://api.z.ai/api/paas/v4", kind: Kind::OpenAi, mark: "", color: 0x1fb6c9, hint: "", door: Door::Key, only: "", words: "zhipu z.ai" },
    Provider { id: "minimax", name: "MiniMax", base: "https://api.minimax.io/v1", kind: Kind::OpenAi, mark: "", color: 0xf2405f, hint: "", door: Door::Key, only: "", words: "" },
    Provider { id: "perplexity", name: "Perplexity", base: "https://api.perplexity.ai", kind: Kind::OpenAi, mark: "", color: 0x20949c, hint: "pplx-", door: Door::Key, only: "", words: "sonar search" },
    Provider { id: "cohere", name: "Cohere", base: "https://api.cohere.ai/compatibility/v1", kind: Kind::OpenAi, mark: "", color: 0xe88f7a, hint: "", door: Door::Key, only: "", words: "command" },
    Provider { id: "cerebras", name: "Cerebras", base: "https://api.cerebras.ai/v1", kind: Kind::OpenAi, mark: "", color: 0xd9502e, hint: "csk-", door: Door::Key, only: "", words: "" },
    Provider { id: "together", name: "Together", base: "https://api.together.xyz/v1", kind: Kind::OpenAi, mark: "", color: 0x6fb7ff, hint: "", door: Door::Key, only: "", words: "" },
    Provider { id: "fireworks", name: "Fireworks", base: "https://api.fireworks.ai/inference/v1", kind: Kind::OpenAi, mark: "", color: 0x9a4dff, hint: "fw_", door: Door::Key, only: "", words: "" },
    Provider { id: "huggingface", name: "Hugging Face", base: "https://router.huggingface.co/v1", kind: Kind::OpenAi, mark: "", color: 0xffd21e, hint: "hf_", door: Door::Key, only: "", words: "hf" },
    Provider { id: "nvidia", name: "NVIDIA", base: "https://integrate.api.nvidia.com/v1", kind: Kind::OpenAi, mark: "", color: 0x76b900, hint: "nvapi-", door: Door::Key, only: "", words: "nim nemotron" },
    Provider { id: "lmstudio", name: "LM Studio", base: "", kind: Kind::OpenAi, mark: "", color: 0x6a5acd, hint: "", door: Door::Near(1234), only: "", words: "local computer" },
    Provider { id: "llamacpp", name: "llama.cpp", base: "", kind: Kind::OpenAi, mark: "", color: 0xc98f5a, hint: "", door: Door::Near(8080), only: "", words: "local computer" },
    Provider { id: "custom", name: "Something else", base: "", kind: Kind::OpenAi, mark: "", color: 0x9aa3b2, hint: "", door: Door::Near(0), only: "", words: "custom own server vllm" },
];
impl Provider {
    pub fn near(&self) -> bool { matches!(self.door, Door::Near(_)) }
    /// Where his key is kept.
    pub fn slot(&self, base: &str) -> String { if self.near() { format!("{}@{base}", self.id) } else if self.id == "llama" { "groq".into() } else { self.id.into() } }
    pub fn how(&self, key: &str) -> Kind { if self.id == "openai" && key.starts_with('{') { Kind::Plan } else { self.kind } }
}
/// Is this a computer nearby? Only those may be asked without a lock on the line.
pub fn nearby(host: &str) -> bool { let n: Vec<u8> = host.split('.').filter_map(|p| p.parse().ok()).collect(); if n.len() == 4 && host.split('.').count() == 4 { return matches!((n[0], n[1]), (10 | 127, _) | (192, 168) | (172, 16..=31) | (169, 254) | (100, 64..=127)) } host == "localhost" || host.ends_with(".local") || host.ends_with(".lan") || host.ends_with(".home") || !host.is_empty() && !host.contains('.') && !host.contains(':') }
/// What somebody typed, made into an address.
pub fn address(s: &str, port: u16) -> Result<String, &'static str> {
    let s = s.trim().trim_end_matches('/'); let (how, rest) = match s.split_once("://") { Some((h, r)) => (h.to_lowercase(), r), None => (String::new(), s) }; if rest.is_empty() || rest.contains([' ', '@', '?', '#']) || !matches!(how.as_str(), "" | "http" | "https") { return Err("That doesn’t look like an address") }
    let (host, path) = rest.split_once('/').map(|(a, b)| (a, format!("/{b}"))).unwrap_or((rest, String::new())); let name = host.split(':').next().unwrap(); let near = nearby(name); let how = if how.is_empty() { if near { "http" } else { "https" } } else { &how }; if how == "http" && !near { return Err("Outside your Wi-Fi it has to be https") }
    let host = if near && port > 0 && !host.contains(':') { format!("{host}:{port}") } else { host.to_string() }; Ok(format!("{how}://{host}{}", if path.is_empty() { "/v1" } else { &path }))
}
pub fn provider(id: &str) -> &'static Provider { PROVIDERS.iter().find(|p| p.id == id).unwrap_or(&PROVIDERS[0]) }

#[derive(Clone, Debug)] pub struct Ask { pub url: String, pub headers: Vec<(&'static str, String)>, pub body: Option<String> }
fn head(k: Kind, key: &str) -> Vec<(&'static str, String)> { let mut h = match k { Kind::Claude => vec![("x-api-key", key.to_string()), ("anthropic-version", "2023-06-01".into())], _ if key.is_empty() => vec![], _ => vec![("Authorization", format!("Bearer {}", crate::signin::pass(key)))] }; h.push(("Content-Type", "application/json".into())); h }
pub fn models(p: &Provider, base: &str, key: &str) -> Ask { Ask { url: format!("{base}/models{}", if p.kind == Kind::Claude { "?limit=100" } else { "" }), headers: head(p.kind, key), body: None } }
/// Id and a name to show, newest first, only the ones that chat.
pub fn read_models(p: &Provider, body: &str) -> Vec<(String, String)> {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null); if let Some(l) = v["models"].as_array().filter(|l| l.iter().any(|m| m["slug"].is_string())) { return l.iter().filter(|m| m["visibility"].as_str().is_none_or(|v| v == "list")).filter_map(|m| { let s = m["slug"].as_str()?; Some((s.to_string(), m["display_name"].as_str().unwrap_or(s).to_string())) }).collect() } let Some(l) = v["data"].as_array().or(v.as_array()) else { return vec![] };
    const NOT: [&str; 24] = ["embed", "tts", "whisper", "dall-e", "image", "audio", "realtime", "moderation", "sora", "transcribe", "babbage", "davinci", "instruct", "veo", "imagen", "aqa", "live", "video", "robotics", "computer-use", "search", "lyria", "guard", "deep-research"];
    let mut out: Vec<(i64, String, String)> = l.iter().filter_map(|m| { let id = m["id"].as_str()?.trim_start_matches("models/").to_string(); if NOT.iter().any(|n| id.contains(n)) || !p.only.is_empty() && !id.to_lowercase().contains(p.only) || m["type"].as_str().is_some_and(|t| matches!(t, "embedding" | "moderation" | "rerank")) { return None } let name = m["display_name"].as_str().or(m["name"].as_str()).unwrap_or(&id).trim_start_matches("models/").to_string(); Some((m["created"].as_i64().unwrap_or(0), id, name)) }).collect();
    if p.kind == Kind::OpenAi { if out.iter().any(|m| m.0 > 0) { out.sort_by_key(|m| -m.0) } else { out.reverse() } } out.into_iter().map(|m| (m.1, m.2)).collect()
}
/// `turns`: true is the AI itself, false is everyone else.
pub fn chat(p: &Provider, kind: Kind, base: &str, key: &str, model: &str, system: &str, turns: &[(bool, String)], pics: &[(String, String)]) -> Ask {
    // pictures go with the last thing said, each after a line that says what it is
    // several lines of one side in a row stay apart where a cache ends at a piece, so that a new line never changes an old one
    let blocks = kind == Kind::Claude || p.id == "openrouter" && model.contains("claude"); let apart = kind == Kind::Plan || p.id == "openai"; let mut sides: Vec<(bool, Vec<&str>)> = vec![]; for (me, t) in turns { if let Some(l) = sides.last_mut().filter(|l| l.0 == *me && !apart) { l.1.push(t) } else { sides.push((*me, vec![t])) } }
    let mut sum = std::hash::DefaultHasher::new(); std::hash::Hash::hash(system, &mut sum); let same = format!("rocks-{:016x}", std::hash::Hasher::finish(&sum));
    let last = sides.len().saturating_sub(1); let msgs = sides.iter().enumerate().map(|(i, (me, l))| { let role = if *me { "assistant" } else { "user" }; let one = l.len() == 1 || !blocks; if one && (i != last || pics.is_empty()) { return json!({"role": role, "content": l.join("\n")}) }
        let mut c: Vec<Value> = if one { vec![json!({"type": "text", "text": l.join("\n")})] } else { l.iter().map(|t| json!({"type": "text", "text": t})).collect() }; if i == last { for (what, b64) in pics { c.push(json!({"type": "text", "text": what})); c.push(match kind { Kind::Claude => json!({"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": b64}}), _ => json!({"type": "image_url", "image_url": {"url": format!("data:image/jpeg;base64,{b64}")}}) }) } } json!({"role": role, "content": c}) });
    if kind == Kind::Plan { let input: Vec<Value> = msgs.map(|m| { let me = m["role"] == "assistant"; let word = |t: &Value| json!({"type": if me { "output_text" } else { "input_text" }, "text": t}); let c: Vec<Value> = match m["content"].as_array() { Some(a) => a.iter().map(|c| if c["type"] == "text" { word(&c["text"]) } else { json!({"type": "input_image", "image_url": c["image_url"]["url"]}) }).collect(), None => vec![word(&m["content"])] }; json!({"type": "message", "role": m["role"], "content": c}) }).collect(); return Ask { url: format!("{base}/responses"), headers: head(p.kind, key), body: Some(json!({"model": model, "store": false, "stream": true, "instructions": system, "input": input, "prompt_cache_key": same}).to_string()) } }
    let (path, mut body) = match p.kind {
        Kind::Claude => ("messages", json!({"model": model, "max_tokens": 16000, "stream": true, "cache_control": {"type": "ephemeral"}, "system": [{"type": "text", "text": system, "cache_control": {"type": "ephemeral"}}], "messages": msgs.collect::<Vec<_>>()})),
        _ => ("chat/completions", json!({"model": model, "stream": true, "stream_options": {"include_usage": true}, "messages": std::iter::once(json!({"role": "system", "content": system})).chain(msgs).collect::<Vec<_>>()})),
    };
    let mut headers = head(p.kind, key); match p.id { "openai" => body["prompt_cache_key"] = json!(same), "openrouter" => { body["session_id"] = json!(same); if blocks { body["cache_control"] = json!({"type": "ephemeral"}) } } "xai" => headers.push(("x-grok-conv-id", same)), _ => {} }
    Ask { url: format!("{base}/{path}"), headers, body: Some(body.to_string()) }
}
#[derive(Clone, Debug, PartialEq)] pub enum Bit { Words(String), Used { read: Option<u64>, wrote: Option<u64> }, Bad(String), End }
/// One line of the stream.
pub fn line(k: Kind, s: &str) -> Vec<Bit> {
    let Some(d) = s.strip_prefix("data:").map(str::trim) else { return vec![] }; if d == "[DONE]" { return vec![Bit::End] } let Ok(v) = serde_json::from_str::<Value>(d) else { return vec![] }; let mut out = vec![];
    if v["error"].is_object() { return vec![Bit::Bad(v["error"]["message"].as_str().unwrap_or("Something broke on their side").into())] }
    match k {
        Kind::Claude => { let n = |u: &Value| ["input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"].iter().map(|k| u[k].as_u64().unwrap_or(0)).sum::<u64>();
            match v["type"].as_str() { Some("message_start") => out.push(Bit::Used { read: Some(n(&v["message"]["usage"])), wrote: None }),
                Some("content_block_delta") => if let Some(t) = v["delta"]["text"].as_str() { out.push(Bit::Words(t.into())) },
                Some("message_delta") => { if let Some(w) = v["usage"]["output_tokens"].as_u64() { out.push(Bit::Used { read: None, wrote: Some(w) }) } if v["delta"]["stop_reason"] == "refusal" { out.push(Bit::Bad("It didn’t want to answer that".into())) } }
                Some("message_stop") => out.push(Bit::End), _ => {} } }
        Kind::Plan => match v["type"].as_str() { Some("response.output_text.delta") => if let Some(t) = v["delta"].as_str() { out.push(Bit::Words(t.into())) }, Some("response.completed") => { let u = &v["response"]["usage"]; out.push(Bit::Used { read: u["input_tokens"].as_u64(), wrote: u["output_tokens"].as_u64() }); out.push(Bit::End) } Some("response.incomplete") => out.push(Bit::End), Some("response.failed" | "error") => { let e = if v["error"].is_object() { &v["error"] } else { &v["response"]["error"] }; let c = e["code"].as_str().or(v["code"].as_str()).unwrap_or(""); out.push(Bit::Bad(if c.contains("usage") { "Your ChatGPT plan is used up for now" } else { "Their server has a problem, try again" }.into())) } _ => {} },
        Kind::OpenAi => { if let Some(t) = v["choices"][0]["delta"]["content"].as_str().filter(|t| !t.is_empty()) { out.push(Bit::Words(t.into())) }
            if v["usage"].is_object() { out.push(Bit::Used { read: v["usage"]["prompt_tokens"].as_u64(), wrote: v["usage"]["completion_tokens"].as_u64() }) } }
    } out
}
/// What went wrong, in words a person can use. Never repeats the key.
pub fn trouble(code: i32, body: &str) -> String {
    let said = serde_json::from_str::<Value>(body).ok().and_then(|v| { let v = if v.is_array() { v[0].clone() } else { v }; v["error"]["message"].as_str().or(v["error"].as_str()).map(str::to_string) });
    match code { 0 => "No internet, or their server is down".into(), 401 | 403 => "This key was turned down".into(), 404 => "This model isn’t there anymore".into(), 429 => "Used up for now, try again later".into(), 500.. => "Their server has a problem, try again".into(),
        _ => said.map(|s| s.chars().take(140).collect()).unwrap_or(format!("Error {code}")) }
}
/// Why he stopped. Only what the provider really said.
#[derive(Clone, Debug, PartialEq)] pub enum Stop { /// A short limit: ask again in this many seconds.
    Wait(f32), /// Used up. When he is back, in seconds from now, if they told us.
    Out(Option<u64>), /// No credit left on the key.
    Broke, Other(String) }
pub fn stop(code: i32, h: &dyn Fn(&str) -> Option<String>, body: &str, now: u64) -> Stop {
    let v: Value = serde_json::from_str(body).unwrap_or(Value::Null); let v = if v.is_array() { v[0].clone() } else { v }; let e = &v["error"]; let said = e["message"].as_str().or(e.as_str()).unwrap_or("").to_lowercase(); let tag = format!("{} {} {}", e["code"].as_str().unwrap_or(""), e["type"].as_str().unwrap_or(""), v["code"].as_str().unwrap_or(""));
    let empty = tag.contains("insufficient_quota") || tag.contains("billing") || ["credit balance is too low", "insufficient credits", "used all available credits", "monthly spending limit", "exceeded your current quota, please check your plan and billing", "requires more credits"].iter().any(|w| said.contains(w)) && code != 429; if code == 402 || empty && (400..=429).contains(&code) { return Stop::Broke }
    if code != 429 && code != 529 { return Stop::Other(trouble(code, body)) }
    let mut secs = h("retry-after").and_then(|s| s.trim().parse::<f64>().ok().or_else(|| date(&s).map(|t| t.saturating_sub(now) as f64))); let mut day = false;
    for d in e["details"].as_array().into_iter().flatten() { if let Some(s) = d["retryDelay"].as_str().and_then(|s| s.trim_end_matches('s').parse::<f64>().ok()) { secs = secs.or(Some(s)) } for q in d["violations"].as_array().into_iter().flatten() { if q["quotaId"].as_str().is_some_and(|q| q.contains("PerDay")) { day = true } } }
    if secs.is_none() { secs = ["anthropic-ratelimit-requests-reset", "anthropic-ratelimit-tokens-reset", "anthropic-ratelimit-input-tokens-reset", "anthropic-ratelimit-output-tokens-reset"].iter().filter(|k| h(&k.replace("-reset", "-remaining")).is_some_and(|r| r.trim() == "0")).filter_map(|k| date(&h(k)?)).max().map(|t| t.saturating_sub(now) as f64) }
    if secs.is_none() { secs = h("x-ratelimit-reset").and_then(|s| s.trim().parse::<f64>().ok()).map(|t| if t > 1e12 { t / 1000. } else { t }).filter(|t| *t > now as f64).map(|t| t - now as f64) }
    if day { return Stop::Out(None) } match secs { Some(s) if s > 150. => Stop::Out(Some(s as u64)), Some(s) => Stop::Wait((s as f32).max(1.)), None => Stop::Wait(20.) }
}
/// 2026-12-30T17:00:00Z to seconds.
fn date(s: &str) -> Option<u64> { let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok(); let (y, m, d, hh, mm, ss) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?); let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) }; let era = y2 / 400; let yoe = y2 - era * 400; let doe = yoe * 365 + yoe / 4 - yoe / 100 + (153 * m2 + 2) / 5 + d - 1; let days = era * 146097 + doe - 719468; let z = s.get(19..).unwrap_or(""); let z = z.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit()); let off = if z.len() >= 6 { let g = z[1..3].parse::<i64>().ok()? * 3600 + z[4..6].parse::<i64>().ok()? * 60; if z.starts_with('-') { -g } else { g } } else { 0 }; u64::try_from(days * 86400 + hh * 3600 + mm * 60 + ss - off).ok() }
/// How much of the limit is left, 0 to 1, if they say.
pub fn left(h: &dyn Fn(&str) -> Option<String>) -> Option<f32> {
    let n = |s: &str| h(s).and_then(|v| v.trim().parse::<f64>().ok());
    [("anthropic-ratelimit-tokens-remaining", "anthropic-ratelimit-tokens-limit"), ("x-ratelimit-remaining-tokens", "x-ratelimit-limit-tokens"), ("x-ratelimit-remaining-requests", "x-ratelimit-limit-requests")].iter().find_map(|(a, b)| Some((n(a)? / n(b).filter(|b| *b > 0.)?).clamp(0., 1.) as f32))
}

#[cfg(test)] mod tests { use super::*;
    fn s(code: i32, h: &[(&str, &str)], b: &str) -> Stop { stop(code, &|k| h.iter().find(|x| x.0 == k).map(|x| x.1.to_string()), b, 1_798_650_000) }
    #[test] fn only_a_real_limit_kills() {
        assert_eq!(date("2026-12-30T17:00:00Z"), Some(1_798_650_000)); assert_eq!(date("2026-12-30T14:00:00-03:00"), Some(1_798_650_000));
        assert_eq!(s(429, &[("retry-after", "12")], "{}"), Stop::Wait(12.)); assert_eq!(s(429, &[("retry-after", "7200")], "{}"), Stop::Out(Some(7200))); assert_eq!(s(429, &[], "{}"), Stop::Wait(20.));
        assert_eq!(s(429, &[], r#"{"error":{"message":"You exceeded your current quota, please check your plan and billing details.","type":"insufficient_quota","code":"insufficient_quota"}}"#), Stop::Broke);
        assert_eq!(s(400, &[], r#"{"type":"error","error":{"type":"invalid_request_error","message":"Your credit balance is too low to access the Anthropic API."}}"#), Stop::Broke); assert_eq!(s(402, &[], r#"{"error":{"message":"Insufficient credits","code":402}}"#), Stop::Broke);
        assert_eq!(s(429, &[], r#"[{"error":{"code":429,"message":"You exceeded your current quota, please check your plan and billing details.","status":"RESOURCE_EXHAUSTED","details":[{"violations":[{"quotaId":"GenerateRequestsPerDayPerProjectPerModel-FreeTier"}]},{"retryDelay":"34s"}]}}]"#), Stop::Out(None)); assert_eq!(s(429, &[], r#"[{"error":{"code":429,"message":"You exceeded your current quota, please check your plan and billing details.","details":[{"violations":[{"quotaId":"GenerateRequestsPerMinute"}]},{"retryDelay":"34s"}]}}]"#), Stop::Wait(34.));
        assert_eq!(s(429, &[("anthropic-ratelimit-tokens-remaining", "0"), ("anthropic-ratelimit-tokens-reset", "2026-12-30T20:00:00Z")], "{}"), Stop::Out(Some(10800))); assert!(matches!(s(500, &[], ""), Stop::Other(_))); assert!(matches!(s(401, &[], ""), Stop::Other(_))); }
    /// What was sent before comes again letter for letter, with the new lines behind it.
    #[test] fn the_start_stays_the_same() { let t = |n: usize| (0..n).map(|i| (i % 5 == 4, format!("line {i}"))).collect::<Vec<_>>(); let v = |p: usize, n| -> Value { let p = &PROVIDERS[p]; serde_json::from_str(chat(p, p.kind, "x", "k", "claude-x", "s", &t(n), &[]).body.as_ref().unwrap()).unwrap() };
        let flat = |v: &Value| v["messages"].as_array().unwrap().iter().flat_map(|m| match m["content"].as_array() { Some(a) => a.iter().map(|c| c["text"].to_string()).collect::<Vec<_>>(), None => vec![m["content"].to_string()] }).collect::<Vec<_>>(); let or = PROVIDERS.iter().position(|p| p.id == "openrouter").unwrap(); for p in [0, 1, or] { let (a, b) = (flat(&v(p, 7)), flat(&v(p, 9))); assert_eq!(a[..], b[..a.len()]); } assert_eq!(v(0, 7)["system"][0]["cache_control"]["type"], "ephemeral"); assert_eq!(v(1, 7)["prompt_cache_key"], v(1, 9)["prompt_cache_key"]); assert_eq!(v(or, 7)["cache_control"]["type"], "ephemeral"); }
    #[test] fn pictures_ride_on_the_last_turn() { let t = [(false, "a".to_string()), (true, "b".into()), (false, "c".into())]; let a = chat(&PROVIDERS[0], Kind::Claude, "x", "k", "m", "s", &t, &[("Sticker 1".into(), "QUJD".into())]); let v: Value = serde_json::from_str(a.body.as_ref().unwrap()).unwrap(); assert_eq!(v["messages"][0]["content"], "a"); assert_eq!(v["messages"][2]["content"][2]["source"]["data"], "QUJD"); let a = chat(&PROVIDERS[1], Kind::OpenAi, "x", "k", "m", "s", &t, &[("Sticker 1".into(), "QUJD".into())]); assert!(a.body.unwrap().contains("data:image/jpeg;base64,QUJD")); }
    #[test] fn addresses_are_understood() { assert_eq!(address("192.168.0.10", 11434).unwrap(), "http://192.168.0.10:11434/v1"); assert_eq!(address("http://pc.local:99/x/", 1).unwrap(), "http://pc.local:99/x"); assert_eq!(address("my.server.com/v1", 0).unwrap(), "https://my.server.com/v1"); assert!(address("http://my.server.com", 0).is_err() && address("", 1).is_err() && address("http://a@10.0.0.1", 1).is_err() && address("ftp://10.0.0.1", 1).is_err()); assert!(!nearby("172.32.0.1") && !nearby("10.evil.com") && nearby("172.20.1.1")); }
    #[test] fn a_plan_asks_its_own_way() { let t = [(false, "a".to_string()), (true, "b".into()), (false, "c".into())]; let k = r#"{"access":"T","refresh":"R","until":1,"client":"c"}"#; assert_eq!(PROVIDERS[1].how(k), Kind::Plan); let a = chat(&PROVIDERS[1], Kind::Plan, "x", k, "m", "sys", &t, &[("Sticker".into(), "QUJD".into())]); assert!(a.url.ends_with("/responses") && a.headers[0].1 == "Bearer T"); let v: Value = serde_json::from_str(a.body.as_ref().unwrap()).unwrap(); assert_eq!((v["store"].clone(), v["instructions"].clone()), (json!(false), json!("sys"))); assert_eq!(v["input"][1]["content"][0]["type"], "output_text"); assert_eq!(v["input"][2]["content"][2]["type"], "input_image"); assert_eq!(line(Kind::Plan, r#"data: {"type":"response.output_text.delta","delta":"hey"}"#), [Bit::Words("hey".into())]); assert!(matches!(line(Kind::Plan, r#"data: {"type":"response.failed","response":{"error":{"code":"subscription_sharing_usage_limit_exceeded"}}}"#)[..], [Bit::Bad(_)])); }
    #[test] fn lists_come_in_three_shapes() { assert_eq!(read_models(&PROVIDERS[1], r#"{"models":[{"slug":"g","display_name":"G","visibility":"list"},{"slug":"h","visibility":"hide"}]}"#), [("g".to_string(), "G".to_string())]); assert_eq!(read_models(provider("together"), r#"[{"id":"a/b","type":"chat"},{"id":"c","type":"embedding"}]"#).len(), 1); assert_eq!(read_models(provider("llama"), r#"{"data":[{"id":"llama-4"},{"id":"kimi"}]}"#).len(), 1); }
}
