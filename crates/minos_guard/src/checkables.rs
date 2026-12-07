//! The parts of a chat a rule can check, built from requests and answers.

use std::sync::LazyLock;

use regex::{Captures, Regex};
use serde::Deserialize;
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

use crate::openai::{
    AnswerText, ChatMessage, ChatRequest, ChatResponse, Content, ContentPart, FunctionCall, Role,
};

// Invisible tag characters spell ASCII that models read (ASCII smuggling).
static TAG_RUN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\u{E0020}-\u{E007E}]+").expect("valid pattern"));

// Invisible format characters: soft hyphen, zero-width space, bidi controls.
static FORMAT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{Cf}+").expect("valid pattern"));

/// Parts of a chat a rule can check (rule "targets").
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    System,
    Prompt,
    Image,
    ToolCall,
    ToolResult,
    Response,
}

/// What Shieldstral judges: a text or an image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Document {
    Text(String),
    /// A `data:` URL.
    Image(String),
}

impl Document {
    fn is_empty(&self) -> bool {
        matches!(self, Self::Text(text) if text.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkable {
    pub target: Target,
    pub document: Document,
    /// Only new checkables reach the classifier; keywords check all.
    pub new: bool,
    /// Oldest first; read by rules with context.
    pub earlier_prompts: Vec<String>,
}

impl Checkable {
    pub fn text(target: Target, text: String, new: bool) -> Self {
        Self {
            target,
            document: Document::Text(text),
            new,
            earlier_prompts: Vec::new(),
        }
    }
}

/// Request check: every part of the chat; only new parts reach the classifier.
pub fn from_chat_request(request: &ChatRequest) -> Vec<Checkable> {
    let messages = &request.messages;
    let texts: Vec<String> = messages.iter().map(message_text).collect();

    // New: everything after the last answer. The last message always is: a blocked turn gets
    // no answer, so it stays new. A turn with tool calls is not an answer.
    let last_answer = messages[..messages.len().saturating_sub(1)]
        .iter()
        .zip(&texts)
        .rposition(|(message, text)| {
            message.role == Role::Assistant && message.tool_calls.is_empty() && !text.is_empty()
        });
    let first_new = last_answer.map_or(0, |index| index + 1);

    // Tools and response format steer the model like a system prompt.
    let mut steering = Vec::new();
    for value in [&request.tools, &request.response_format]
        .into_iter()
        .flatten()
    {
        strings(value, &mut steering);
    }
    let mut checkables = vec![Checkable::text(
        Target::System,
        clean(&steering.join("\n")),
        true,
    )];
    let mut earlier_prompts = Vec::new();

    for (index, (message, text)) in messages.iter().zip(texts).enumerate() {
        let new = index >= first_new;

        match message.role {
            // Can change any time; vLLM prefix caching keeps repeats cheap.
            Role::System => checkables.push(Checkable::text(Target::System, text, true)),
            Role::User => {
                let mut prompt = Checkable::text(Target::Prompt, text.clone(), new);
                // Only new prompts reach the classifier, so only they need the earlier ones.
                if new {
                    prompt.earlier_prompts.clone_from(&earlier_prompts);
                }
                checkables.push(prompt);

                // Only the classifier reads images, and only new ones.
                if new && let Some(Content::Parts(parts)) = &message.content {
                    for part in parts {
                        if let ContentPart::ImageUrl { image_url } = part {
                            checkables.push(Checkable {
                                target: Target::Image,
                                document: Document::Image(image_url.url.clone()),
                                new,
                                earlier_prompts: Vec::new(),
                            });
                        }
                    }
                }

                if !text.is_empty() {
                    earlier_prompts.push(text);
                }
            }
            Role::Tool => checkables.push(Checkable::text(Target::ToolResult, text, new)),
            Role::Assistant => {
                let calls = message
                    .tool_calls
                    .iter()
                    .map(|tool_call| &tool_call.function);
                checkables.push(Checkable::text(
                    Target::ToolCall,
                    tool_call_text(calls),
                    new,
                ));
                checkables.push(Checkable::text(Target::Response, text, new));
            }
        }
    }

    checkables.retain(|checkable| !checkable.document.is_empty());
    checkables
}

pub fn from_chat_response(response: &ChatResponse) -> Vec<Checkable> {
    let mut texts = Vec::new();
    let mut calls = Vec::new();

    for choice in &response.choices {
        texts.push(answer_text(&choice.message.text));
        for tool_call in &choice.message.tool_calls {
            calls.push(&tool_call.function);
        }
    }

    // One answer per line: a keyword at the end of one cannot glue onto the next.
    from_answer(&texts.join("\n"), calls)
}

pub fn from_answer<'a>(
    text: &str,
    calls: impl IntoIterator<Item = &'a FunctionCall>,
) -> Vec<Checkable> {
    let mut checkables = vec![
        Checkable::text(Target::Response, clean(text), true),
        Checkable::text(Target::ToolCall, tool_call_text(calls), true),
    ];
    checkables.retain(|checkable| !checkable.document.is_empty());
    checkables
}

/// Answer text as clients show it: reasoning first, then content.
pub fn answer_text(answer: &AnswerText) -> String {
    let reasoning = [&answer.reasoning, &answer.reasoning_content]
        .into_iter()
        .flatten()
        .find(|text| !text.is_empty());

    let mut parts = Vec::new();
    if let Some(reasoning) = reasoning {
        parts.push(reasoning.as_str());
    }
    if let Some(content) = &answer.content
        && !content.is_empty()
    {
        parts.push(content);
    }
    parts.join("\n")
}

fn message_text(message: &ChatMessage) -> String {
    match &message.content {
        Some(Content::Text(text)) => clean(text),
        Some(Content::Parts(parts)) => {
            let mut texts = Vec::new();
            for part in parts {
                if let ContentPart::Text { text } = part {
                    texts.push(text.trim());
                }
            }
            clean(&texts.join("\n"))
        }
        None => String::new(),
    }
}

fn clean(text: &str) -> String {
    // NFKC folds fullwidth letters; tags are Cf too, so they are decoded first.
    let text: String = text.nfkc().collect();

    // A tag run becomes its ASCII, with spaces around so it cannot glue onto a keyword.
    let text = TAG_RUN.replace_all(&text, |run: &Captures| {
        let ascii: String = run[0]
            .chars()
            .filter_map(|tag| char::from_u32(u32::from(tag) - 0xE0000))
            .collect();
        format!(" {ascii} ")
    });

    FORMAT.replace_all(&text, "").trim().to_owned()
}

// Keys and strings of a JSON value; JSON escapes ("T") would hide keywords.
fn strings(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) => found.push(text.clone()),
        Value::Object(object) => {
            for (key, item) in object {
                found.push(key.clone());
                strings(item, found);
            }
        }
        Value::Array(items) => {
            for item in items {
                strings(item, found);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

fn tool_call_text<'a>(calls: impl IntoIterator<Item = &'a FunctionCall>) -> String {
    let mut lines = Vec::new();

    for call in calls {
        lines.push(call.name.clone());
        match serde_json::from_str(&call.arguments) {
            Ok(arguments) => strings(&arguments, &mut lines),
            // Not JSON: checked as sent.
            Err(_) => lines.push(call.arguments.clone()),
        }
    }

    clean(&lines.join("\n"))
}
