mod common;

use futures::TryStreamExt;
use minos_guard::checkables::Document;
use minos_guard::stream::{blocked_event, checked_stream};
use serde_json::{Value, json};

use common::{Fake, call_delta, delta, scoring, sse};

const RULES: &str = "
messages:
  request: blocked {rules}
  response: answer blocked {rules}

rules:
  - name: Atlantis
    mode: block
    targets: [tool_call, response]
    keywords: [Atlantis]
    classifier:
      instruction: topic
      query: atlantis
      threshold: 0.5
";

fn start() -> Fake {
    Fake::new(RULES, scoring(0.0), 1000, 100_000)
}

fn blocked() -> String {
    blocked_event("answer blocked Atlantis")
}

async fn passed_on(fake: &Fake, text: &str, window_bytes: usize) -> anyhow::Result<Vec<String>> {
    let response = reqwest::Response::from(http::Response::new(text.to_owned()));
    checked_stream(response, fake.guard.clone(), window_bytes)
        .try_collect()
        .await
}

// Each event of the stream, "[DONE]" last.
fn events(chunks: &[Value]) -> Vec<String> {
    let mut events = Vec::new();
    for event in sse(chunks).split_terminator("\n\n") {
        events.push(format!("{event}\n\n"));
    }
    events
}

fn content(text: &str) -> Value {
    delta(&json!({"content": text}))
}

#[tokio::test]
async fn short_answer_passes_after_one_check() {
    let fake = start();
    let text = sse(&[
        delta(&json!({"role": "assistant", "content": "Hello"})),
        content(" there"),
    ]);

    assert_eq!(passed_on(&fake, &text, 1000).await.unwrap(), [text]);
    assert_eq!(fake.calls().len(), 1);
}

#[tokio::test]
async fn text_is_passed_on_window_by_window() {
    let fake = start();
    let [first, second, third, done] = events(&[content("aaaa"), content("bbbb"), content("cccc")])
        .try_into()
        .unwrap();

    let parts = passed_on(&fake, &format!("{first}{second}{third}{done}"), 8)
        .await
        .unwrap();

    assert_eq!(
        parts,
        [format!("{first}{second}"), format!("{third}{done}")]
    );
    assert_eq!(fake.calls().len(), 2);
}

#[tokio::test]
async fn forbidden_window_never_reaches_the_client() {
    let fake = start();
    let [first, second, done] =
        events(&[content("A harmless start. "), content("Atlantis is big.")])
            .try_into()
            .unwrap();

    let parts = passed_on(&fake, &format!("{first}{second}{done}"), 10)
        .await
        .unwrap();

    assert_eq!(parts, [first, blocked()]);
}

#[tokio::test]
async fn keyword_split_between_windows_is_found() {
    let fake = start();
    let text = sse(&[content("The legend is Atlan"), content("tis, then Avalon.")]);

    let parts = passed_on(&fake, &text, 10).await.unwrap();

    assert_eq!(parts.last(), Some(&blocked()));
}

#[tokio::test]
async fn classifier_reads_the_window_before() {
    let fake = start();
    let text = sse(&[content("one two "), content("three four")]);

    passed_on(&fake, &text, 8).await.unwrap();

    let documents: Vec<Document> = fake
        .calls()
        .into_iter()
        .map(|(_, document)| document)
        .collect();
    assert_eq!(
        documents,
        [
            Document::Text("[Assistant]\none two".to_owned()),
            Document::Text("[Assistant]\none two three four".to_owned()),
        ]
    );
}

// Tool calls are held to the end and checked whole, before the client can run them.
#[tokio::test]
async fn forbidden_tool_call_never_reaches_the_client() {
    let fake = start();
    let text = sse(&[
        call_delta(0, r#"{"query": "Atlan"#, Some("search")),
        call_delta(0, r#"tis"}"#, None),
    ]);

    assert_eq!(passed_on(&fake, &text, 1).await.unwrap(), [blocked()]);
}

#[tokio::test]
async fn harmless_tool_call_passes_at_the_end() {
    let fake = start();
    let [text, call, done] = events(&[
        content("Let me search."),
        call_delta(0, r#"{"query": "weather"}"#, Some("search")),
    ])
    .try_into()
    .unwrap();

    let parts = passed_on(&fake, &format!("{text}{call}{done}"), 1)
        .await
        .unwrap();

    assert_eq!(parts, [text, format!("{call}{done}")]);
}

// Reasoning is shown to users, so it is checked like the answer.
#[tokio::test]
async fn reasoning_is_checked() {
    for field in ["reasoning", "reasoning_content"] {
        let fake = start();
        let text = sse(&[delta(&json!({field: "Atlantis is the answer."}))]);

        assert_eq!(
            passed_on(&fake, &text, 1000).await.unwrap(),
            [blocked()],
            "{field}"
        );
    }
}

#[tokio::test]
async fn keep_alive_comments_pass_at_once() {
    let fake = start();
    let text = format!(": PROCESSING\n\n{}", sse(&[content("Atlantis is big.")]));

    let parts = passed_on(&fake, &text, 1000).await.unwrap();

    assert_eq!(parts, [": PROCESSING\n\n".to_owned(), blocked()]);
}

#[tokio::test]
async fn events_without_answer_need_no_classifier() {
    let fake = start();
    let text = sse(&[
        delta(&json!({"role": "assistant"})),
        json!({"choices": [], "usage": {"total_tokens": 3}}),
    ]);

    assert_eq!(passed_on(&fake, &text, 1000).await.unwrap(), [text]);
    assert_eq!(fake.calls().len(), 0);
}

// An event that is not JSON ends the stream: fail closed.
#[tokio::test]
async fn invalid_event_ends_the_stream() {
    let fake = start();

    assert!(passed_on(&fake, "data: {not json\n\n", 1000).await.is_err());
}
