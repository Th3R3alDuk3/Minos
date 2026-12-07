use std::fs;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use clap::Parser;
use http_body_util::BodyExt;
use minos::app::{App, router};
use minos::settings::Settings;
use minos::upstream::UPSTREAM_HEADER;
use minos_guard::rules::RulesStore;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const RULES: &str = "
messages:
  request: blocked {rules}
  response: answer blocked {rules}

rules:
  - name: Atlantis
    mode: block
    targets: [prompt, tool_call, response]
    keywords: [Atlantis]
";

const CLASSIFIER: &str = "
    classifier:
      instruction: topic
      query: q
      threshold: 0.5
";

struct Minos {
    router: Router,
    llm: MockServer,
    _rules_folder: TempDir,
}

impl Minos {
    // Nothing listens on port 9: every Shieldstral call fails.
    async fn start(answer: ResponseTemplate, rules: &str, arguments: &[&str]) -> Self {
        let rules_folder = tempfile::tempdir().unwrap();
        let rules_file = rules_folder.path().join("rules.yaml");
        fs::write(&rules_file, rules).unwrap();

        let rules_file = rules_file.to_str().unwrap();
        let mut command = vec![
            "minos",
            "--rules-file",
            rules_file,
            "--shieldstral-url",
            "http://127.0.0.1:9/v1",
        ];
        command.extend(arguments);
        let settings = Settings::try_parse_from(command).unwrap();

        let llm = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/chat/completions"))
            .respond_with(answer)
            .mount(&llm)
            .await;

        let rules_store = Arc::new(RulesStore::open(settings.rules_file.clone()).unwrap());
        let app = App::new(&settings, rules_store).unwrap();

        Self {
            router: router(Arc::new(app)),
            llm,
            _rules_folder: rules_folder,
        }
    }

    async fn answering(answer: ResponseTemplate) -> Self {
        Self::start(answer, RULES, &["--upstream-hosts", "127.0.0.1"]).await
    }

    fn upstream(&self) -> String {
        format!("{}/v1", self.llm.uri())
    }

