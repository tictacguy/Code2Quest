//! AI tests against a fake HTTP server on localhost. No real model is called here, except by
//! the two `#[ignore]` live tests, which also need an explicit environment variable.

// Tests tweak one or two settings on top of the defaults.
#![allow(clippy::field_reassign_with_default)]

use super::config::AiConfig;
use super::orchestrator::{Mode, Orchestrator, PRIORITY_BACKGROUND, PRIORITY_PLAYER};
use super::provider::{AiError, BedrockConverse, Ollama, Prompt, Provider};
use super::tasks;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
struct Seen {
    path: String,
    headers: Vec<String>,
    body: String,
}

type Handler = Arc<dyn Fn(&Seen) -> (u16, String, u64) + Send + Sync>;

/// A tiny HTTP/1.1 server answering every request through `handler`.
struct Fake {
    url: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

fn fake(handler: Handler) -> Fake {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let handler = handler.clone();
            let log = log.clone();
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    return;
                }
                let path = line.split_whitespace().nth(1).unwrap_or("").to_string();
                let mut headers = Vec::new();
                let mut len = 0usize;
                loop {
                    let mut h = String::new();
                    if reader.read_line(&mut h).is_err() || h == "\r\n" || h.is_empty() {
                        break;
                    }
                    let lower = h.to_lowercase();
                    if let Some(v) = lower.strip_prefix("content-length:") {
                        len = v.trim().parse().unwrap_or(0);
                    }
                    headers.push(h.trim().to_string());
                }
                let mut body = vec![0u8; len];
                let _ = reader.read_exact(&mut body);
                let req = Seen {
                    path,
                    headers,
                    body: String::from_utf8_lossy(&body).into(),
                };
                log.lock().unwrap().push(req.clone());
                let (status, text, delay) = handler(&req);
                std::thread::sleep(Duration::from_millis(delay));
                let resp = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                    text.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            });
        }
    });
    Fake { url, seen }
}

/// An Ollama look-alike: `chat` decides the /api/chat answer.
fn ollama(
    models: &[&str],
    chat: impl Fn(&str) -> (u16, String, u64) + Send + Sync + 'static,
) -> Fake {
    let tags = serde_json::json!({
        "models": models.iter().map(|m| serde_json::json!({"name": m})).collect::<Vec<_>>()
    })
    .to_string();
    fake(Arc::new(move |r: &Seen| match r.path.as_str() {
        "/api/version" => (200, r#"{"version":"0.0-test"}"#.into(), 0),
        "/api/tags" => (200, tags.clone(), 0),
        "/api/chat" => chat(&r.body),
        _ => (404, "{}".into(), 0),
    }))
}

fn reply(content: &str) -> (u16, String, u64) {
    (
        200,
        serde_json::json!({"message": {"role": "assistant", "content": content}, "done": true})
            .to_string(),
        0,
    )
}

fn cfg(url: &str) -> AiConfig {
    AiConfig {
        base_url: url.into(),
        timeout_seconds: 3,
        connect_timeout_seconds: 1,
        ..AiConfig::default()
    }
}

fn prompt() -> Prompt {
    Prompt {
        system: "rules".into(),
        user: "<data>{}</data>".into(),
        max_tokens: 50,
        temperature: 0.5,
        schema: None,
    }
}

fn wait_mode(o: &Orchestrator) -> Mode {
    let t = Instant::now();
    while o.mode() == Mode::Checking && t.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(10));
    }
    o.mode()
}

fn wait_done(o: &mut Orchestrator, n: usize) -> Vec<super::Done> {
    let mut out = Vec::new();
    let t = Instant::now();
    while out.len() < n && t.elapsed() < Duration::from_secs(10) {
        out.extend(o.poll());
        std::thread::sleep(Duration::from_millis(10));
    }
    out
}

fn start(c: &AiConfig) -> Orchestrator {
    Orchestrator::start(Box::new(Ollama::new(c)), 1, c.queue_capacity, c.max_retries)
}

#[test]
fn a_valid_answer_comes_back_without_blocking() {
    let f = ollama(&["qwen2.5:3b"], |_| {
        reply(r#"{"dialogue": "The brambles are thick this year.", "emotion": "worried"}"#)
    });
    let mut o = start(&cfg(&f.url));
    assert!(matches!(wait_mode(&o), Mode::Ready { .. }));
    let t = Instant::now();
    let ticket = o
        .submit("k1", PRIORITY_PLAYER, prompt(), tasks::valid_line)
        .unwrap();
    assert!(
        t.elapsed() < Duration::from_millis(50),
        "submit must not wait"
    );
    let done = wait_done(&mut o, 1);
    assert_eq!(done[0].ticket, ticket);
    assert_eq!(
        done[0].result.as_deref(),
        Ok("The brambles are thick this year.")
    );
    // The request kept instructions and data apart and asked for JSON.
    let seen = f.seen.lock().unwrap();
    let chat = seen.iter().find(|s| s.path == "/api/chat").unwrap();
    let body: serde_json::Value = serde_json::from_str(&chat.body).unwrap();
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["stream"], false);
    assert_eq!(body["options"]["num_predict"], 50);
}

