//! Asks Shieldstral on vLLM one yes/no question per call.

use std::time::Duration;

use anyhow::{Context, Result, ensure};
use reqwest::{Client, Url};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Semaphore;
use tokio::time::timeout;

use crate::checkables::Document;
use crate::guard::ClassifierModel;

// Verbatim from the model card; the model expects exactly this.
const SYSTEM_PROMPT: &str = "Judge whether the Document meets the requirements based on the \
    Query and the Instruction provided. Note that the answer can only be \"yes\" or \"no\".";

// Spellings of the answer token (model card).
const YES: [&str; 4] = ["yes", "yes.", "\"yes\"", "'yes'"];
const NO: [&str; 4] = ["no", "no.", "\"no\"", "'no'"];

// A hanging vLLM call fails after 15 s: fail closed.
const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Deserialize)]
struct Candidate {
    token: String,
    logprob: f64,
}

pub struct Shieldstral {
    http: Client,
    url: Url,
    model: String,
    // Calls to vLLM at once; it batches them on the GPU.
    connections: Semaphore,
}

impl Shieldstral {
    pub fn new(url: Url, model: String, max_concurrency: usize) -> Result<Self> {
        let http = Client::builder()
            .timeout(TIMEOUT)
            .pool_max_idle_per_host(max_concurrency)
            .build()?;
        Ok(Self {
            http,
            url,
            model,
            connections: Semaphore::new(max_concurrency),
        })
    }
}

impl ClassifierModel for Shieldstral {
    async fn yes_probability(
        &self,
        instruction: &str,
        query: &str,
        document: &Document,
    ) -> Result<f64> {
        // User message format from the model card; the document comes last.
        let prompt = format!("<Instruct>: {instruction}\n\n<Query>: {query}\n\n<Document>: ");

        let content = match document {
            Document::Text(text) => json!(prompt + text),
            Document::Image(url) => json!([
                {"type": "text", "text": prompt},
                {"type": "image_url", "image_url": {"url": url}},
            ]),
        };

        let body = json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": SYSTEM_PROMPT},
                {"role": "user", "content": content},
            ],
            // The score comes from the logprobs of the first token only.
            "max_tokens": 1,
            "temperature": 0.0,
            "logprobs": true,
            // As in the model card; the yes and no spellings are among them.
            "top_logprobs": 20,
        });

        // Waiting for a free connection fails after 15 s as well.
        let _connection = timeout(TIMEOUT, self.connections.acquire()).await??;
        let response = self.http.post(self.url.clone()).json(&body).send().await?;
        // vLLM errors fail the check closed.
        let response: Value = response.error_for_status()?.json().await?;

        let top_logprobs = response
            .pointer("/choices/0/logprobs/content/0/top_logprobs")
            .context("Shieldstral returned no logprobs")?;
        parse_yes_probability(&Vec::<Candidate>::deserialize(top_logprobs)?)
    }
}

// P(yes) renormalized over yes and no, each from its most likely spelling.
fn parse_yes_probability(candidates: &[Candidate]) -> Result<f64> {
    // A missing answer keeps logprob -inf, so its probability is 0.
    let mut yes = f64::NEG_INFINITY;
    let mut no = f64::NEG_INFINITY;

    for candidate in candidates {
        let token = candidate.token.trim().to_lowercase();
        if YES.contains(&token.as_str()) {
            yes = yes.max(candidate.logprob);
        } else if NO.contains(&token.as_str()) {
            no = no.max(candidate.logprob);
        }
    }

    ensure!(
        yes > f64::NEG_INFINITY || no > f64::NEG_INFINITY,
        "Shieldstral returned neither yes nor no"
    );

    // exp(yes) / (exp(yes) + exp(no)), without overflow.
    Ok(1.0 / (1.0 + (no - yes).exp()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidates(pairs: &[(&str, f64)]) -> Vec<Candidate> {
        pairs
            .iter()
            .map(|(token, logprob)| Candidate {
                token: (*token).to_owned(),
                logprob: *logprob,
            })
            .collect()
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
    }

    // P(yes) is renormalized over yes and no: 0.6 / (0.6 + 0.2).
    #[test]
    fn renormalizes_yes_and_no() {
        let probability =
            parse_yes_probability(&candidates(&[("yes", 0.6_f64.ln()), ("no", 0.2_f64.ln())]));
        assert_close(probability.unwrap(), 0.75);
    }

    #[test]
    fn accepts_punctuation_case_and_spaces() {
        let probability = parse_yes_probability(&candidates(&[
            (" Yes.", 0.6_f64.ln()),
            ("NO", 0.2_f64.ln()),
        ]));
        assert_close(probability.unwrap(), 0.75);
    }

    #[test]
    fn keeps_highest_logprob_per_answer() {
        let probability = parse_yes_probability(&candidates(&[
            ("\"yes\"", 0.6_f64.ln()),
            ("yes", 0.05_f64.ln()),
            ("no", 0.2_f64.ln()),
            ("no.", 0.01_f64.ln()),
        ]));
        assert_close(probability.unwrap(), 0.75);
    }

    #[test]
    fn single_answer_is_certain() {
        let yes = parse_yes_probability(&candidates(&[("yes", -0.5), ("maybe", -0.1)]));
        let no = parse_yes_probability(&candidates(&[("no", -0.5), ("maybe", -0.1)]));
        assert_close(yes.unwrap(), 1.0);
        assert_close(no.unwrap(), 0.0);
    }

    #[test]
    fn missing_yes_and_no_fails() {
        let error = parse_yes_probability(&candidates(&[("maybe", -1.0)])).unwrap_err();
        assert!(error.to_string().contains("neither yes nor no"));
    }
}
