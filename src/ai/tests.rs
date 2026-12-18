//! AI tests against a fake HTTP server on localhost. No real model is called here, except by
//! the two `#[ignore]` live tests, which also need an explicit environment variable.

// Tests tweak one or two settings on top of the defaults.
#![allow(clippy::field_reassign_with_default)]

use super::config::AiConfig;
use super::orchestrator::{Mode, Orchestrator, PRIORITY_BACKGROUND, PRIORITY_PLAYER};
use super::provider::{AiError, BedrockConverse, Ollama, OpenAiCompatible, Prompt, Provider};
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
                // A rate limit says when to come back (at once, to keep tests fast).
                let extra = if status == 429 {
                    "Retry-After: 0\r\n"
                } else {
                    ""
                };
                let resp = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{text}",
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
    c.max_cloud_calls = 2;
    let calls = Arc::new(AtomicU32::new(0));
    let b = BedrockConverse::with_key(&c, Some("test-key".into()), calls.clone());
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
    assert_eq!(body["inferenceConfig"]["maxTokens"], 300);
    assert_eq!(seen[0].path, "/model/minimax.minimax-m2.5/converse");
}

#[test]
fn bedrock_without_a_key_falls_back_and_calls_nothing() {
    let f = fake(Arc::new(|_: &Seen| (200, "{}".into(), 0)));
    let mut c = AiConfig::default();
    c.provider = "bedrock".into();
    c.bedrock.endpoint = Some(f.url.clone());
    let b = BedrockConverse::with_key(&c, None, Arc::new(AtomicU32::new(0)));
    let o = Orchestrator::start(Box::new(b), 1, 4, 1);
    let Mode::Fallback(why) = wait_mode(&o) else {
        panic!("{:?}", o.mode())
    };
    assert!(why.contains("C2Q_BEDROCK_API_KEY"), "{why}");
    assert!(f.seen.lock().unwrap().is_empty());
}

#[test]
fn bedrock_model_ids_are_escaped_in_the_path() {
    let f = fake(Arc::new(|_: &Seen| (500, "{}".into(), 0)));
    let mut c = AiConfig::default();
    c.provider = "bedrock".into();
    c.bedrock.endpoint = Some(f.url.clone());
    c.bedrock.model = "vendor.model-v1:0".into();
    let b = BedrockConverse::with_key(&c, Some("k".into()), Arc::new(AtomicU32::new(0)));
    let _ = b.generate(&prompt());
    assert_eq!(
        f.seen.lock().unwrap()[0].path,
        "/model/vendor.model-v1%3A0/converse"
    );
}

#[test]
fn keys_from_a_dotenv_line_are_cleaned() {
    use super::provider::clean_key;
    assert_eq!(clean_key(" \"ABSK123\"\r\n").as_deref(), Some("ABSK123"));
    assert_eq!(clean_key("'abc'").as_deref(), Some("abc"));
    assert_eq!(clean_key("  "), None);
    assert_eq!(clean_key("\"\""), None);
}

// OpenAI-compatible servers.

const LINE: &str = r#"{"dialogue": "Mind the brambles.", "emotion": "calm"}"#;

fn completion(content: &str) -> (u16, String, u64) {
    (
        200,
        serde_json::json!({"choices": [{"index": 0, "message": {"role": "assistant", "content": content}}]})
            .to_string(),
        0,
    )
}

/// An OpenAI-compatible look-alike listing `m1`; `chat` decides the completions answer.
fn openai_server(chat: impl Fn(&Seen) -> (u16, String, u64) + Send + Sync + 'static) -> Fake {
    fake(Arc::new(move |r: &Seen| match r.path.as_str() {
        "/v1/models" => (
            200,
            r#"{"object":"list","data":[{"id":"m1"},{"id":"m2"}]}"#.into(),
            0,
        ),
        "/v1/chat/completions" => chat(r),
        _ => (404, "{}".into(), 0),
    }))
}

