# Детальная архитектура P2P Daemon

## Обзор компонентов

### 1. P2P Network Layer (libp2p)

Основной слой, отвечающий за P2P коммуникацию. Включает следующие протоколы:

#### Kademlia DHT (Distributed Hash Table)
- **Назначение**: Обнаружение пиров и распределенное хранилище ключ-значение
- **Функции**:
  - Peer discovery через DHT routing
  - Хранение и поиск данных в сети
  - Bootstrap для подключения к сети

#### GossipSub (Publish-Subscribe)
- **Назначение**: Broadcast сообщений группам подписчиков
- **Функции**:
  - Создание топиков
  - Подписка/отписка от топиков
  - Публикация сообщений всем подписчикам
  - Защита от спама через message validation

#### Request-Response
- **Назначение**: Прямая коммуникация между двумя пирами
- **Функции**:
  - Отправка запросов конкретному пиру
  - Получение ответов
  - Timeout handling

#### mDNS (Multicast DNS)
- **Назначение**: Локальное обнаружение пиров
- **Функции**:
  - Автоматическое обнаружение пиров в локальной сети
  - Без необходимости в bootstrap nodes

#### Identify Protocol
- **Назначение**: Обмен информацией о пирах
- **Функции**:
  - Получение информации о протоколах, которые поддерживает пир
  - Обмен listen addresses

#### Relay & DCUTR
- **Назначение**: NAT traversal
- **Функции**:
  - Relay для обхода NAT
  - DCUtR (Direct Connection Upgrade through Relay) для upgrade relay соединений

### 2. API Server Layer

HTTP/WebSocket сервер для взаимодействия с клиентами.

#### HTTP API
- RESTful JSON API
- Синхронные запросы (request-response)
- CORS enabled для браузерных клиентов

#### WebSocket
- Двунаправленная коммуникация
- Асинхронные события в реальном времени
- Автоматическая переподключение (реализуется на клиенте)

### 3. Client Libraries

Легковесные клиенты на разных языках программирования.

#### Функции клиентов:
- HTTP запросы к API
- WebSocket подключение для событий
- Удобный API wrapper
- Автоматическая (де)сериализация данных

## Потоки данных

### 1. Отправка прямого сообщения

```
Client → HTTP POST /api (SendMessage)
    ↓
API Server → NetworkCommand::SendMessage
    ↓
P2P Network → Request-Response protocol
    ↓
Target Peer
```

### 2. Публикация в топик

```
Client → HTTP POST /api (Publish)
    ↓
API Server → NetworkCommand::PublishMessage
    ↓
P2P Network → GossipSub publish
    ↓
All Subscribers (via GossipSub mesh)
```

### 3. Получение событий

```
P2P Network → NetworkEvent
    ↓
Event Broadcast → All API Server listeners
    ↓
WebSocket → Connected Clients
```

## Схема коммуникации

```
┌─────────────────────────────────────────────────────────────┐
│                        Client Layer                          │
│  ┌─────────┐  ┌──────────┐  ┌──────┐  ┌─────────┐          │
│  │ Python  │  │JavaScript│  │ Java │  │   iOS   │  ...     │
│  └────┬────┘  └─────┬────┘  └───┬──┘  └────┬────┘          │
└───────┼────────────┼───────────┼──────────┼────────────────┘
        │ HTTP/WS    │           │          │
        └────────────┴───────────┴──────────┘
                     │
        ┌────────────▼────────────┐
        │   API Server (Rust)     │
        │  - HTTP Handler         │
        │  - WebSocket Handler    │
        │  - Event Broadcaster    │
        └────────────┬────────────┘
                     │ mpsc channels
        ┌────────────▼────────────┐
        │  P2P Network (libp2p)   │
        │  - Kademlia DHT         │
        │  - GossipSub            │
        │  - Request-Response     │
        │  - mDNS                 │
        │  - Relay                │
        └────────────┬────────────┘
                     │
        ┌────────────▼────────────┐
        │    P2P Network Mesh     │
        │  (Other P2P Daemons)    │
        └─────────────────────────┘
```

## Concurrency Model

### Tokio Async Runtime
- Все операции асинхронные
- Non-blocking I/O
- Efficient task scheduling

### Каналы для коммуникации

```rust
// Команды от API к Network
mpsc::UnboundedSender<NetworkCommand>

// События от Network к API
mpsc::UnboundedSender<NetworkEvent>

// Broadcast событий к WebSocket клиентам
broadcast::Sender<NetworkEvent>
```

## Протоколы безопасности

### Transport Security
- **Noise Protocol**: Шифрование транспорта
- **TLS 1.3**: Опционально для WebSocket

### Message Authentication
- **GossipSub**: Подписанные сообщения
- **Peer ID verification**: Все сообщения верифицируются

## Масштабируемость

### Horizontal Scaling
- Множество daemon инстансов могут работать параллельно
- DHT автоматически распределяет нагрузку
- GossipSub mesh адаптируется к размеру сети

### Performance Optimizations
- Zero-copy где возможно
- Efficient serialization (CBOR для внутренних протоколов)
- Connection pooling в libp2p

## Ограничения и Trade-offs

### Текущие ограничения:
1. **Message Size**: Рекомендуется < 1MB для GossipSub
2. **Peer Discovery**: Требует bootstrap nodes или mDNS
3. **NAT Traversal**: Не гарантирован в 100% случаев

### Возможные улучшения:
1. **Persistence**: Добавить хранилище для истории сообщений
2. **Authentication**: OAuth/JWT для API
3. **Rate Limiting**: Защита от спама
4. **Monitoring**: Metrics и health checks
5. **gRPC Support**: Для более эффективной коммуникации

## Примеры сценариев использования

### 1. Децентрализованный чат

```
Users → Python/JS Clients → P2P Daemon
                               ↓
                          GossipSub Topic: "chat:room1"
                               ↓
                          All Subscribers receive messages
```

### 2. Распределенное хранилище файлов

```
Client uploads file → P2P Daemon
                        ↓
                   DHT stores metadata
                        ↓
                   File chunks via Request-Response
                        ↓
                   Multiple peers store chunks
```

### 3. IoT Network

```
IoT Devices → Lightweight clients → P2P Daemon
                                        ↓
                                   mDNS discovery
                                        ↓
                                   Direct P2P communication
```

## Deployment Options

### 1. Standalone Daemon
```
User machine → P2P Daemon (localhost:5001)
                    ↓
              P2P Network
```

### 2. Shared Daemon
```
Multiple apps → Shared P2P Daemon (localhost:5001)
                         ↓
                   Single P2P identity
```

### 3. Remote Daemon
```
Client (mobile/web) → HTTP/WS → Remote P2P Daemon
                                      ↓
                                P2P Network
```

## Мониторинг и отладка

### Логирование
```bash
RUST_LOG=p2p_daemon=debug,libp2p=info cargo run
```

### Метрики (будущее)
- Количество подключенных пиров
- Throughput сообщений
- Latency
- Memory usage

### Отладочные эндпоинты
```
GET /debug/peers       - Список пиров
GET /debug/topics      - Активные топики
GET /debug/stats       - Статистика
```
