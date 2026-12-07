use minos_guard::checkables::Document;
use minos_guard::guard::ClassifierModel;
use minos_guard::shieldstral::Shieldstral;
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MODEL: &str = "served-name";

// A fake vLLM that answers P(yes), or HTTP 503 for None.
async fn fake_vllm(answer: Option<f64>) -> (Shieldstral, MockServer) {
    let server = MockServer::start().await;

    let response = match answer {
        Some(yes) => {
            let top_logprobs = json!([
                {"token": "yes", "logprob": yes.ln()},
                {"token": "no", "logprob": (1.0 - yes).ln()},
            ]);
            let content = json!([{"top_logprobs": top_logprobs}]);
            ResponseTemplate::new(200)
                .set_body_json(json!({"choices": [{"logprobs": {"content": content}}]}))
        }
        None => ResponseTemplate::new(503),
    };
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(response)
        .mount(&server)
        .await;

    let url = format!("{}/v1/chat/completions", server.uri())
        .parse()
        .unwrap();
    (Shieldstral::new(url, MODEL.to_owned(), 4).unwrap(), server)
}

async fn sent(server: &MockServer) -> Value {
    let requests = server.received_requests().await.unwrap();
    requests[0].body_json().unwrap()
}

// The request follows the model card format, and P(yes) comes back.
#[tokio::test]
async fn sends_instruction_query_and_document() {
    let (shieldstral, server) = fake_vllm(Some(0.8)).await;

    let score = shieldstral
        .yes_probability("rules", "query?", &Document::Text("text".to_owned()))
        .await
        .unwrap();

    assert!((score - 0.8).abs() < 1e-9);
    let body = sent(&server).await;
    assert_eq!(body["model"], MODEL);
    assert_eq!(
        body["messages"][1],
        json!({
            "role": "user",
            "content": "<Instruct>: rules\n\n<Query>: query?\n\n<Document>: text",
        })
    );
    assert_eq!(body["max_tokens"], 1);
    assert_eq!(body["logprobs"], true);
    assert_eq!(body["top_logprobs"], 20);
}

#[tokio::test]
async fn sends_images_as_image_url() {
    let (shieldstral, server) = fake_vllm(Some(0.1)).await;

    shieldstral
        .yes_probability("rules", "q", &Document::Image("data:x".to_owned()))
        .await
        .unwrap();

    assert_eq!(
        sent(&server).await["messages"][1]["content"],
        json!([
            {"type": "text", "text": "<Instruct>: rules\n\n<Query>: q\n\n<Document>: "},
            {"type": "image_url", "image_url": {"url": "data:x"}},
        ])
    );
}

#[tokio::test]
async fn http_errors_fail() {
    let (shieldstral, _server) = fake_vllm(None).await;

    let score = shieldstral
        .yes_probability("i", "q", &Document::Text("text".to_owned()))
        .await;

    assert!(score.is_err());
}
