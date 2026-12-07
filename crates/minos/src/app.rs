//! The endpoint and its error responses.

use std::sync::Arc;

use anyhow::Result;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use futures::TryStreamExt;
use minos_guard::checkables::{from_chat_request, from_chat_response};
use minos_guard::guard::Guard;
use minos_guard::openai::{ChatRequest, ChatResponse, error_body};
use minos_guard::rules::{Phase, RulesStore};
use minos_guard::shieldstral::Shieldstral;
use minos_guard::stream::checked_stream;
use tracing::error;

use crate::settings::Settings;
use crate::upstream::{UPSTREAM_HEADER, Upstream};

// As much as agentgateway buffers: images arrive inline.
const MAX_BODY_BYTES: usize = 32 * 1024 * 1024;

pub struct App {
    guard: Arc<Guard<Shieldstral>>,
    upstream: Upstream,
    window_bytes: usize,
}

impl App {
    pub fn new(settings: &Settings, rules_store: Arc<RulesStore>) -> Result<Self> {
        let shieldstral = Shieldstral::new(
            settings.shieldstral_url.clone(),
            settings.shieldstral_model.clone(),
            settings.max_concurrency,
        )?;
        let guard = Guard::new(
            shieldstral,
            rules_store,
            settings.chunk_bytes,
            settings.max_bytes,
        );
        let upstream = Upstream::new(settings.upstream_hosts.clone())?;

        Ok(Self {
            guard: Arc::new(guard),
            upstream,
            window_bytes: settings.window_bytes,
        })
    }
}

enum Failure {
    /// The LLM API could not be reached or broke off.
    Upstream(reqwest::Error),
    /// Shieldstral down or another error: fail closed.
    Internal(anyhow::Error),
}

impl From<reqwest::Error> for Failure {
    fn from(failure: reqwest::Error) -> Self {
        Self::Upstream(failure)
    }
}

impl From<anyhow::Error> for Failure {
    fn from(failure: anyhow::Error) -> Self {
        Self::Internal(failure)
    }
}

impl From<serde_json::Error> for Failure {
    fn from(failure: serde_json::Error) -> Self {
        Self::Internal(failure.into())
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        match self {
            Self::Upstream(failure) => {
                let message = format!("LLM API unreachable: {:#}", anyhow::Error::from(failure));
                error(StatusCode::BAD_GATEWAY, &message, "upstream_error")
            }
            Self::Internal(failure) => {
                error!("{failure:#}");
                let message = "Minos could not check the chat, so it is blocked.";
                error(StatusCode::INTERNAL_SERVER_ERROR, message, "server_error")
            }
        }
    }
}

pub fn router(app: Arc<App>) -> Router {
    Router::new()
        .route("/v1/chat/completions", post(chat_completions))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(app)
}

async fn chat_completions(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, Failure> {
    // Invalid chats, and fields Minos could not check (openai.rs), get 422.
    let chat = match parse(&body) {
        Ok(chat) => chat,
        Err(problem) => {
            return Ok(error(
                StatusCode::UNPROCESSABLE_ENTITY,
                &problem,
                "invalid_request_error",
            ));
        }
    };

    let Some(url) = app.upstream.url(&headers) else {
        let message = format!("{UPSTREAM_HEADER} is missing or names a host that is not allowed");
        return Ok(error(
            StatusCode::BAD_REQUEST,
            &message,
            "invalid_request_error",
        ));
    };

    if let Some(message) = app
        .guard
        .evaluate(Phase::Request, &from_chat_request(&chat))
        .await?
    {
        return Ok(error(StatusCode::FORBIDDEN, &message, "guardrail_blocked"));
    }

    let response = app.upstream.send(&url, body, &headers).await?;

    // Errors go back as they are; they hold no answer to check.
    if response.status() != StatusCode::OK {
        let status = response.status();
        let content_type = response.headers().get(CONTENT_TYPE).cloned();
        let mut passed = (status, Body::from(response.bytes().await?)).into_response();
        if let Some(content_type) = content_type {
            passed.headers_mut().insert(CONTENT_TYPE, content_type);
        }
        return Ok(passed);
    }

    if chat.stream {
        let events = checked_stream(response, Arc::clone(&app.guard), app.window_bytes)
            .inspect_err(|failure| error!("Stream ended: {failure:#}"));
        return Ok((
            [(CONTENT_TYPE, "text/event-stream")],
            Body::from_stream(events),
        )
            .into_response());
    }

    let content = response.bytes().await?;
    let answer: ChatResponse = serde_json::from_slice(&content)?;
    if let Some(message) = app
        .guard
        .evaluate(Phase::Response, &from_chat_response(&answer))
        .await?
    {
        return Ok(error(StatusCode::FORBIDDEN, &message, "guardrail_blocked"));
    }

    Ok(([(CONTENT_TYPE, "application/json")], content).into_response())
}

// The chat, or where and why it is invalid.
fn parse(body: &[u8]) -> Result<ChatRequest, String> {
    let mut deserializer = serde_json::Deserializer::from_slice(body);
    let chat = serde_path_to_error::deserialize(&mut deserializer)
        .map_err(|problem| problem.to_string())?;
    deserializer.end().map_err(|problem| problem.to_string())?;
    Ok(chat)
}

fn error(status: StatusCode, message: &str, kind: &str) -> Response {
    (
        status,
        [(CONTENT_TYPE, "application/json")],
        error_body(message, kind),
    )
        .into_response()
}