    async fn post(
        &self,
        uri: &str,
        body: impl Into<Body>,
        upstream: Option<&str>,
    ) -> (StatusCode, String, String) {
        let mut request = Request::post(uri).header("authorization", "Bearer key");
        if let Some(upstream) = upstream {
            request = request.header(UPSTREAM_HEADER, upstream);
        }

        let response = self
            .router
            .clone()
            .oneshot(request.body(body.into()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let content_type = response
            .headers()
            .get("content-type")
            .map_or("", |value| value.to_str().unwrap())
            .to_owned();
        let body = response.into_body().collect().await.unwrap().to_bytes();

        (
            status,
            content_type,
            String::from_utf8(body.to_vec()).unwrap(),
        )
    }

    async fn chat(&self, body: &Value) -> (StatusCode, String) {
        let (status, _, body) = self
            .post(
                "/v1/chat/completions",
                body.to_string(),
                Some(&self.upstream()),
            )
            .await;
        (status, body)
    }

    async fn llm_requests(&self) -> usize {
        self.llm.received_requests().await.unwrap().len()
    }
}

fn answers(text: &str, calls: &[(&str, &str)]) -> ResponseTemplate {
    let mut tool_calls = Vec::new();
    for (name, arguments) in calls {
        tool_calls.push(json!({"id": name, "type": "function", "function": {"name": name, "arguments": arguments}}));
    }
    let message = json!({"role": "assistant", "content": text, "tool_calls": tool_calls});
    ResponseTemplate::new(200).set_body_json(json!({"choices": [{"index": 0, "message": message}]}))
}

fn streams(text: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(text.to_owned(), "text/event-stream")
}

fn sse(contents: &[&str]) -> String {
    let mut events = Vec::new();
    for content in contents {
        let chunk = json!({"choices": [{"index": 0, "delta": {"content": content}}]});
        events.push(format!("data: {chunk}\n\n"));
    }
    events.push("data: [DONE]\n\n".to_owned());
    events.concat()
}

fn chat(messages: &Value) -> Value {
    json!({"model": "m", "messages": messages})
}

fn hi() -> Value {
    chat(&json!([{"role": "user", "content": "Hi"}]))
}

fn streamed_hi() -> Value {
    json!({"model": "m", "stream": true, "messages": [{"role": "user", "content": "Hi"}]})
}

fn error(body: &str) -> Value {
    serde_json::from_str::<Value>(body).unwrap()["error"].clone()
}

#[tokio::test]
async fn harmless_chat_is_sent_on_unchanged() {
    let minos = Minos::answering(answers("Hello", &[])).await;
    let body =
        r#"{"model": "m",  "temperature": 0.3, "messages": [{"role": "user", "content": "Hi"}]}"#;

    let (status, _, answer) = minos
        .post("/v1/chat/completions", body, Some(&minos.upstream()))
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        serde_json::from_str::<Value>(&answer).unwrap()["choices"][0]["message"]["content"],
        "Hello"
    );
    let sent = &minos.llm.received_requests().await.unwrap()[0];
    assert_eq!(sent.body, body.as_bytes());
    assert_eq!(sent.headers["authorization"], "Bearer key");
    assert!(!sent.headers.contains_key(UPSTREAM_HEADER));
}

#[tokio::test]
async fn upstream_must_be_allowed() {
    let minos = Minos::answering(answers("Hi", &[])).await;

    for upstream in [
        None,
        Some("https://evil.test/v1"),
        Some("ftp://127.0.0.1/v1"),
    ] {
        let (status, _, _) = minos
            .post("/v1/chat/completions", hi().to_string(), upstream)
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{upstream:?}");
    }
    assert_eq!(minos.llm_requests().await, 0);
}

#[tokio::test]
async fn no_upstream_is_allowed_by_default() {
    let minos = Minos::start(answers("Hi", &[]), RULES, &[]).await;

    assert_eq!(minos.chat(&hi()).await.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn blocked_chat_never_reaches_the_llm() {
    let minos = Minos::answering(answers("Hi", &[])).await;

    let (status, body) = minos
        .chat(&chat(&json!([{"role": "user", "content": "Atlantis?"}])))
        .await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(
        error(&body),
        json!({"message": "blocked Atlantis", "type": "guardrail_blocked"})
    );
    assert_eq!(minos.llm_requests().await, 0);
}

#[tokio::test]
async fn chat_with_image_is_sent_on() {
    let minos = Minos::answering(answers("Hi", &[])).await;
    let content = json!([
        {"type": "text", "text": "Look"},
        {"type": "image_url", "image_url": {"url": "data:image/png;base64,abc"}},
    ]);

    let (status, _) = minos
        .chat(&chat(&json!([{"role": "user", "content": content}])))
        .await;

    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn unknown_message_shapes_are_rejected() {
    let minos = Minos::answering(answers("Hi", &[])).await;
    let messages = [
        json!({"role": "developer", "content": "x"}),
        json!({"role": "user", "content": [{"type": "input_audio", "input_audio": {"data": "x"}}]}),
        json!({"role": "user", "content": [{"type": "image_url", "image_url": {"url": "http://open-webui:8080/health"}}]}),
        json!({"role": "assistant", "function_call": {"name": "f", "arguments": "{}"}}),
    ];

    for message in messages {
        let (status, body) = minos.chat(&chat(&json!([message]))).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{message}");
        assert_eq!(error(&body)["type"], "invalid_request_error");
        assert!(
            error(&body)["message"]
                .as_str()
                .unwrap()
                .contains("messages[0]"),
            "{body}"
        );
    }
}

// Legacy function definitions would steer the model unchecked.
#[tokio::test]
async fn legacy_functions_are_rejected() {
    let minos = Minos::answering(answers("Hi", &[])).await;
    let mut body = hi();
    body["functions"] = json!([{"name": "f", "description": "x"}]);

    let (status, body) = minos.chat(&body).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        error(&body)["message"]
            .as_str()
            .unwrap()
            .contains("functions")
    );
}

// Duplicate keys too: Minos and the LLM could read different ones.
#[tokio::test]
async fn invalid_json_is_rejected() {
    let minos = Minos::answering(answers("Hi", &[])).await;
    let duplicate = r#"{"messages": [], "messages": [{"role": "user", "content": "Atlantis?"}]}"#;

    for body in ["{not json", duplicate] {
        let (status, _, _) = minos
            .post("/v1/chat/completions", body, Some(&minos.upstream()))
            .await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
}

#[tokio::test]
async fn chat_fails_closed_when_shieldstral_is_down() {
    let minos = Minos::start(
        answers("Hi", &[]),
        &format!("{RULES}{CLASSIFIER}"),
        &["--upstream-hosts", "127.0.0.1"],
    )
    .await;

    let (status, body) = minos.chat(&hi()).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(error(&body)["type"], "server_error");
    assert_eq!(minos.llm_requests().await, 0);
}

#[tokio::test]
async fn llm_errors_are_passed_on() {
    let rate_limited = json!({"error": {"message": "slow down", "type": "rate_limit"}});
    let minos = Minos::answering(ResponseTemplate::new(429).set_body_json(&rate_limited)).await;

    let (status, body) = minos.chat(&hi()).await;

    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), rate_limited);
}

#[tokio::test]
async fn unreachable_llm_gets_502() {
    let minos = Minos::answering(answers("Hi", &[])).await;

    let (status, _, body) = minos
        .post(
            "/v1/chat/completions",
            hi().to_string(),
            Some("http://127.0.0.1:9/v1"),
        )
        .await;

    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(error(&body)["type"], "upstream_error");
}

#[tokio::test]
async fn forbidden_answer_is_blocked() {
    let minos = Minos::answering(answers("Atlantis is big.", &[])).await;

    let (status, body) = minos.chat(&hi()).await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(error(&body)["message"], "answer blocked Atlantis");
}

#[tokio::test]
async fn forbidden_tool_call_is_blocked() {
    let minos = Minos::answering(answers("", &[("search", r#"{"query": "Atlantis"}"#)])).await;

    assert_eq!(minos.chat(&hi()).await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn harmless_stream_passes() {
    let events = sse(&["Hel", "lo"]);
    let minos = Minos::answering(streams(&events)).await;

    let (status, content_type, body) = minos
        .post(
            "/v1/chat/completions",
            streamed_hi().to_string(),
            Some(&minos.upstream()),
        )
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "text/event-stream");
    assert_eq!(body, events);
}

#[tokio::test]
async fn forbidden_stream_ends_with_the_block_message() {
    let minos = Minos::answering(streams(&sse(&["Atlantis is big."]))).await;

    let (_, body) = minos.chat(&streamed_hi()).await;

    assert!(body.contains("answer blocked Atlantis"));
    assert!(!body.contains("is big"));
}

// Other endpoints do not exist, so a gateway cannot route around the checks.
#[tokio::test]
async fn other_endpoints_are_not_found() {
    let minos = Minos::answering(answers("Hi", &[])).await;

    let (status, _, _) = minos
        .post(
            "/v1/embeddings",
            r#"{"input": "Atlantis"}"#,
            Some(&minos.upstream()),
        )
        .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
