//! Load test: simulated Open WebUI users against a local Minos, behind a fake LLM that
//! answers at once, so every delay is Minos' checks.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::Result;
use axum::Json;
use axum::Router;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use clap::Parser;
use futures::future::join_all;
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::time::sleep;

const WORDS: [&str; 33] = [
    "network",
    "data",
    "customer",
    "project",
    "meeting",
    "report",
    "server",
    "answer",
    "question",
    "offer",
    "team",
    "invoice",
    "planning",
    "software",
    "analysis",
    "week",
    "result",
    "process",
    "contract",
    "idea",
    "solution",
    "fast",
    "today",
    "tomorrow",
    "important",
    "simple",
    "exact",
    "please",
    "thanks",
    "still",
    "also",
    "and",
    "the",
];

const SYSTEM: &str = "You are a helpful assistant for employees. Answer concisely.";

// Open WebUI background tasks; each embeds the chat in its own prompt.
const TASKS: [&str; 3] = [
    "### Task:\nSuggest 3-5 relevant follow-up questions.",
    "### Task:\nGenerate 1-3 broad tags categorizing the main themes.",
    "### Task:\nGenerate a concise, 3-5 word title with an emoji.",
];

const REPLY_BYTES: usize = 3000;

#[derive(Parser)]
struct Arguments {
    /// Minos, started with `MINOS_UPSTREAM_HOSTS=127.0.0.1`.
    #[arg(long)]
    url: String,
    #[arg(long, default_value_t = 300)]
    users: usize,
    /// Seconds.
    #[arg(long, default_value_t = 90.0)]
    duration: f64,
    /// Seconds between messages per user.
    #[arg(long, default_value_t = 60.0)]
    interval: f64,
    /// Open WebUI background tasks per message.
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(0..=3))]
    tasks: u8,
    /// The same as `MINOS_WINDOW_BYTES`.
    #[arg(long, default_value_t = 256)]
    window_bytes: usize,
    #[arg(long, default_value_t = 8091)]
    llm_port: u16,
}

#[derive(Default)]
struct Stats {
    latencies: BTreeMap<&'static str, Vec<Duration>>,
    errors: BTreeMap<String, usize>,
}

struct Load {
    http: Client,
    url: String,
    stats: Mutex<Stats>,
    deadline: Instant,
    interval: f64,
    tasks: usize,
    windows: u32,
}

impl Load {
    async fn user(&self, number: usize) {
        let mut history = vec![json!({"role": "system", "content": SYSTEM})];
        sleep(Duration::from_secs_f64(fastrand::f64() * self.interval)).await;
        let mut turn = 0;

        while Instant::now() < self.deadline {
            turn += 1;
            let seed = format!("u{number}t{turn}");

            history
                .push(json!({"role": "user", "content": text(fastrand::usize(60..=400), &seed)}));
            self.message(&history).await;
            history.push(json!({"role": "assistant", "content": text(REPLY_BYTES, &seed)}));

            let mut recent = Vec::new();
            for entry in &history[history.len().saturating_sub(6)..] {
                let content = entry["content"].as_str().unwrap_or_default();
                recent.push(content.chars().take(500).collect::<String>());
            }
            let chat = recent.join("\n");
            for task in &TASKS[..self.tasks] {
                let prompt = format!("{task}\n<chat_history>\n{chat}\n</chat_history>");
                self.task(&prompt).await;
            }

            let pause = Duration::from_secs_f64((0.5 + fastrand::f64()) * self.interval);
            sleep(pause.min(self.deadline.saturating_duration_since(Instant::now()))).await;
        }
    }

    async fn message(&self, history: &[Value]) {
        let body = json!({"model": "fake", "stream": true, "messages": history});
        let started = Instant::now();

        let response = match self.http.post(&self.url).json(&body).send().await {
            Ok(response) => response,
            Err(error) => return self.count_error(format!("request: {error}")),
        };
        // Headers arrive once the prompt passed; the windows follow.
        let headers = Instant::now();
        let code = response.status().as_u16();
        if let Err(error) = response.bytes().await {
            return self.count_error(format!("request: {error}"));
        }

        match code {
            200 => {
                self.record("request", headers - started);
                self.record("window", headers.elapsed() / self.windows);
            }
            403 => self.record("request", headers - started),
            _ => self.count_error(format!("request: HTTP {code}")),
        }
    }

