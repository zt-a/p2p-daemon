use libp2p::{
    gossipsub, identify, kad, mdns, ping, /* relay, */ request_response,
    swarm::NetworkBehaviour,
    StreamProtocol,
};
use serde::{Deserialize, Serialize};



/// Основной протокол для request-response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct P2PRequest {
    pub request_id: String,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct P2PResponse {
    pub request_id: String,
    pub payload: Vec<u8>,
}

/// Network behaviour объединяющий все протоколы
#[derive(NetworkBehaviour)]
pub struct P2PBehaviour {
    /// Kademlia DHT для peer discovery
    pub kademlia: kad::Behaviour<kad::store::MemoryStore>,
    
    /// GossipSub для pub/sub messaging
    pub gossipsub: gossipsub::Behaviour,
    
    /// Request-Response для direct messaging
    pub request_response: request_response::cbor::Behaviour<P2PRequest, P2PResponse>,
    
    /// mDNS для local peer discovery
    pub mdns: mdns::tokio::Behaviour,
    
    /// Identify protocol
    pub identify: identify::Behaviour,
    
    /// Ping для keep-alive
    pub ping: ping::Behaviour,
    
    // Relay для NAT traversal
    // pub relay: relay::client::Behaviour,

}

impl P2PBehaviour {
    #[allow(dead_code, unused)]
    pub fn new(
        local_peer_id: libp2p::PeerId,
        local_key: &libp2p::identity::Keypair,
    ) -> anyhow::Result<Self> {
        // Kademlia setup
        let store = kad::store::MemoryStore::new(local_peer_id);
        let kademlia = kad::Behaviour::new(local_peer_id, store);

        // GossipSub setup
        let gossipsub_config = gossipsub::ConfigBuilder::default()
            .heartbeat_interval(std::time::Duration::from_secs(1))
            .validation_mode(gossipsub::ValidationMode::Strict)
            .build()
            .map_err(|e| anyhow::anyhow!("GossipSub config error: {}", e))?;

        let gossipsub = gossipsub::Behaviour::new(
            gossipsub::MessageAuthenticity::Signed(local_key.clone()),
            gossipsub_config,
        )
        .map_err(|e| anyhow::anyhow!("GossipSub error: {}", e))?;

        // Request-Response setup
        let request_response = request_response::cbor::Behaviour::new(
            [(
                StreamProtocol::new("/p2p-daemon/req-resp/1.0.0"),
                request_response::ProtocolSupport::Full,
            )],
            request_response::Config::default(),
        );

        // mDNS setup
        let mdns = mdns::tokio::Behaviour::new(
            mdns::Config::default(),
            local_peer_id,
        )?;

        // Identify setup
        let identify = identify::Behaviour::new(identify::Config::new(
            "/p2p-daemon/1.0.0".to_string(),
            local_key.public(),
        ));

        // Ping setup
        let ping = ping::Behaviour::new(ping::Config::new());

        // Relay client setup (без параметров в 0.54)
        // let (_, relay_behaviour) = relay::client::new(local_peer_id);

        Ok(Self {
            kademlia,
            gossipsub,
            request_response,
            mdns,
            identify,
            ping,
            // relay: relay_behaviour,
        })
    }
}
