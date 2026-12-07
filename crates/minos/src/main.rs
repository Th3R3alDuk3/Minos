use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use minos::app::{App, router};
use minos::settings::Settings;
use minos_guard::rules::RulesStore;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    let settings = Settings::parse();
    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();

    // Invalid rules stop the start.
    let rules_store = Arc::new(RulesStore::open(settings.rules_file.clone())?);
    let _watcher = rules_store.watch()?;
    let app = App::new(&settings, rules_store)?;

    // Ctrl+C or docker stop: running chats finish first.
    let mut terminate = signal(SignalKind::terminate())?;
    let shutdown = async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = terminate.recv() => {}
        }
    };

    let listener = TcpListener::bind(settings.address).await?;
    info!("Listening on {}", settings.address);
    axum::serve(listener, router(Arc::new(app)))
        .with_graceful_shutdown(shutdown)
        .await?;

    Ok(())
}