#[test]
fn ollama_not_running_means_fallback() {
    let port = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let mut o = start(&cfg(&format!("http://127.0.0.1:{port}")));
    assert!(matches!(wait_mode(&o), Mode::Fallback(_)));
    assert_eq!(
        o.submit("k", PRIORITY_PLAYER, prompt(), tasks::valid_line),
        Err(AiError::Disabled)
    );
}

#[test]
fn a_missing_model_means_fallback() {
    let f = ollama(&["llama3:8b"], |_| reply("{}"));
    let o = start(&cfg(&f.url));
    assert_eq!(
        wait_mode(&o),
        Mode::Fallback("the model is not installed".into())
    );
    assert_eq!(o.models(), vec!["llama3:8b".to_string()]);
}

#[test]
fn invalid_and_empty_answers_are_retried_then_rejected() {
    for bad in [
        "this is not json",
        "",
        r#"{"emotion":"happy"}"#,
        r#"{"dialogue":"As an AI I cannot"}"#,
    ] {
        let calls = Arc::new(AtomicU32::new(0));
        let c2 = calls.clone();
        let bad = bad.to_string();
        let f = ollama(&["qwen2.5:3b"], move |_| {
            c2.fetch_add(1, Ordering::SeqCst);
            reply(&bad)
        });
        let mut o = start(&cfg(&f.url));
        wait_mode(&o);
        o.submit("k", PRIORITY_PLAYER, prompt(), tasks::valid_line)
            .unwrap();
        let done = wait_done(&mut o, 1);
        assert!(
            matches!(done[0].result, Err(AiError::Invalid(_))),
            "{:?}",
            done[0].result
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2, "one retry");
        assert_eq!(o.stats.failed, 1);
    }
}

