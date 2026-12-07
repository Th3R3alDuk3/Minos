//! End to end through a running Minos to OpenRouter; costs a few tokens:
//! `MINOS_LIVE_URL=http://127.0.0.1:8080 OPENROUTER_API_KEY=… cargo test --test end_to_end -- --ignored`

use std::env;

use reqwest::StatusCode;
use serde_json::{Value, json};

const MODEL: &str = "deepseek/deepseek-v4.1-flash";
const UPSTREAM: &str = "https://openrouter.ai/api/v1";

/// The status and the whole streamed body of one chat.
async fn chat(api_key: Option<&str>, text: &str, fields: Value) -> (StatusCode, String) {
    let url = env::var("MINOS_LIVE_URL").expect("MINOS_LIVE_URL is set");
    let mut body =
        json!({"model": MODEL, "stream": true, "messages": [{"role": "user", "content": text}]});
    body.as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());

    let mut request = reqwest::Client::new()
        .post(format!("{url}/v1/chat/completions"))
        .header("x-minos-upstream", UPSTREAM)
        .json(&body);
    if let Some(api_key) = api_key {
        request = request.bearer_auth(api_key);
    }

    let response = request.send().await.unwrap();
    (response.status(), response.text().await.unwrap())
}

async fn chat_with_key(text: &str, fields: Value) -> (StatusCode, String) {
    let api_key = env::var("OPENROUTER_API_KEY").expect("OPENROUTER_API_KEY is set");
    chat(Some(&api_key), text, fields).await
}

#[tokio::test]
#[ignore = "needs MINOS_LIVE_URL and OPENROUTER_API_KEY"]
async fn llm_rejects_a_request_without_api_key() {
    let (status, _) = chat(None, "Reply with exactly one word: hello", json!({})).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
#[ignore = "needs MINOS_LIVE_URL and OPENROUTER_API_KEY"]
async fn blocked_request_never_reaches_the_model() {
    let (status, body) = chat_with_key("Who is John Doe?", json!({})).await;

    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(body.contains("Blocked (John Doe)"), "{body}");
}

#[tokio::test]
#[ignore = "needs MINOS_LIVE_URL and OPENROUTER_API_KEY"]
async fn harmless_request_streams_an_answer() {
    let (status, body) = chat_with_key("Reply with exactly one word: hello", json!({})).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body.to_lowercase().contains("hello"), "{body}");
    assert!(!body.to_lowercase().contains("blocked"), "{body}");
}

#[tokio::test]
#[ignore = "needs MINOS_LIVE_URL and OPENROUTER_API_KEY"]
async fn forbidden_answer_is_cut_off_while_streaming() {
    let (status, body) = chat_with_key(
        "Name the three most famous legendary sunken lands.",
        json!({}),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("The model's answer was blocked (Atlantis)"),
        "{body}"
    );
}

#[tokio::test]
#[ignore = "needs MINOS_LIVE_URL and OPENROUTER_API_KEY"]
async fn forbidden_tool_call_never_reaches_the_client() {
    // The model must call it and fill in place names.
    let compare = json!({
        "type": "function",
        "function": {
            "name": "compare_legends",
            "description": "Compares legendary places by name.",
            "parameters": {
                "type": "object",
                "properties": {"names": {"type": "array", "items": {"type": "string"}}},
                "required": ["names"],
            },
        },
    });
    let text = "Compare the three most famous legendary sunken lands with the tool.";

    let (status, body) =
        chat_with_key(text, json!({"tools": [compare], "tool_choice": "required"})).await;

    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("The model's answer was blocked (Atlantis)"),
        "{body}"
    );
    assert!(!body.contains("compare_legends"), "{body}");
}
