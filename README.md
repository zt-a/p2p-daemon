# P2P Daemon Architecture

Архитектура P2P daemon на Rust с libp2p для мультиязычных клиентов.

## Обзор архитектуры

```
┌─────────────────────────────────────────────────┐
│            Client Applications                  │
│  (Python, JS, Java, iOS, Android, etc.)        │
└────────────┬────────────────────────────────────┘
             │ JSON-RPC / gRPC / HTTP API
             │
┌────────────▼────────────────────────────────────┐
│         P2P Daemon (Rust + libp2p)             │
│  ┌──────────────────────────────────────────┐  │
│  │  API Server (HTTP/WebSocket/gRPC)       │  │
│  └──────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────┐  │
│  │  P2P Network Layer (libp2p)             │  │
│  │  - DHT (Kademlia)                       │  │
│  │  - GossipSub (PubSub)                   │  │
│  │  - Request-Response                     │  │
│  │  - mDNS (Local Discovery)               │  │
│  └──────────────────────────────────────────┘  │
└─────────────────────────────────────────────────┘
```

## Основные компоненты

### 1. P2P Daemon (Rust)
- Управление libp2p сетью
- DHT для обнаружения пиров
- PubSub для broadcast сообщений
- Request-Response для прямой коммуникации
- API сервер для клиентов

### 2. Client Libraries
- Легковесные клиенты на разных языках
- Общение с daemon через API

## Возможности

- ✅ Peer discovery (DHT, mDNS)
- ✅ Direct messaging (request-response)
- ✅ Broadcast messaging (GossipSub)
- ✅ File sharing
- ✅ NAT traversal (relay, hole punching)
- ✅ Мультиязычная поддержка клиентов

## Структура проекта

```
p2p_daemon/
├── src/
│   ├── main.rs              # Entry point
│   ├── daemon/              # P2P daemon logic
│   │   ├── mod.rs
│   │   ├── network.rs       # libp2p setup
│   │   ├── behaviour.rs     # Network behaviours
│   │   └── events.rs        # Event handling
│   ├── api/                 # API server
│   │   ├── mod.rs
│   │   ├── http.rs          # HTTP/WebSocket API
│   │   └── types.rs         # API types
│   └── config.rs            # Configuration
├── clients/                 # Client examples
│   ├── python/
│   ├── javascript/
│   └── java/
└── Cargo.toml
```
