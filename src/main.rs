use tokio::net::TcpListener;
use tracing::info;

mod config;
mod errors;
mod handlers;
mod models;
mod state;
mod routes;

use crate::config::Config;
use crate::state::AppState;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let config = Config::new();

    let state = AppState::new(config.clone());

    let app =   

    Ok(())
}
