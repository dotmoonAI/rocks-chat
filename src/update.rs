//! A newer version, straight from the releases page. Nothing is installed without the phone's own question.
use crate::ai::Ask; use serde_json::Value;
const AT: &str = "https://api.github.com/repos/dotmoonAI/rocks-chat/releases/latest";
#[derive(Clone, Debug, PartialEq, Default)] pub struct Fresh { pub name: String, pub url: String, pub sha: String, pub size: u64, pub news: String }
#[derive(Clone, Debug, PartialEq, Default)] pub enum State { #[default] Quiet, Asking, Newest, Ready(Fresh), Loading(Fresh, i32), Failed(Fresh), Lost }
pub fn ask() -> Ask { Ask { url: AT.into(), headers: vec![("accept", "application/vnd.github+json".into()), ("user-agent", "RocksChat".into())], body: None } }
fn parts(s: &str) -> Vec<u32> { s.trim().trim_start_matches(['v', 'V']).split('.').map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0)).collect() }
fn newer(a: &str, b: &str) -> bool { let (mut a, mut b) = (parts(a), parts(b)); let n = a.len().max(b.len()); a.resize(n, 0); b.resize(n, 0); a > b }
/// What GitHub said. Nothing published yet is the same as being up to date.
pub fn read(code: i32, body: &str, mine: &str) -> State {
    if code == 404 { return State::Newest } if code != 200 { return State::Lost } let Ok(v) = serde_json::from_str::<Value>(body) else { return State::Lost }; let Some(tag) = v["tag_name"].as_str() else { return State::Lost }; if !newer(tag, mine) { return State::Newest }
    let Some(a) = v["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(".apk"))) else { return State::Newest };
    let (url, sha) = (a["browser_download_url"].as_str().unwrap_or(""), a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or("")); if !url.starts_with("https://github.com/dotmoonAI/rocks-chat/releases/download/") || sha.len() != 64 { return State::Lost }
    State::Ready(Fresh { name: tag.trim_start_matches(['v', 'V']).chars().take(16).collect(), url: url.into(), sha: sha.to_lowercase(), size: a["size"].as_u64().unwrap_or(0), news: v["body"].as_str().unwrap_or("").chars().take(600).collect() })
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn only_a_newer_and_whole_one_counts() { let j = |t: &str, d: &str, u: &str| format!(r#"{{"tag_name":"{t}","body":"hi","assets":[{{"name":"RocksChat.apk","size":9,"digest":"{d}","browser_download_url":"{u}"}}]}}"#); let ok = format!("sha256:{}", "a".repeat(64)); let u = "https://github.com/dotmoonAI/rocks-chat/releases/download/v0.3/RocksChat.apk";
        assert_eq!(read(404, "", "0.2.0"), State::Newest); assert_eq!(read(0, "", "0.2.0"), State::Lost); assert_eq!(read(200, &j("v0.2", &ok, u), "0.2.0"), State::Newest); assert!(matches!(read(200, &j("v0.10", &ok, u), "0.9.3"), State::Ready(f) if f.name == "0.10" && f.sha.len() == 64)); assert_eq!(read(200, &j("v0.3", "", u), "0.2.0"), State::Lost); assert_eq!(read(200, &j("v0.3", &ok, "https://evil.com/a.apk"), "0.2.0"), State::Lost); }
}