#[test]
fn slow_answers_time_out() {
    let f = ollama(&["qwen2.5:3b"], |_| {
        let mut r = reply(r#"{"dialogue":"late"}"#);
        r.2 = 4_000;
        r
    });
    let mut c = cfg(&f.url);
    c.timeout_seconds = 2;
    let mut o = start(&c.clamped());
    wait_mode(&o);
    o.submit("k", PRIORITY_PLAYER, prompt(), tasks::valid_line)
        .unwrap();
    let done = wait_done(&mut o, 1);
    assert_eq!(done[0].result, Err(AiError::Timeout));
}

#[test]
fn context_overflow_and_server_errors_fail_cleanly() {
    let f = ollama(&["qwen2.5:3b"], |_| {
        (500, r#"{"error":"context length exceeded"}"#.into(), 0)
    });
    let mut o = start(&cfg(&f.url));
    wait_mode(&o);
    o.submit("k", PRIORITY_PLAYER, prompt(), tasks::valid_line)
        .unwrap();
    assert_eq!(wait_done(&mut o, 1)[0].result, Err(AiError::Http(500)));
    // Real prompts stay small for a 3B model's context.
    let p = tasks::narrate(
        &crate::game::GameState::new(
            1,
            crate::game::Character::new(
                "hero",
                "Wren",
                &crate::combat::tests::fixture().0.classes[0],
                "hero",
                Default::default(),
                &crate::combat::tests::fixture().0,
            ),
            &crate::combat::tests::fixture().0,
        ),
        "brought down the Warden",
        "the Archive",
    );
    assert!(p.system.len() + p.user.len() < 2048 * 3);
}

#[test]
fn the_queue_is_bounded_prioritised_and_merges_duplicates() {
    let f = ollama(&["qwen2.5:3b"], |body| {
        let mut r = reply(r#"{"dialogue":"Done."}"#);
        if body.contains("slow") {
            r.2 = 800;
        }
        r
    });
    let mut c = cfg(&f.url);
    c.queue_capacity = 2;
    let mut o = Orchestrator::start(Box::new(Ollama::new(&c)), 1, 2, 0);
    wait_mode(&o);
    let mut slow = prompt();
    slow.user = "slow".into();
    o.submit("busy", PRIORITY_PLAYER, slow, tasks::valid_line)
        .unwrap();
    std::thread::sleep(Duration::from_millis(100));
    // The worker is busy; these wait in the queue.
    let a = o
        .submit("a", PRIORITY_BACKGROUND, prompt(), tasks::valid_line)
        .unwrap();
    let a2 = o
        .submit("a", PRIORITY_BACKGROUND, prompt(), tasks::valid_line)
        .unwrap();
    assert_eq!(a, a2, "same request merged");
    o.submit("b", PRIORITY_BACKGROUND, prompt(), tasks::valid_line)
        .unwrap();
    assert_eq!(
        o.submit("c", PRIORITY_BACKGROUND, prompt(), tasks::valid_line),
        Err(AiError::Busy),
        "full of equally important work"
    );
    // Something more important pushes the oldest background job out.
    o.submit("d", PRIORITY_PLAYER, prompt(), tasks::valid_line)
        .unwrap();
    let done = wait_done(&mut o, 4);
    let busy: Vec<_> = done
        .iter()
        .filter(|d| d.result == Err(AiError::Busy))
        .collect();
    assert_eq!(busy.len(), 1);
    assert_eq!(o.stats.merged, 1);
    // The player's request ran before the remaining background one.
    let order: Vec<&str> = done
        .iter()
        .filter(|d| d.result.is_ok())
        .map(|d| d.key.as_str())
        .collect();
    assert_eq!(order, vec!["busy", "d", "b"]);
}

#[test]
fn ai_off_never_touches_the_network() {
    let mut c = AiConfig::default();
    c.enabled = false;
    let mut o = super::start(&c, Arc::new(AtomicU32::new(0)));
    assert_eq!(o.mode(), Mode::Offline);
    assert_eq!(
        o.submit("k", PRIORITY_PLAYER, prompt(), tasks::valid_line),
        Err(AiError::Disabled)
    );
}

#[test]
fn bedrock_sends_the_key_caps_tokens_and_keeps_a_budget() {
    let f = fake(Arc::new(|r: &Seen| {
        if r.path.ends_with("/converse") {
            (
                200,
                r#"{"output":{"message":{"role":"assistant","content":[{"reasoningContent":{}},{"text":"{\"dialogue\":\"Hello.\"}"}]}}}"#.into(),
                0,
            )
        } else {
            (404, "{}".into(), 0)
        }
    }));
    let mut c = AiConfig::default();
    c.provider = "bedrock".into();
    c.bedrock.endpoint = Some(f.url.clone());
    c.bedrock.max_calls = 2;
    let calls = Arc::new(AtomicU32::new(0));
    let b = BedrockConverse::with_key(&c, "test-key".into(), calls.clone());
    assert!(!format!("{b:?}").contains("test-key"), "key never printed");
    let mut p = prompt();
    p.max_tokens = 500;
    assert_eq!(b.generate(&p).unwrap(), "{\"dialogue\":\"Hello.\"}");
    b.generate(&p).unwrap();
    assert_eq!(b.generate(&p), Err(AiError::Budget));
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let seen = f.seen.lock().unwrap();
    assert_eq!(seen.len(), 2, "the refused call never left the machine");
    assert!(seen[0].headers.iter().any(|h| h == "authorization: Bearer test-key" || h == "Authorization: Bearer test-key"));
    let body: serde_json::Value = serde_json::from_str(&seen[0].body).unwrap();
    assert_eq!(body["inferenceConfig"]["maxTokens"], 200);
    assert!(seen[0].path.contains("minimax.minimax-m2.5"));
}

/// Live: a real local Ollama with qwen2.5:3b. Run with
/// `C2Q_LIVE_OLLAMA=1 cargo test live_ollama -- --ignored`.
#[test]
#[ignore]
fn live_ollama() {
    if std::env::var("C2Q_LIVE_OLLAMA").as_deref() != Ok("1") {
        return;
    }
    let c = AiConfig::default();
    let mut o = start(&c);
    assert!(
        matches!(wait_mode(&o), Mode::Ready { .. }),
        "{:?}",
        o.mode()
    );
    let (content, _) = crate::combat::tests::fixture();
    let g = crate::game::GameState::new(
        1,
        crate::game::Character::new(
            "hero",
            "Wren",
            &content.classes[0],
            "hero",
            Default::default(),
            &content,
        ),
        &content,
    );
    let p = tasks::narrate(&g, "drove the bramblehogs out of the barley", "Thornwick");
    o.submit("live", PRIORITY_PLAYER, p, tasks::valid_narration)
        .unwrap();
    let t = Instant::now();
    let mut done = Vec::new();
    while done.is_empty() && t.elapsed() < Duration::from_secs(60) {
        done = o.poll();
        std::thread::sleep(Duration::from_millis(50));
    }
    println!("ollama: {:?} in {:?}", done[0].result, done[0].elapsed);
    assert!(done[0].result.is_ok());
}

/// Live: Amazon Bedrock, opt-in for Code2Quest testing only. Needs
/// `C2Q_LIVE_BEDROCK=1` and the key in `C2Q_BEDROCK_API_KEY`. At most 3 calls of at most
/// 200 output tokens; prints how many calls were made.
#[test]
#[ignore]
fn live_bedrock() {
    if std::env::var("C2Q_LIVE_BEDROCK").as_deref() != Ok("1") {
        return;
    }
    let mut c = AiConfig::default();
    c.provider = "bedrock".into();
    c.timeout_seconds = 60;
    c.bedrock.max_calls = 3;
    let calls = Arc::new(AtomicU32::new(0));
    let b = BedrockConverse::new(&c, calls.clone()).expect("C2Q_BEDROCK_API_KEY is not set");
    let mut p = prompt();
    p.system = "Answer with one JSON object and nothing else.".into();
    p.user = "Task: greet a traveller in one short sentence as a village elder.\nAnswer with JSON exactly like: {\"dialogue\": \"...\"}".into();
    p.max_tokens = 200;
    let raw = b.generate(&p);
    println!("bedrock calls made: {}", calls.load(Ordering::SeqCst));
    let raw = raw.expect("bedrock answered");
    println!("bedrock validated: {:?}", tasks::valid_line(&raw));
    assert!(calls.load(Ordering::SeqCst) <= 3);
}
