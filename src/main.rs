mod config;
mod handler;

use std::{net::SocketAddr, sync::Arc};

use anyhow::Result;
use axum::{Router, routing::post};
use axum_server::tls_rustls::RustlsConfig;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let config = config::load_config()?;

    let rustls_config = RustlsConfig::from_pem_file(&config.cert_path, &config.key_path).await?;

    let app = Router::new()
        .route("/", post(handler::handler))
        .with_state(Arc::new(handler::AppState::new(&config)));

    axum_server::bind_rustls(
        SocketAddr::new(config.proxy_ip, config.proxy_port),
        rustls_config,
    )
    .serve(app.into_make_service())
    .await?;

    Ok(())
}
