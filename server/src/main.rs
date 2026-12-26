use std::sync::Arc;
use tokio::{net::TcpListener, sync::RwLock};

mod http;
mod render;
mod state;
mod weather;

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.into())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let message_path =
        std::env::var("MESSAGE_PATH").unwrap_or_else(|_| "data/message.txt".into());
    if let Some(dir) = std::path::Path::new(&message_path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    let config = weather::Config {
        url: env_or("OPEN_METEO_URL", "https://api.open-meteo.com/v1/forecast"),
        latitude: env_or("LATITUDE", "34.05").parse()?,
        longitude: env_or("LONGITUDE", "-118.24").parse()?,
        place: env_or("PLACE_NAME", "Los Angeles, CA"),
    };
    let app = Arc::new(state::App {
        weather: RwLock::new(None),
        timezone: env_or("TIMEZONE", "America/Los_Angeles").parse()?,
        slots: serde_json::from_str(include_str!("../layout.json"))?,
        message: RwLock::new(std::fs::read_to_string(&message_path).unwrap_or_default()),
        message_path,
        device_token: std::env::var("DEVICE_TOKEN").ok().filter(|t| !t.is_empty()),
    });

    let device = TcpListener::bind("0.0.0.0:4000").await?;
    let admin = TcpListener::bind("0.0.0.0:4001").await?;
    tracing::info!("device API on :4000, admin on :4001");

    tokio::spawn(weather::run(app.clone(), config));

    tokio::try_join!(
        axum::serve(device, http::device::routes(app.clone())),
        axum::serve(admin, http::admin::routes(app)),
    )?;
    Ok(())
}