fn openai_cfg(f: &Fake) -> AiConfig {
    let mut c = cfg(&f.url);
    c.provider = "openai".into();
    c.openai.base_url = format!("{}/v1", f.url);
    c.openai.model = "m1".into();
    c
}

fn start_openai(c: &AiConfig, key: Option<&str>) -> Orchestrator {
    let p = OpenAiCompatible::with_key(c, key.map(String::from), Arc::new(AtomicU32::new(0)));
    Orchestrator::start(Box::new(p), 1, c.queue_capacity, c.max_retries)
}

fn ask(o: &mut Orchestrator) -> Result<String, AiError> {
    o.submit("k", PRIORITY_PLAYER, prompt(), tasks::valid_line)
        .unwrap();
    wait_done(o, 1).remove(0).result
}

fn counter() -> (Arc<AtomicU32>, Arc<AtomicU32>) {
    let n = Arc::new(AtomicU32::new(0));
    (n.clone(), n)
}

#[test]
fn openai_compatible_answers_with_the_key_json_mode_and_capped_tokens() {
    let f = openai_server(|_| completion(LINE));
    let c = openai_cfg(&f);
    let p = OpenAiCompatible::with_key(&c, Some("sk-test".into()), Arc::new(AtomicU32::new(0)));
    assert!(!format!("{p:?}").contains("sk-test"), "key never printed");
    let mut big = prompt();
    big.max_tokens = 500;
    assert_eq!(p.generate(&big).unwrap(), LINE);
    let mut o = start_openai(&c, Some("sk-test"));
    assert!(
        matches!(wait_mode(&o), Mode::Ready { .. }),
        "{:?}",
        o.mode()
    );
    assert_eq!(o.models(), vec!["m1".to_string(), "m2".to_string()]);
    assert_eq!(ask(&mut o).as_deref(), Ok("Mind the brambles."));
    let seen = f.seen.lock().unwrap();
    assert!(seen.iter().all(|s| {
        s.headers
            .iter()
            .any(|h| h.eq_ignore_ascii_case("authorization: bearer sk-test"))
    }));
    let body: serde_json::Value = serde_json::from_str(&seen[0].body).unwrap();
    assert_eq!(body["model"], "m1");
    assert_eq!(body["max_tokens"], 300);
    assert_eq!(body["stream"], false);
    assert_eq!(body["response_format"]["type"], "json_object");
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["messages"][1]["content"], "<data>{}</data>");
}

#[test]
fn local_openai_servers_need_no_key() {
    let f = openai_server(|_| completion(LINE));
    let mut o = start_openai(&openai_cfg(&f), None);
    assert!(matches!(wait_mode(&o), Mode::Ready { .. }));
    assert!(ask(&mut o).is_ok());
    let seen = f.seen.lock().unwrap();
    assert!(seen.iter().all(|s| {
        !s.headers
            .iter()
            .any(|h| h.to_lowercase().starts_with("authorization"))
    }));
}

#[test]
fn a_refused_key_means_fallback_without_retrying() {
    // Refused at the health check.
    let f = fake(Arc::new(|_: &Seen| {
        (
            401,
            r#"{"error":{"message":"Incorrect API key"}}"#.into(),
            0,
        )
    }));
    let o = start_openai(&openai_cfg(&f), Some("bad"));
    let Mode::Fallback(why) = wait_mode(&o) else {
        panic!("{:?}", o.mode())
    };
    assert!(why.contains("API key"), "{why}");
    // Refused on a request: fallback at once, one call only, and no re-checking.
    let (n, n2) = counter();
    let f = openai_server(move |_| {
        n2.fetch_add(1, Ordering::SeqCst);
        (401, "{}".into(), 0)
    });
    let mut c = openai_cfg(&f);
    c.max_retries = 3;
    let mut o = start_openai(&c, Some("bad"));
    wait_mode(&o);
    assert_eq!(ask(&mut o), Err(AiError::Http(401)));
    assert_eq!(n.load(Ordering::SeqCst), 1);
    assert!(matches!(o.mode(), Mode::Fallback(_)));
}

