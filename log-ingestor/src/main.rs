use log_ingestor::{config::Config, ingest, query, storage, writer};
use tokio::net::TcpListener;
use tracing::info;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let config = Config::from_env();
    let (sender, receiver) = tokio::sync::mpsc::channel(config.queue_size);
    let pool = storage::init_db(&config.sqlite_path).await?;
    let writer_handle = tokio::spawn(writer::run_writer(
        receiver,
        pool,
        config.batch_size,
        config.flush_interval,
    ));

    let app = ingest::router(sender.clone()).merge(query::router(pool));
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    let server = axum::serve(listener, app).with_graceful_shutdown(shutdown_signal());
    server.await?;

    drop(sender);
    if let Err(err) = writer_handle.await {
        tracing::error!(error = %err, "writer task failed");
    }
    info!("shutdown complete");
    Ok(())
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::error!(error = %err, "failed to install ctrl-c handler");
        return;
    }
    tracing::info!("shutdown signal received");
}
