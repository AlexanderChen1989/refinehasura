use axum::{routing::get, Router};
use reqwest::Client;
use serde::Deserialize;
use std::fs::File;
use std::io::BufReader;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// Declare the modules we created
mod handler;
mod model;
mod transformer;

// Configuration structure that maps to our config.yaml
#[derive(Debug, Deserialize)]
struct Config {
    upstream_url: String,
    intercept_paths: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing for logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 1. Load configuration from config.yaml
    let config_file = File::open("config.yaml")?;
    let reader = BufReader::new(config_file);
    let config: Config = serde_yaml::from_reader(reader)?;

    tracing::info!("Configuration loaded: {:?}", config);

    // 2. Create a shared HTTP client and application state
    let http_client = Client::builder().timeout(Duration::from_secs(30)).build()?;

    let app_state = Arc::new(handler::AppState {
        http_client,
        upstream_url: Arc::new(config.upstream_url),
    });

    // 3. Create the axum router
    let mut app = Router::new();

    // For each path in the config, create a route to our handler
    for path in config.intercept_paths {
        tracing::info!("Registering route: GET {}", path);
        app = app.route(&path, get(handler::proxy_handler));
    }

    let app = app.with_state(app_state).layer(TraceLayer::new_for_http());

    // 4. Run the server
    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("listening on {}", addr);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