#[test]
fn rate_limits_are_retried_a_limited_number_of_times() {
    // Busy twice, then fine: two retries are enough.
    let (n, n2) = counter();
    let f = openai_server(move |_| {
        if n2.fetch_add(1, Ordering::SeqCst) < 2 {
            (429, r#"{"error":{"message":"slow down"}}"#.into(), 0)
        } else {
            completion(LINE)
        }
    });
    let mut c = openai_cfg(&f);
    c.max_retries = 2;
    let mut o = start_openai(&c, Some("k"));
    wait_mode(&o);
    assert!(ask(&mut o).is_ok());
    assert_eq!(n.load(Ordering::SeqCst), 3);
    // Always busy: give up after the retries, and stay ready for later.
    let (n, n2) = counter();
    let f = openai_server(move |_| {
        n2.fetch_add(1, Ordering::SeqCst);
        (429, "{}".into(), 0)
    });
    let mut c = openai_cfg(&f);
    c.max_retries = 2;
    let mut o = start_openai(&c, Some("k"));
    wait_mode(&o);
    assert_eq!(ask(&mut o), Err(AiError::RateLimited(Some(0))));
    assert_eq!(n.load(Ordering::SeqCst), 3, "first try plus two retries");
    assert!(matches!(o.mode(), Mode::Ready { .. }));
}

#[test]
fn invalid_answers_from_openai_servers_are_rejected() {
    let completion_of = |t: &str| completion(t).1;
    for body in [
        "this is not json".to_string(),
        r#"{"choices":[]}"#.to_string(),
        completion_of("As an AI I cannot help"),
        completion_of(r#"{"emotion":"calm"}"#),
    ] {
        let (n, n2) = counter();
        let body2 = body.clone();
        let f = openai_server(move |_| {
            n2.fetch_add(1, Ordering::SeqCst);
            (200, body2.clone(), 0)
        });
        let mut o = start_openai(&openai_cfg(&f), None);
        wait_mode(&o);
        assert!(matches!(ask(&mut o), Err(AiError::Invalid(_))), "{body}");
        assert_eq!(n.load(Ordering::SeqCst), 2, "one retry");
    }
}

#[test]
fn slow_openai_servers_time_out() {
    let f = openai_server(|_| {
        let mut r = completion(LINE);
        r.2 = 4_000;
        r
    });
    let mut c = openai_cfg(&f);
    c.timeout_seconds = 2;
    let mut o = start_openai(&c.clamped(), None);
    wait_mode(&o);
    assert_eq!(ask(&mut o), Err(AiError::Timeout));
}

#[test]
fn streamed_answers_are_put_back_together() {
    let f = openai_server(|_| {
        let piece = |t: &str| {
            format!(
                "data: {}\n\n",
                serde_json::json!({"choices": [{"index": 0, "delta": {"content": t}}]})
            )
        };
        let mut body = String::from(": keep-alive\n\n");
        for t in [r#"{"dialogue": "Mind "#, r#"the brambles."}"#] {
            body.push_str(&piece(t));
        }
        body.push_str("data: [DONE]\n\n");
        (200, body, 0)
    });
    let mut c = openai_cfg(&f);
    c.openai.stream = true;
    let mut o = start_openai(&c, None);
    wait_mode(&o);
    assert_eq!(ask(&mut o).as_deref(), Ok("Mind the brambles."));
    let seen = f.seen.lock().unwrap();
    let chat = seen
        .iter()
        .find(|s| s.path.ends_with("/completions"))
        .unwrap();
    let body: serde_json::Value = serde_json::from_str(&chat.body).unwrap();
    assert_eq!(body["stream"], true);
}

#[test]
fn servers_without_json_mode_are_asked_again_without_it() {
    let f = openai_server(|r| {
        if r.body.contains("response_format") {
            (
                400,
                r#"{"error":{"message":"response_format is not supported by this model"}}"#.into(),
                0,
            )
        } else {
            completion(LINE)
        }
    });
    let mut o = start_openai(&openai_cfg(&f), None);
    wait_mode(&o);
    assert!(ask(&mut o).is_ok());
    o.submit("k2", PRIORITY_PLAYER, prompt(), tasks::valid_line)
        .unwrap();
    assert!(wait_done(&mut o, 1)[0].result.is_ok());
    let seen = f.seen.lock().unwrap();
    let chats: Vec<_> = seen
        .iter()
        .filter(|s| s.path.ends_with("/completions"))
        .collect();
    assert_eq!(chats.len(), 3, "one refusal, then plain requests only");
    assert!(!chats[2].body.contains("response_format"));
}

#[test]
fn the_cloud_budget_stops_calls_before_they_leave() {
    let f = openai_server(|_| completion(LINE));
    let mut c = openai_cfg(&f);
    c.max_cloud_calls = 1;
    let mut o = start_openai(&c, None);
    wait_mode(&o);
    assert!(ask(&mut o).is_ok());
    o.submit("k2", PRIORITY_PLAYER, prompt(), tasks::valid_line)
        .unwrap();
    assert_eq!(wait_done(&mut o, 1)[0].result, Err(AiError::Budget));
    assert!(matches!(o.mode(), Mode::Fallback(_)));
    let chats = f
        .seen
        .lock()
        .unwrap()
        .iter()
        .filter(|s| s.path.ends_with("/completions"))
        .count();
    assert_eq!(chats, 1);
}

#[test]
fn cloud_providers_wait_for_the_players_ok() {
    // A provider off this computer stays off until the player agrees.
    let mut c = AiConfig::default();
    c.provider = "openai".into();
    c.openai.model = "m1".into();
    let mut o = super::start(&c, Arc::new(AtomicU32::new(0)));
    let Mode::Fallback(why) = o.mode() else {
        panic!("{:?}", o.mode())
    };
    assert!(why.contains("OK"), "{why}");
    assert_eq!(
        o.submit("k", PRIORITY_PLAYER, prompt(), tasks::valid_line),
        Err(AiError::Disabled)
    );
    // A server on this computer needs no OK.
    let f = openai_server(|_| completion(LINE));
    let c = openai_cfg(&f);
    assert!(!c.needs_consent());
    let o = super::start(&c, Arc::new(AtomicU32::new(0)));
    assert!(
        matches!(wait_mode(&o), Mode::Ready { .. }),
        "{:?}",
        o.mode()
    );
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
/// `C2Q_LIVE_BEDROCK=1` and the key in `C2Q_BEDROCK_API_KEY`. One call of at most 300 output
/// tokens (the budget allows 3); prints how many calls were made.
#[test]
#[ignore]
fn live_bedrock() {
    if std::env::var("C2Q_LIVE_BEDROCK").as_deref() != Ok("1") {
        return;
    }
    let mut c = AiConfig::default();
    c.provider = "bedrock".into();
    c.timeout_seconds = 60;
    c.max_cloud_calls = 3;
    let calls = Arc::new(AtomicU32::new(0));
    let b = BedrockConverse::new(&c, calls.clone());
    b.health().expect("C2Q_BEDROCK_API_KEY is not set");
    let mut p = prompt();
    p.system = "Answer with one JSON object and nothing else.".into();
    p.user = "Task: greet a traveller in one short sentence as a village elder.\nAnswer with JSON exactly like: {\"dialogue\": \"...\"}".into();
    p.max_tokens = 300;
    let raw = b.generate(&p);
    println!("bedrock calls made: {}", calls.load(Ordering::SeqCst));
    let raw = raw.expect("bedrock answered");
    println!("bedrock validated: {:?}", tasks::valid_line(&raw));
    assert!(calls.load(Ordering::SeqCst) <= 3);
}
