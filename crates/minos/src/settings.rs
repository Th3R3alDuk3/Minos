use std::net::SocketAddr;
use std::path::PathBuf;

use clap::Parser;
use clap::builder::RangedU64ValueParser;
use reqwest::Url;

/// Guardrail proxy for OpenAI-compatible LLM chats. Every setting is also a MINOS_*
/// environment variable.
#[derive(Debug, Parser)]
#[command(version)]
pub struct Settings {
    /// Address to listen on.
    #[arg(long, env = "MINOS_ADDRESS", default_value = "127.0.0.1:8080")]
    pub address: SocketAddr,

    /// Shieldstral endpoint on vLLM.
    #[arg(
        long,
        env = "MINOS_SHIELDSTRAL_URL",
        default_value = "http://shieldstral:8000/v1/chat/completions"
    )]
    pub shieldstral_url: Url,

    /// The name vLLM serves the model under: --served-model-name, by default the model.
    #[arg(
        long,
        env = "MINOS_SHIELDSTRAL_MODEL",
        default_value = "mistralai/Shieldstral-1.0-3B"
    )]
    pub shieldstral_model: String,

    /// Rules, relative to the working directory; reloaded on save.
    #[arg(long, env = "MINOS_RULES_FILE", default_value = "config/rules.yaml")]
    pub rules_file: PathBuf,

    /// Hosts the gateway may name in the x-minos-upstream header, comma-separated.
    #[arg(long, env = "MINOS_UPSTREAM_HOSTS", value_delimiter = ',')]
    pub upstream_hosts: Vec<String>,

    /// Answer text per check: smaller streams more smoothly, larger costs fewer calls.
    #[arg(long, env = "MINOS_WINDOW_BYTES", default_value_t = 256, value_parser = at_least(1))]
    pub window_bytes: usize,

    /// Chunk size for long texts; must fit vLLM --max-model-len in tokens.
    #[arg(long, env = "MINOS_CHUNK_BYTES", default_value_t = 24000, value_parser = at_least(1000))]
    pub chunk_bytes: usize,

    /// Classifier input per check, summed over rules; more is blocked as "Too long".
    #[arg(long, env = "MINOS_MAX_BYTES", default_value_t = 450_000, value_parser = at_least(1))]
    pub max_bytes: usize,

    /// Calls to vLLM at once; it batches them on the GPU.
    #[arg(long, env = "MINOS_MAX_CONCURRENCY", default_value_t = 64, value_parser = at_least(1))]
    pub max_concurrency: usize,
}

fn at_least(minimum: u64) -> RangedU64ValueParser<usize> {
    RangedU64ValueParser::new().range(minimum..)
}
