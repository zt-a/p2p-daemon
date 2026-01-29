use crate::api::types::{ApiRequest, ApiResponse, WsEvent};
use crate::daemon::{NetworkCommand, NetworkEvent};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use libp2p::PeerId;
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc, RwLock};
use tower_http::cors::CorsLayer;
use tracing::{debug, info};
use futures_util::{SinkExt, StreamExt};

pub struct ApiServer {
    network_tx: mpsc::UnboundedSender<NetworkCommand>,
    event_broadcast: broadcast::Sender<NetworkEvent>,
    clients: Arc<RwLock<Vec<mpsc::UnboundedSender<WsEvent>>>>,
}

impl ApiServer {
    pub fn new(
        network_tx: mpsc::UnboundedSender<NetworkCommand>,
        mut network_rx: mpsc::UnboundedReceiver<NetworkEvent>,
    ) -> Self {
        let (event_broadcast, _) = broadcast::channel(100);
        let clients: Arc<RwLock<Vec<mpsc::UnboundedSender<WsEvent>>>> = Arc::new(RwLock::new(Vec::new()));

        // Слушаем события из сети и рассылаем их клиентам
        let broadcast_tx = event_broadcast.clone();
        let clients_clone = clients.clone();
        tokio::spawn(async move {
            while let Some(event) = network_rx.recv().await {
                // Отправляем в broadcast канал
                let _ = broadcast_tx.send(event.clone());

                // Конвертируем событие в WsEvent и отправляем всем WebSocket клиентам
                if let Some(ws_event) = network_event_to_ws(event) {
                    let clients = clients_clone.read().await;
                    for client in clients.iter() {
                        let _ = client.send(ws_event.clone());
                    }
                }
            }
        });

        Self {
            network_tx,
            event_broadcast,
            clients,
        }
    }

    pub async fn run(self, addr: &str) -> anyhow::Result<()> {
        let state = Arc::new(self);

        let app = Router::new()
            .route("/", get(root_handler))
            .route("/api", post(api_handler))
            .route("/ws", get(ws_handler))
            .layer(CorsLayer::permissive())
            .with_state(state);

        let listener = tokio::net::TcpListener::bind(addr).await?;
        info!("API server listening on http://{}", addr);

        axum::serve(listener, app).await?;

        Ok(())
    }
}

async fn root_handler() -> impl IntoResponse {
    Json(serde_json::json!({
        "service": "P2P Daemon API",
        "version": "0.1.0",
        "endpoints": {
            "http_api": "/api",
            "websocket": "/ws"
        }
    }))
}

