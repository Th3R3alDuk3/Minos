//! OpenAI wire shapes: only the checked fields; the body is sent on unchanged.

use serde::de::{Error, IgnoredAny};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

/// Only null: legacy function calling gets 422 instead of passing unchecked.
#[derive(Debug, Default)]
pub struct Null;

impl<'de> Deserialize<'de> for Null {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match Option::<IgnoredAny>::deserialize(deserializer)? {
            None => Ok(Self),
            Some(_) => Err(D::Error::custom("legacy function calling is not supported")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Deserialize)]
pub struct ImageUrl {
    // data: URLs only: vLLM would fetch any other URL from inside the network (SSRF).
    #[serde(deserialize_with = "data_url")]
    pub url: String,
}

// Other types (e.g. "input_audio") get 422 instead of passing unchecked.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentPart {
    Text {
        #[serde(default)]
        text: String,
    },
    ImageUrl {
        image_url: ImageUrl,
    },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Content {
    Text(String),
    Parts(Vec<ContentPart>),
}

#[derive(Debug, Default, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolType {
    Function,
}

#[derive(Debug, Deserialize)]
pub struct ToolCall {
    // Other types (e.g. "custom") get 422: their input would pass unchecked.
    #[serde(rename = "type")]
    pub kind: ToolType,
    pub function: FunctionCall,
}

#[derive(Debug, Deserialize)]
pub struct ChatMessage {
    // Other roles (e.g. "developer") get 422 instead of passing unchecked.
    pub role: Role,
    pub content: Option<Content>,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
    // SDKs echo null.
    #[serde(default)]
    pub function_call: Null,
}

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    // Both steer the model like a system prompt and are checked as "system".
    pub tools: Option<Value>,
    pub response_format: Option<Value>,
    #[serde(default)]
    pub functions: Null,
    #[serde(default)]
    pub stream: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct AnswerText {
    pub content: Option<String>,
    // "reasoning" from OpenRouter and vLLM, "reasoning_content" from DeepSeek;
    // OpenRouter's "reasoning_details" repeat "reasoning" and are not read.
    pub reasoning: Option<String>,
    pub reasoning_content: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ResponseMessage {
    #[serde(flatten)]
    pub text: AnswerText,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    #[serde(default)]
    pub choices: Vec<Choice>,
}

#[derive(Debug, Default, Deserialize)]
pub struct FunctionDelta {
    pub name: Option<String>,
    pub arguments: Option<String>,
}

// One part of a streamed tool call; the parts of one call share its index.
#[derive(Debug, Deserialize)]
pub struct ToolCallDelta {
    #[serde(default)]
    pub index: usize,
    #[serde(default)]
    pub function: FunctionDelta,
}

#[derive(Debug, Default, Deserialize)]
pub struct Delta {
    #[serde(flatten)]
    pub text: AnswerText,
    pub tool_calls: Option<Vec<ToolCallDelta>>,
}

#[derive(Debug, Deserialize)]
pub struct ChunkChoice {
    #[serde(default)]
    pub delta: Delta,
}

#[derive(Debug, Deserialize)]
pub struct ChatChunk {
    #[serde(default)]
    pub choices: Vec<ChunkChoice>,
}

// Blocks and Minos' own errors; Open WebUI shows the message.
pub fn error_body(message: &str, kind: &str) -> String {
    json!({"error": {"message": message, "type": kind}}).to_string()
}

fn data_url<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let url = String::deserialize(deserializer)?;
    if url.starts_with("data:") {
        Ok(url)
    } else {
        Err(D::Error::custom("images must be data: URLs"))
    }
}
