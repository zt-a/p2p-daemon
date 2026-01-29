use crate::config::Config;
use crate::daemon::behaviour::{P2PBehaviour, P2PBehaviourEvent, P2PRequest, P2PResponse};
use anyhow::Result;
use futures::StreamExt;
use libp2p::{
    core::upgrade,
    gossipsub::IdentTopic,
    identity::Keypair,
    multiaddr::Protocol,
    noise, request_response, swarm::SwarmEvent, tcp, yamux, Multiaddr, PeerId, Swarm, Transport,
};
use std::collections::HashMap;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{debug, info};

/// Команды для управления P2P сетью
#[derive(Debug, Clone)]
pub enum NetworkCommand {
    /// Отправить прямое сообщение пиру
    SendMessage {
        peer_id: PeerId,
        data: Vec<u8>,
    },
    
    /// Опубликовать сообщение в топик
    PublishMessage {
        topic: String,
        data: Vec<u8>,
    },
    
    /// Подписаться на топик
    SubscribeTopic {
        topic: String,
    },
    
    /// Отписаться от топика
    UnsubscribeTopic {
        topic: String,
    },
    
    /// Получить список подключенных пиров
    GetPeers,
    
    /// Получить информацию о себе
    GetSelfInfo,
}

/// События из P2P сети
#[derive(Debug, Clone)]
pub enum NetworkEvent {
    /// Получено прямое сообщение
    MessageReceived {
        peer_id: PeerId,
        data: Vec<u8>,
    },
    
    /// Получено сообщение из топика
    TopicMessage {
        topic: String,
        peer_id: PeerId,
        data: Vec<u8>,
    },
    
    /// Новый пир обнаружен
    PeerDiscovered {
        peer_id: PeerId,
        addresses: Vec<Multiaddr>,
    },
    
    /// Пир отключился
    PeerDisconnected {
        peer_id: PeerId,
    },
    
    /// Список пиров
    PeerList {
        peers: Vec<PeerId>,
    },
    
    /// Информация о себе
    SelfInfo {
        peer_id: PeerId,
        addresses: Vec<Multiaddr>,
    },
}

pub struct P2PNetwork {
    swarm: Swarm<P2PBehaviour>,
    command_rx: mpsc::UnboundedReceiver<NetworkCommand>,
    event_tx: mpsc::UnboundedSender<NetworkEvent>,
    pending_requests: HashMap<request_response::OutboundRequestId, PeerId>,
}

impl P2PNetwork {
    pub fn new(
        config: Config,
        command_rx: mpsc::UnboundedReceiver<NetworkCommand>,
        event_tx: mpsc::UnboundedSender<NetworkEvent>,
    ) -> Result<Self> {
        // Генерируем ключи и PeerId
        let local_key = Keypair::generate_ed25519();
        let local_peer_id = PeerId::from(local_key.public());

        info!("Local peer ID: {}", local_peer_id);

        // Создаем Behaviour с Relay
        let behaviour = P2PBehaviour::new(local_peer_id, &local_key)?;

        // Transport — только TCP + Noise + Yamux
        let transport = tcp::tokio::Transport::default()
            .upgrade(upgrade::Version::V1Lazy)
            .authenticate(noise::Config::new(&local_key)?)
            .multiplex(yamux::Config::default())
            .boxed();

        // Swarm
        let mut swarm = Swarm::new(
            transport,
            behaviour,
            local_peer_id,
            libp2p::swarm::Config::with_tokio_executor()
                .with_idle_connection_timeout(Duration::from_secs(60)),
        );

        // Слушаем на TCP
        let listen_addr = format!("/ip4/0.0.0.0/tcp/{}", config.network.listen_port)
            .parse::<Multiaddr>()?;
        swarm.listen_on(listen_addr)?;

        // Добавляем bootstrap peers в Kademlia
        for peer_addr in &config.network.bootstrap_peers {
            if let Ok(addr) = peer_addr.parse::<Multiaddr>() {
                if let Some(Protocol::P2p(peer_id)) = addr.iter().last() {
                    swarm.behaviour_mut().kademlia.add_address(&peer_id, addr.clone());
                    info!("Added bootstrap peer: {}", peer_id);
                }
            }
        }

        // Запускаем bootstrap, если есть peers
        if !config.network.bootstrap_peers.is_empty() {
            swarm.behaviour_mut().kademlia.bootstrap()?;
        } else {
            info!("No bootstrap peers, starting standalone");
        }

        Ok(Self {
            swarm,
            command_rx,
            event_tx,
            pending_requests: HashMap::new(),
        })
    }


