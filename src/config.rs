use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub network: NetworkConfig,
    pub api: ApiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    /// TCP listen port
    pub listen_port: u16,
    
    /// Bootstrap peers (multiaddrs)
    pub bootstrap_peers: Vec<String>,
    
    /// Enable mDNS for local peer discovery
    pub enable_mdns: bool,
    
    /// Enable relay
    pub enable_relay: bool,

    /// Relay peers
    pub relay_peers: Vec<String>,
    
    /// Data directory
    pub data_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    /// API server listen address
    pub listen_addr: String,
    
    /// API server port
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            network: NetworkConfig {
                listen_port: 0, // Random port
                bootstrap_peers: vec![],
                enable_mdns: true,
                enable_relay: true,
                relay_peers: vec![
                    "/dnsaddr/relay.libp2p.io/p2p/QmSoLueR4xBeUbY9WZ9xGUUxunbKWcrNFTDAadQJmocnWm".to_string()
                ],
                data_dir: PathBuf::from("./p2p_data"),
            },
            api: ApiConfig {
                listen_addr: "127.0.0.1".to_string(),
                port: 5001,
            },
        }
    }
}

#[allow(unused, dead_code)]
impl Config {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn save(&self, path: &str) -> anyhow::Result<()> {
        let content = toml::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}
