# P2P Daemon - Универсальный P2P бэкенд

> Rust-based P2P daemon с libp2p для мультиязычных клиентов

## 🎯 Что это?

P2P Daemon - это универсальный сетевой бэкенд, который предоставляет P2P функциональность через простой HTTP/WebSocket API. Написан на Rust с использованием libp2p для максимальной производительности и надежности.

### Ключевые возможности

✅ **Универсальный API** - HTTP REST + WebSocket для любого языка  
✅ **Peer Discovery** - DHT, mDNS, bootstrap nodes  
✅ **Direct Messaging** - Прямая коммуникация между пирами  
✅ **Pub/Sub** - GossipSub для broadcast сообщений  
✅ **NAT Traversal** - Relay и hole punching  
✅ **Готовые клиенты** - Python, JavaScript, Java, Swift  

## 🚀 Быстрый старт

### 1. Установка и запуск daemon

```bash
# Клонирование репозитория
git clone <your-repo>
cd p2p_daemon_project

# Сборка
cargo build --release

# Запуск
cargo run --release
```

Daemon запустится на `http://127.0.0.1:5001`

### 2. Использование клиента

#### Python
```python
from p2p_client import P2PClient

client = P2PClient()
await client.connect_websocket()
await client.subscribe("chat")
await client.publish("chat", b"Hello!")
```

#### JavaScript
```javascript
const P2PClient = require('./p2p_client');

const client = new P2PClient();
await client.connectWebSocket();
await client.subscribe('chat');
await client.publish('chat', 'Hello!');
```

#### Java
```java
P2PClient client = new P2PClient();
client.connectWebSocket();
client.subscribe("chat");
client.publish("chat", "Hello!".getBytes());
```

#### Swift
```swift
let client = P2PClient()
client.connectWebSocket()
client.subscribe(topic: "chat") { _ in }
client.publish(topic: "chat", data: "Hello!".data(using: .utf8)!)
```

## 📚 Документация

- [README.md](README.md) - Обзор проекта и архитектура
- [USAGE.md](USAGE.md) - Полное руководство по использованию
- [ARCHITECTURE.md](ARCHITECTURE.md) - Детальная архитектура системы

## 🏗️ Структура проекта

```
p2p_daemon_project/
├── src/                    # Rust daemon код
│   ├── main.rs
│   ├── config.rs
│   ├── daemon/            # P2P network layer
│   └── api/               # HTTP/WebSocket API
├── clients/               # Клиентские библиотеки
│   ├── python/
│   ├── javascript/
│   ├── java/
│   └── swift/
├── Cargo.toml
└── config.example.toml
```

## 🔧 Конфигурация

Создайте `config.toml`:

```toml
[network]
listen_port = 0
bootstrap_peers = []
enable_mdns = true
enable_relay = true

[api]
listen_addr = "127.0.0.1"
port = 5001
```

## 📡 API Overview

### HTTP Endpoints

- `POST /api` - Основной API endpoint
- `GET /ws` - WebSocket подключение

### Методы

- `SendMessage` - Отправить прямое сообщение
- `Publish` - Опубликовать в топик
- `Subscribe` - Подписаться на топик
- `Unsubscribe` - Отписаться от топика
- `GetPeers` - Получить список пиров
- `GetSelfInfo` - Информация о себе

### WebSocket Events

- `MessageReceived` - Получено сообщение
- `TopicMessage` - Сообщение из топика
- `PeerDiscovered` - Обнаружен пир
- `PeerDisconnected` - Пир отключился

## 🎯 Сценарии использования

### Децентрализованный чат
```python
# Подписываемся на комнату
await client.subscribe("chat:room1")

# Отправляем сообщение
await client.publish("chat:room1", b"Hello everyone!")

# Получаем сообщения через WebSocket
client.on_topic_message(lambda e: print(e['data']))
```

### Обмен файлами P2P
```python
# Отправляем файл конкретному пиру
with open("document.pdf", "rb") as f:
    await client.send_message(peer_id, f.read())

# Получаем файлы
client.on_message(lambda e: save_file(e['data']))
```

### IoT сеть
```python
# Устройства автоматически находят друг друга через mDNS
await client.connect_websocket()

# Публикуем данные сенсоров
await client.publish("sensors:temperature", b"25.5")
```

## 🔒 Безопасность

- ✅ Noise Protocol для шифрования транспорта
- ✅ Подписанные сообщения в GossipSub
- ✅ Peer ID verification
- ✅ CORS настраивается для API

## 📊 Производительность

- **Latency**: < 50ms для прямых сообщений в локальной сети
- **Throughput**: Зависит от сети, оптимизировано для zero-copy
- **Connections**: Поддержка тысяч одновременных пиров
- **Memory**: Эффективное использование памяти благодаря Rust

## 🛠️ Разработка

### Требования

- Rust 1.70+
- libp2p

### Сборка из исходников

```bash
cargo build --release
```

### Запуск тестов

```bash
cargo test
```

### Логирование

```bash
# Детальные логи
RUST_LOG=p2p_daemon=debug cargo run

# Только ошибки
RUST_LOG=error cargo run
```

## 🔮 Roadmap

- [ ] gRPC API поддержка
- [ ] Persistent storage для сообщений
- [ ] Authentication (OAuth/JWT)
- [ ] Rate limiting
- [ ] Metrics и monitoring
- [ ] WebRTC data channels
- [ ] File chunking для больших файлов
- [ ] DHT-based distributed storage
- [ ] Bridge с другими P2P сетями

## 📝 Лицензия

MIT License - используйте как хотите!

## 🤝 Contributing

Pull requests приветствуются! Для крупных изменений сначала откройте issue.

## 💬 Поддержка

- 📧 Email: [your-email]
- 💬 Discord: [your-discord]
- 🐛 Issues: GitHub Issues

## 🙏 Благодарности

- [libp2p](https://libp2p.io/) - За отличную P2P библиотеку
- [Rust](https://www.rust-lang.org/) - За безопасность и производительность
- [Tokio](https://tokio.rs/) - За async runtime

## 📖 Дополнительные ресурсы

- [libp2p Specs](https://github.com/libp2p/specs)
- [GossipSub Spec](https://github.com/libp2p/specs/blob/master/pubsub/gossipsub/README.md)
- [Kademlia DHT](https://en.wikipedia.org/wiki/Kademlia)

---

**Создано с ❤️ используя Rust и libp2p**