    pub async fn run(mut self) -> Result<()> {
        info!("P2P network started");

        loop {
            tokio::select! {
                // Получение команд из внешнего канала
                Some(cmd) = self.command_rx.recv() => {
                    self.handle_command(cmd).await?;
                }

                // События от Swarm
                event = self.swarm.select_next_some() => {
                    match event {
                        SwarmEvent::Behaviour(behaviour_event) => {
                            match behaviour_event {
                                // Kademlia
                                P2PBehaviourEvent::Kademlia(kad_event) => {
                                    debug!("Kademlia event: {:?}", kad_event);
                                }

                                // GossipSub
                                P2PBehaviourEvent::Gossipsub(gossipsub_event) => {
                                    if let libp2p::gossipsub::Event::Message { propagation_source, message, .. } = gossipsub_event {
                                        let _ = self.event_tx.send(NetworkEvent::TopicMessage {
                                            topic: message.topic.to_string(),
                                            peer_id: propagation_source,
                                            data: message.data,
                                        });
                                    }
                                }

                                // Request-Response
                                P2PBehaviourEvent::RequestResponse(rr_event) => {
                                    match rr_event {
                                        request_response::Event::Message { peer, message } => {
                                            match message {
                                                request_response::Message::Request { request, channel, .. } => {
                                                    // Событие пришедшего запроса
                                                    let _ = self.event_tx.send(NetworkEvent::MessageReceived {
                                                        peer_id: peer,
                                                        data: request.payload.clone(),
                                                    });

                                                    // Ответ пустым payload
                                                    let response = P2PResponse {
                                                        request_id: request.request_id,
                                                        payload: vec![],
                                                    };
                                                    let _ = self.swarm.behaviour_mut().request_response.send_response(channel, response);
                                                }
                                                request_response::Message::Response { .. } => {
                                                    debug!("Received response from peer: {}", peer);
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                }

                                // mDNS
                                P2PBehaviourEvent::Mdns(mdns_event) => {
                                    match mdns_event {
                                        libp2p::mdns::Event::Discovered(list) => {
                                            for (peer_id, addr) in list {
                                                self.swarm.behaviour_mut().kademlia.add_address(&peer_id, addr.clone());
                                                let _ = self.event_tx.send(NetworkEvent::PeerDiscovered {
                                                    peer_id,
                                                    addresses: vec![addr],
                                                });
                                            }
                                        }
                                        libp2p::mdns::Event::Expired(list) => {
                                            for (peer_id, _) in list {
                                                debug!("mDNS peer expired: {}", peer_id);
                                            }
                                        }
                                    }
                                }

                                // Identify
                                P2PBehaviourEvent::Identify(identify_event) => {
                                    if let libp2p::identify::Event::Received { peer_id, info, .. } = identify_event {
                                        for addr in info.listen_addrs {
                                            self.swarm.behaviour_mut().kademlia.add_address(&peer_id, addr);
                                        }
                                    }
                                }

                                // Ping
                                P2PBehaviourEvent::Ping(_) => {}

                                // Relay
                                // P2PBehaviourEvent::Relay(relay_event) => {
                                //     debug!("Relay event: {:?}", relay_event);
                                // }
                            }
                        }

                        SwarmEvent::NewListenAddr { address, .. } => {
                            info!("Listening on: {}", address);
                        }

                        SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                            info!("Connected to peer: {}", peer_id);
                        }

                        SwarmEvent::ConnectionClosed { peer_id, .. } => {
                            info!("Disconnected from peer: {}", peer_id);
                            let _ = self.event_tx.send(NetworkEvent::PeerDisconnected { peer_id });
                        }

                        _ => {}
                    }
                }
            }
        }
    }


    async fn handle_command(&mut self, cmd: NetworkCommand) -> Result<()> {
        match cmd {
            NetworkCommand::SendMessage { peer_id, data } => {
                let request = P2PRequest {
                    request_id: uuid::Uuid::new_v4().to_string(),
                    payload: data,
                };
                
                let request_id = self.swarm
                    .behaviour_mut()
                    .request_response
                    .send_request(&peer_id, request);
                
                self.pending_requests.insert(request_id, peer_id);
                debug!("Sent message to peer: {}", peer_id);
            }

            NetworkCommand::PublishMessage { topic, data } => {
                let topic_ident = IdentTopic::new(topic.clone());
                let topic_hash = topic_ident.hash();  // Получаем TopicHash
                
                // Проверяем количество подписчиков
                let mesh_peers = self.swarm
                    .behaviour()
                    .gossipsub
                    .mesh_peers(&topic_hash)  // Теперь передаём TopicHash
                    .count();
                
                match self.swarm.behaviour_mut().gossipsub.publish(topic_ident, data) {
                    Ok(msg_id) => {
                        debug!("Published message to topic '{}' (msg_id: {:?}, {} mesh peers)", 
                            topic, msg_id, mesh_peers);
                    }
                    Err(libp2p::gossipsub::PublishError::InsufficientPeers) => {
                        // Это не критично - просто нет других подписчиков
                        debug!("Published to topic '{}' with no subscribers (local only)", topic);
                    }
                    Err(e) => {
                        return Err(anyhow::anyhow!("Failed to publish to topic '{}': {}", topic, e));
                    }
                }
            }

            NetworkCommand::SubscribeTopic { topic } => {
                let topic = IdentTopic::new(topic);
                self.swarm
                    .behaviour_mut()
                    .gossipsub
                    .subscribe(&topic)?;
                info!("Subscribed to topic: {}", topic);
            }

            NetworkCommand::UnsubscribeTopic { topic } => {
                let topic = IdentTopic::new(topic);
                self.swarm
                    .behaviour_mut()
                    .gossipsub
                    .unsubscribe(&topic)?;
                info!("Unsubscribed from topic: {}", topic);
            }

            NetworkCommand::GetPeers => {
                let peers: Vec<PeerId> = self.swarm.connected_peers().cloned().collect();
                let _ = self.event_tx.send(NetworkEvent::PeerList { peers });
            }

            NetworkCommand::GetSelfInfo => {
                let peer_id = *self.swarm.local_peer_id();
                let addresses: Vec<Multiaddr> = self.swarm.listeners().cloned().collect();
                let _ = self.event_tx.send(NetworkEvent::SelfInfo {
                    peer_id,
                    addresses,
                });
            }
        }

        Ok(())
    }

    #[allow(dead_code, unused)]
    async fn handle_swarm_event(&mut self, event: SwarmEvent<P2PBehaviourEvent>) -> Result<()> {
        match event {
            SwarmEvent::Behaviour(behaviour_event) => {
                match behaviour_event {
                    // Kademlia events
                    P2PBehaviourEvent::Kademlia(kad_event) => {
                        debug!("Kademlia event: {:?}", kad_event);
                    }

                    // GossipSub events
                    P2PBehaviourEvent::Gossipsub(gossipsub_event) => {
                        if let libp2p::gossipsub::Event::Message {
                            propagation_source: peer_id,
                            message,
                            ..
                        } = gossipsub_event
                        {
                            let _ = self.event_tx.send(NetworkEvent::TopicMessage {
                                topic: message.topic.to_string(),
                                peer_id,
                                data: message.data,
                            });
                        }
                    }

                    // Request-Response events
                    P2PBehaviourEvent::RequestResponse(rr_event) => {
                        match rr_event {
                            request_response::Event::Message { peer, message } => {
                                match message {
                                    request_response::Message::Request {
                                        request, channel, ..
                                    } => {
                                        // Отправляем событие о полученном сообщении
                                        let _ = self.event_tx.send(NetworkEvent::MessageReceived {
                                            peer_id: peer,
                                            data: request.payload.clone(),
                                        });

                                        // Отправляем ответ
                                        let response = P2PResponse {
                                            request_id: request.request_id,
                                            payload: vec![],
                                        };
                                        let _ = self.swarm
                                            .behaviour_mut()
                                            .request_response
                                            .send_response(channel, response);
                                    }
                                    request_response::Message::Response { .. } => {
                                        debug!("Received response from peer: {}", peer);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }

                    // mDNS events
                    P2PBehaviourEvent::Mdns(mdns_event) => {
                        match mdns_event {
                            libp2p::mdns::Event::Discovered(list) => {
                                for (peer_id, addr) in list {
                                    self.swarm.behaviour_mut().kademlia.add_address(&peer_id, addr.clone());
                                    let _ = self.event_tx.send(NetworkEvent::PeerDiscovered {
                                        peer_id,
                                        addresses: vec![addr],
                                    });
                                }
                            }
                            libp2p::mdns::Event::Expired(list) => {
                                for (peer_id, _) in list {
                                    debug!("mDNS peer expired: {}", peer_id);
                                }
                            }
                        }
                    }

                    // Identify events
                    P2PBehaviourEvent::Identify(identify_event) => {
                        if let libp2p::identify::Event::Received { peer_id, info, .. } = identify_event {
                            for addr in info.listen_addrs {
                                self.swarm.behaviour_mut().kademlia.add_address(&peer_id, addr);
                            }
                        }
                    }

                    // Ping events
                    P2PBehaviourEvent::Ping(_) => {
                        // Ping events can be ignored or logged
                    }

                    // Relay events
                    // P2PBehaviourEvent::Relay(_) => {
                        // Relay events can be ignored or logged
                    // }
                }
            }

            SwarmEvent::NewListenAddr { address, .. } => {
                info!("Listening on: {}", address);
            }

            SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                info!("Connected to peer: {}", peer_id);
            }

            SwarmEvent::ConnectionClosed { peer_id, .. } => {
                info!("Disconnected from peer: {}", peer_id);
                let _ = self.event_tx.send(NetworkEvent::PeerDisconnected { peer_id });
            }

            _ => {}
        }

        Ok(())
    }
}
