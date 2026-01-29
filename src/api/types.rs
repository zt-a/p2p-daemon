use serde::{Deserialize, Serialize};

/// API Request типы
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "method", content = "params")]
pub enum ApiRequest {
    /// Отправить сообщение пиру
    SendMessage {
        peer_id: String,
        data: String, // base64 encoded
    },
    
    /// Опубликовать в топик
    Publish {
        topic: String,
        data: String, // base64 encoded
    },
    
    /// Подписаться на топик
    Subscribe {
        topic: String,
    },
    
    /// Отписаться от топика
    Unsubscribe {
        topic: String,
    },
    
    /// Получить список пиров
    GetPeers,
    
    /// Получить информацию о себе
    GetSelfInfo,
}

/// API Response типы
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ApiResponse {
    Success {
        message: String,
    },
    
    PeerList {
        peers: Vec<PeerInfo>,
    },
    
    SelfInfo {
        peer_id: String,
        addresses: Vec<String>,
    },
    
    Error {
        error: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub peer_id: String,
}

/// WebSocket события для клиентов
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event")]
pub enum WsEvent {
    MessageReceived {
        peer_id: String,
        data: String, // base64 encoded
        timestamp: u64,
    },
    
    TopicMessage {
        topic: String,
        peer_id: String,
        data: String, // base64 encoded
        timestamp: u64,
    },
    
    PeerDiscovered {
        peer_id: String,
        addresses: Vec<String>,
    },
    
    PeerDisconnected {
        peer_id: String,
    },
}

impl ApiResponse {
    pub fn success(message: impl Into<String>) -> Self {
        Self::Success {
            message: message.into(),
        }
    }

    pub fn error(error: impl Into<String>) -> Self {
        Self::Error {
            error: error.into(),
        }
    }
}
