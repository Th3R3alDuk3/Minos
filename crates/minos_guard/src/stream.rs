//! Streamed answers: checked window by window, tool calls held to the end.

use std::collections::BTreeMap;
use std::io;
use std::sync::Arc;

use anyhow::Result;
use async_stream::try_stream;
use futures::{Stream, StreamExt, TryStreamExt};
use tokio_util::codec::{FramedRead, LinesCodec};
use tokio_util::io::StreamReader;

use crate::checkables::{answer_text, from_answer};
use crate::guard::{ClassifierModel, Guard};
use crate::openai::{ChatChunk, FunctionCall, error_body};
use crate::rules::Phase;

/// SSE event that ends a blocked stream: the 200 is already sent.
pub fn blocked_event(message: &str) -> String {
    format!("data: {}\n\n", error_body(message, "guardrail_blocked"))
}

/// The streamed answer, passed on window by window once the guard let it through.
pub fn checked_stream<M: ClassifierModel>(
    response: reqwest::Response,
    guard: Arc<Guard<M>>,
    window_bytes: usize,
) -> impl Stream<Item = Result<String>> {
    try_stream! {
        let body = StreamReader::new(response.bytes_stream().map_err(io::Error::other));
        let mut lines = FramedRead::new(body, LinesCodec::new());

        // Events not passed on yet, their text, and the text checked last.
        let mut held = String::new();
        let mut window = String::new();
        let mut previous = String::new();
        let mut calls: BTreeMap<usize, FunctionCall> = BTreeMap::new();

        while let Some(line) = lines.next().await {
            let line = line?;

            // Comments are keep-alives without data: passed on at once.
            if line.starts_with(':') {
                yield format!("{line}\n\n");
                continue;
            }

            // Blank lines only end events; each data line is passed on as one event.
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();

            if data != "[DONE]" {
                // Invalid JSON ends the stream: fail closed.
                let chunk: ChatChunk = serde_json::from_str(data)?;
                for choice in &chunk.choices {
                    window.push_str(&answer_text(&choice.delta.text));

                    // Tool calls arrive in parts: the name first, then the arguments.
                    for part in choice.delta.tool_calls.iter().flatten() {
                        let call = calls.entry(part.index).or_default();
                        call.name.push_str(part.function.name.as_deref().unwrap_or_default());
                        call.arguments.push_str(part.function.arguments.as_deref().unwrap_or_default());
                    }
                }
            }

            held.push_str(&line);
            held.push_str("\n\n");

            // Tool calls wait for the end: the client runs them as soon as it has them.
            if !calls.is_empty() || window.len() < window_bytes {
                continue;
            }

            if let Some(message) = check(&guard, &previous, &window, &calls).await? {
                yield blocked_event(&message);
                return;
            }

            yield std::mem::take(&mut held);
            previous = std::mem::take(&mut window);
        }

        // End of the stream: the last text and all tool calls.
        if let Some(message) = check(&guard, &previous, &window, &calls).await? {
            yield blocked_event(&message);
            return;
        }

        yield held;
    }
}

async fn check<M: ClassifierModel>(
    guard: &Guard<M>,
    previous: &str,
    window: &str,
    calls: &BTreeMap<usize, FunctionCall>,
) -> Result<Option<String>> {
    if window.is_empty() && calls.is_empty() {
        return Ok(None);
    }

    // The window before as context: a sentence or a keyword may span both.
    let checkables = from_answer(&format!("{previous}{window}"), calls.values());
    guard.evaluate(Phase::Response, &checkables).await
}