    async fn task(&self, prompt: &str) {
        let body = json!({"model": "fake", "messages": [{"role": "user", "content": prompt}]});
        let started = Instant::now();

        let code = match self.http.post(&self.url).json(&body).send().await {
            Ok(response) => response.status().as_u16(),
            Err(error) => return self.count_error(format!("task: {error}")),
        };

        match code {
            200 | 403 => self.record("task", started.elapsed()),
            _ => self.count_error(format!("task: HTTP {code}")),
        }
    }

    fn record(&self, kind: &'static str, latency: Duration) {
        let mut stats = self.stats.lock().unwrap();
        stats.latencies.entry(kind).or_default().push(latency);
    }

    fn count_error(&self, error: String) {
        *self.stats.lock().unwrap().errors.entry(error).or_default() += 1;
    }

    #[expect(clippy::cast_precision_loss, reason = "counts stay far below 2^52")]
    fn report(&self, elapsed: Duration) {
        let stats = self.stats.lock().unwrap();
        let mut chats = 0;
        for kind in ["request", "task"] {
            chats += stats.latencies.get(kind).map_or(0, Vec::len);
        }
        let seconds = elapsed.as_secs_f64();
        println!(
            "\n{chats} chats in {seconds:.0}s = {:.1}/s",
            chats as f64 / seconds
        );

        for (kind, latencies) in &stats.latencies {
            let mut sorted = latencies.clone();
            sorted.sort();
            let percentile =
                |percent: usize| sorted[(sorted.len() - 1) * percent / 100].as_millis();
            println!(
                "{kind:9} n={:5}  p50={:6}ms  p95={:6}ms  p99={:6}ms  max={:6}ms",
                sorted.len(),
                percentile(50),
                percentile(95),
                percentile(99),
                percentile(100),
            );
        }

        if stats.errors.is_empty() {
            println!("errors: none");
        } else {
            println!("errors: {:?}", stats.errors);
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let arguments = Arguments::parse();

    let listener = TcpListener::bind(("127.0.0.1", arguments.llm_port)).await?;
    let llm = Router::new().route("/v1/chat/completions", post(complete));
    tokio::spawn(async move { axum::serve(listener, llm).await });

    let upstream = format!("http://127.0.0.1:{}/v1", arguments.llm_port);
    let headers = HeaderMap::from_iter([(
        "x-minos-upstream".parse()?,
        HeaderValue::from_str(&upstream)?,
    )]);
    let load = Load {
        http: Client::builder()
            .timeout(Duration::from_secs(60))
            .default_headers(headers)
            .build()?,
        url: format!("{}/v1/chat/completions", arguments.url),
        stats: Mutex::default(),
        deadline: Instant::now() + Duration::from_secs_f64(arguments.duration),
        interval: arguments.interval,
        tasks: usize::from(arguments.tasks),
        windows: u32::try_from(REPLY_BYTES.div_ceil(arguments.window_bytes))?,
    };

    let started = Instant::now();
    join_all((0..arguments.users).map(|number| load.user(number))).await;
    load.report(started.elapsed());

    Ok(())
}

// Words up to the length, after the seed that makes the text unique.
fn text(length: usize, seed: &str) -> String {
    let mut text = seed.to_owned();
    while text.len() < length {
        text.push(' ');
        text.push_str(WORDS[fastrand::usize(..WORDS.len())]);
    }
    text
}

// The fake LLM: a streamed answer of REPLY_BYTES, or a short task result.
async fn complete(Json(body): Json<Value>) -> Response {
    let seed = fastrand::u32(..).to_string();

    if body["stream"] != true {
        let message = json!({"role": "assistant", "content": json!({"seed": seed}).to_string()});
        return Json(json!({"choices": [{"index": 0, "message": message}]})).into_response();
    }

    let reply = text(REPLY_BYTES, &seed);
    let mut events = Vec::new();
    // ASCII only, so byte offsets are character offsets.
    for start in (0..reply.len()).step_by(20) {
        let delta = json!({"content": &reply[start..reply.len().min(start + 20)]});
        events.push(format!(
            "data: {}\n\n",
            json!({"choices": [{"index": 0, "delta": delta}]})
        ));
    }
    events.push("data: [DONE]\n\n".to_owned());

    ([(CONTENT_TYPE, "text/event-stream")], events.concat()).into_response()
}
