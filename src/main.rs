mod api;
mod config;
mod daemon;

use anyhow::Result;
use config::Config;
use daemon::P2PNetwork;
use tokio::sync::mpsc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use std::env;

#[tokio::main]
async fn main() -> Result<()> {
    // Инициализация логирования
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "p2p_daemon=debug,libp2p=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting P2P Daemon...");

    // -----------------------------
    // 1. Определяем путь к конфигу
    // -----------------------------
    let args: Vec<String> = env::args().collect();
    let config_path = if let Some(pos) = args.iter().position(|x| x == "--config") {
        args.get(pos + 1).map(|s| s.as_str()).unwrap_or("config.toml")
    } else {
        "config.toml"
    };

    // -----------------------------
    // 2. Загружаем конфигурацию
    // -----------------------------
    let config = match Config::from_file(config_path) {
        Ok(cfg) => {
            tracing::info!("Loaded config from {}", config_path);
            cfg
        }
        Err(e) => {
            tracing::warn!("Failed to load config from {}: {}. Using default.", config_path, e);
            Config::default()
        }
    };

    // -----------------------------
    // 3. Каналы для взаимодействия
    // -----------------------------
    let (network_cmd_tx, network_cmd_rx) = mpsc::unbounded_channel();
    let (network_event_tx, network_event_rx) = mpsc::unbounded_channel();

    // -----------------------------
    // 4. Создаем API сервер
    // -----------------------------
    let api_server = api::ApiServer::new(network_cmd_tx.clone(), network_event_rx);

    // -----------------------------
    // 5. Создаем P2P сеть
    // -----------------------------
    let network = P2PNetwork::new(config.clone(), network_cmd_rx, network_event_tx)?;

    // -----------------------------
    // 6. Запуск обоих компонентов
    // -----------------------------
    let api_addr = format!("{}:{}", config.api.listen_addr, config.api.port);

    tokio::select! {
        result = network.run() => {
            tracing::error!("P2P network stopped: {:?}", result);
        }
        result = api_server.run(&api_addr) => {
            tracing::error!("API server stopped: {:?}", result);
        }
    }

    Ok(())
}