async fn api_handler(
    State(server): State<Arc<ApiServer>>,
    Json(request): Json<ApiRequest>,
) -> Result<Json<ApiResponse>, AppError> {
    debug!("Received API request: {:?}", request);

    match request {
        ApiRequest::SendMessage { peer_id, data } => {
            let peer_id = peer_id.parse::<PeerId>()
                .map_err(|e| AppError(format!("Invalid peer ID: {}", e)))?;
            
            let data = base64_decode(&data)?;

            server
                .network_tx
                .send(NetworkCommand::SendMessage { peer_id, data })
                .map_err(|e| AppError(format!("Failed to send command: {}", e)))?;

            Ok(Json(ApiResponse::success("Message sent")))
        }

        ApiRequest::Publish { topic, data } => {
            let data = base64_decode(&data)?;

            server
                .network_tx
                .send(NetworkCommand::PublishMessage { topic, data })
                .map_err(|e| AppError(format!("Failed to send command: {}", e)))?;

            Ok(Json(ApiResponse::success("Message published")))
        }

        ApiRequest::Subscribe { topic } => {
            server
                .network_tx
                .send(NetworkCommand::SubscribeTopic { topic })
                .map_err(|e| AppError(format!("Failed to send command: {}", e)))?;

            Ok(Json(ApiResponse::success("Subscribed to topic")))
        }

        ApiRequest::Unsubscribe { topic } => {
            server
                .network_tx
                .send(NetworkCommand::UnsubscribeTopic { topic })
                .map_err(|e| AppError(format!("Failed to send command: {}", e)))?;

            Ok(Json(ApiResponse::success("Unsubscribed from topic")))
        }

        ApiRequest::GetPeers => {
            // Отправляем команду и ждем ответа через broadcast
            server
                .network_tx
                .send(NetworkCommand::GetPeers)
                .map_err(|e| AppError(format!("Failed to send command: {}", e)))?;

            let mut rx = server.event_broadcast.subscribe();
            
            // Ждем ответ
            match tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while let Ok(event) = rx.recv().await {
                    if let NetworkEvent::PeerList { peers } = event {
                        return Ok(peers);
                    }
                }
                Err(AppError("No response".to_string()))
            })
            .await
            {
                Ok(Ok(peers)) => {
                    let peer_list = peers
                        .into_iter()
                        .map(|p| crate::api::types::PeerInfo {
                            peer_id: p.to_string(),
                        })
                        .collect();

                    Ok(Json(ApiResponse::PeerList { peers: peer_list }))
                }
                _ => Err(AppError("Timeout waiting for peer list".to_string())),
            }
        }

        ApiRequest::GetSelfInfo => {
            server
                .network_tx
                .send(NetworkCommand::GetSelfInfo)
                .map_err(|e| AppError(format!("Failed to send command: {}", e)))?;

            let mut rx = server.event_broadcast.subscribe();

            match tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while let Ok(event) = rx.recv().await {
                    if let NetworkEvent::SelfInfo { peer_id, addresses } = event {
                        return Ok((peer_id, addresses));
                    }
                }
                Err(AppError("No response".to_string()))
            })
            .await
            {
                Ok(Ok((peer_id, addresses))) => {
                    let addresses: Vec<String> = addresses.iter().map(|a| a.to_string()).collect();
                    Ok(Json(ApiResponse::SelfInfo {
                        peer_id: peer_id.to_string(),
                        addresses,
                    }))
                }
                _ => Err(AppError("Timeout waiting for self info".to_string())),
            }
        }
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(server): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_websocket(socket, server))
}

async fn handle_websocket(socket: WebSocket, server: Arc<ApiServer>) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<WsEvent>();

    // Добавляем клиента в список
    server.clients.write().await.push(tx);

    // Отправляем события клиенту
    let send_task = tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            if let Ok(json) = serde_json::to_string(&event) {
                if sender.send(Message::Text(json)).await.is_err() {
                    break;
                }
            }
        }
    });

    // Получаем сообщения от клиента (если нужно)
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    debug!("Received WS message: {}", text);
                    // Здесь можно обрабатывать команды от клиента
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }

    info!("WebSocket connection closed");
}

fn network_event_to_ws(event: NetworkEvent) -> Option<WsEvent> {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    match event {
        NetworkEvent::MessageReceived { peer_id, data } => Some(WsEvent::MessageReceived {
            peer_id: peer_id.to_string(),
            data: base64_encode(&data),
            timestamp,
        }),

        NetworkEvent::TopicMessage {
            topic,
            peer_id,
            data,
        } => Some(WsEvent::TopicMessage {
            topic,
            peer_id: peer_id.to_string(),
            data: base64_encode(&data),
            timestamp,
        }),

        NetworkEvent::PeerDiscovered { peer_id, addresses } => Some(WsEvent::PeerDiscovered {
            peer_id: peer_id.to_string(),
            addresses: addresses.iter().map(|a| a.to_string()).collect(),
        }),

        NetworkEvent::PeerDisconnected { peer_id } => Some(WsEvent::PeerDisconnected {
            peer_id: peer_id.to_string(),
        }),

        _ => None,
    }
}

fn base64_encode(data: &[u8]) -> String {
    use base64::{engine::general_purpose, Engine};
    general_purpose::STANDARD.encode(data)
}

fn base64_decode(data: &str) -> Result<Vec<u8>, AppError> {
    use base64::{engine::general_purpose, Engine};
    general_purpose::STANDARD
        .decode(data)
        .map_err(|e| AppError(format!("Base64 decode error: {}", e)))
}

// Error handling
struct AppError(String);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = Json(ApiResponse::error(self.0));
        (StatusCode::BAD_REQUEST, body).into_response()
    }
}
