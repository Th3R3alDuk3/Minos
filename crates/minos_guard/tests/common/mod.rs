// Each test file uses only some of the helpers.
#![allow(dead_code)]

use std::fs;
use std::future;
use std::sync::{Arc, Mutex};

use anyhow::Result;
use minos_guard::checkables::Document;
use minos_guard::guard::{ClassifierModel, Guard};
use minos_guard::openai::ChatRequest;
use minos_guard::rules::RulesStore;
use serde_json::{Value, json};

pub const IMAGE: &str = "data:image/png;base64,abc";

pub const SHIPPED_RULES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config/rules.yaml");

pub fn system(text: &str) -> Value {
    json!({"role": "system", "content": text})
}

pub fn user(content: impl Into<Value>) -> Value {
    json!({"role": "user", "content": content.into()})
}

pub fn assistant(text: &str) -> Value {
    assistant_calls(Some(text), &[])
}

pub fn assistant_calls(text: Option<&str>, calls: &[(&str, &str)]) -> Value {
    let mut tool_calls = Vec::new();
    for (name, arguments) in calls {
        tool_calls.push(json!({
            "id": name,
            "type": "function",
            "function": {"name": name, "arguments": arguments},
        }));
    }
    json!({"role": "assistant", "content": text, "tool_calls": tool_calls})
}

pub fn tool(text: &str) -> Value {
    json!({"role": "tool", "tool_call_id": "1", "content": text})
}

pub fn text_part(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

pub fn image_part(url: &str) -> Value {
    json!({"type": "image_url", "image_url": {"url": url}})
}

pub fn chat_request(messages: &[Value]) -> ChatRequest {
    serde_json::from_value(json!({"messages": messages})).expect("valid chat")
}

pub fn delta(fields: &Value) -> Value {
    json!({"choices": [{"index": 0, "delta": fields}]})
}

pub fn call_delta(index: usize, arguments: &str, name: Option<&str>) -> Value {
    let function = json!({"name": name, "arguments": arguments});
    delta(&json!({"tool_calls": [{"index": index, "function": function}]}))
}

pub fn sse(chunks: &[Value]) -> String {
    let mut events = Vec::new();
    for chunk in chunks {
        events.push(format!("data: {chunk}\n\n"));
    }
    events.push("data: [DONE]\n\n".to_owned());
    events.concat()
}

pub fn answer(text: Option<&str>, calls: &[(&str, &str)]) -> Value {
    json!({"choices": [{"index": 0, "message": assistant_calls(text, calls)}]})
}

/// P(yes) for a query and a document, or an error.
pub type Classify = Arc<dyn Fn(&str, &Document) -> Result<f64> + Send + Sync>;

pub fn scoring(value: f64) -> Classify {
    Arc::new(move |_, _| Ok(value))
}

/// The query and the document of each classifier call.
pub type Calls = Arc<Mutex<Vec<(String, Document)>>>;

pub struct FakeModel {
    classify: Classify,
    calls: Calls,
    instructions: Arc<Mutex<Vec<String>>>,
}

impl ClassifierModel for FakeModel {
    fn yes_probability(
        &self,
        instruction: &str,
        query: &str,
        document: &Document,
    ) -> impl Future<Output = Result<f64>> + Send {
        self.calls
            .lock()
            .unwrap()
            .push((query.to_owned(), document.clone()));
        self.instructions
            .lock()
            .unwrap()
            .push(instruction.to_owned());
        future::ready((self.classify)(query, document))
    }
}

/// A guard with a fake classifier, and what that classifier was asked.
pub struct Fake {
    pub guard: Arc<Guard<FakeModel>>,
    pub calls: Calls,
    pub instructions: Arc<Mutex<Vec<String>>>,
}

impl Fake {
    pub fn new(rules: &str, classify: Classify, chunk_bytes: usize, max_bytes: usize) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("rules.yaml");
        fs::write(&path, rules).unwrap();

        let calls = Calls::default();
        let instructions = Arc::new(Mutex::new(Vec::new()));
        let model = FakeModel {
            classify,
            calls: Arc::clone(&calls),
            instructions: Arc::clone(&instructions),
        };
        let rules_store = Arc::new(RulesStore::open(path).unwrap());
        let guard = Arc::new(Guard::new(model, rules_store, chunk_bytes, max_bytes));

        Self {
            guard,
            calls,
            instructions,
        }
    }

    pub fn calls(&self) -> Vec<(String, Document)> {
        self.calls.lock().unwrap().clone()
    }
}
