//! The OpenAI-compatible LLM API behind Minos, named by the gateway per request.

use std::time::Duration;

use anyhow::Result;
use axum::http::HeaderMap;
use bytes::Bytes;
use reqwest::{Client, Response, Url};

/// Header in which the gateway names the LLM API, e.g. <https://openrouter.ai/api/v1>.
pub const UPSTREAM_HEADER: &str = "x-minos-upstream";

// Not sent on: hop-by-hop headers, headers reqwest sets itself, and Minos' own header.
const DROPPED_HEADERS: [&str; 9] = [
    "connection",
    "keep-alive",
    "te",
    "transfer-encoding",
    "upgrade",
    "host",
    "content-length",
    "accept-encoding",
    UPSTREAM_HEADER,
];

pub struct Upstream {
    http: Client,
    hosts: Vec<String>,
}

impl Upstream {
    pub fn new(hosts: Vec<String>) -> Result<Self> {
        // No total timeout: models may think for minutes, and answers stream.
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(300))
            .build()?;
        Ok(Self { http, hosts })
    }

    /// Base URL from the header, or None unless it is HTTP(S) to an allowed host.
    pub fn url(&self, headers: &HeaderMap) -> Option<String> {
        let url = headers.get(UPSTREAM_HEADER)?.to_str().ok()?;
        let parsed = Url::parse(url).ok()?;

        // Without the allowlist, Minos would carry the client's API key to any host.
        let is_web = matches!(parsed.scheme(), "http" | "https");
        let is_allowed = parsed
            .host_str()
            .is_some_and(|host| self.hosts.iter().any(|allowed| allowed == host));

        (is_web && is_allowed).then(|| url.trim_end_matches('/').to_owned())
    }

    /// The chat sent on unchanged, with the client's headers (API key included).
    pub async fn send(
        &self,
        url: &str,
        body: Bytes,
        headers: &HeaderMap,
    ) -> reqwest::Result<Response> {
        let mut forwarded = HeaderMap::new();
        for (name, value) in headers {
            if !DROPPED_HEADERS.contains(&name.as_str()) {
                forwarded.append(name, value.clone());
            }
        }

        let url = format!("{url}/chat/completions");
        self.http
            .post(url)
            .headers(forwarded)
            .body(body)
            .send()
            .await
    }
}
