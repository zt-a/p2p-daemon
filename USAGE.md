# Руководство по использованию P2P Daemon

## Быстрый старт

### 1. Сборка и запуск daemon

```bash
# Сборка проекта
cd p2p_daemon_project
cargo build --release

# Запуск daemon
cargo run --release

# Или после сборки
./target/release/p2p_daemon
```

Daemon запустится и будет слушать:
- P2P network: случайный порт (будет выведен в логах)
- API Server: http://127.0.0.1:5001
- WebSocket: ws://127.0.0.1:5001/ws

### 2. Использование Python клиента

```bash
cd clients/python

# Установка зависимостей
pip install aiohttp websockets

# Запуск примера
python p2p_client.py
```

### 3. Использование JavaScript клиента

```bash
cd clients/javascript

# Установка зависимостей
npm install axios ws

# Запуск примера
node p2p_client.js
```

## API Reference

### HTTP API Endpoints

**POST /api** - Основной API endpoint

#### Методы API

##### 1. SendMessage - Отправить прямое сообщение

```json
{
  "method": "SendMessage",
  "params": {
    "peer_id": "12D3KooW...",
    "data": "SGVsbG8gd29ybGQ="  // base64
  }
}
```

Response:
```json
{
  "type": "Success",
  "message": "Message sent"
}
```

##### 2. Publish - Опубликовать в топик

```json
{
  "method": "Publish",
  "params": {
    "topic": "my-topic",
    "data": "SGVsbG8gd29ybGQ="  // base64
  }
}
```

##### 3. Subscribe - Подписаться на топик

```json
{
  "method": "Subscribe",
  "params": {
    "topic": "my-topic"
  }
}
```

##### 4. Unsubscribe - Отписаться от топика

```json
{
  "method": "Unsubscribe",
  "params": {
    "topic": "my-topic"
  }
}
```

##### 5. GetPeers - Получить список пиров

```json
{
  "method": "GetPeers"
}
```

Response:
```json
{
  "type": "PeerList",
  "peers": [
    {"peer_id": "12D3KooW..."},
    {"peer_id": "12D3KooX..."}
  ]
}
```

##### 6. GetSelfInfo - Получить информацию о себе

```json
{
  "method": "GetSelfInfo"
}
```

Response:
```json
{
  "type": "SelfInfo",
  "peer_id": "12D3KooW...",
  "addresses": [
    "/ip4/127.0.0.1/tcp/12345/p2p/12D3KooW...",
    "/ip4/192.168.1.100/tcp/12345/p2p/12D3KooW..."
  ]
}
```

### WebSocket Events

Подключение: `ws://127.0.0.1:5001/ws`

#### События

##### MessageReceived - Получено прямое сообщение

```json
{
  "event": "MessageReceived",
  "peer_id": "12D3KooW...",
  "data": "SGVsbG8gd29ybGQ=",  // base64
  "timestamp": 1234567890
}
```

##### TopicMessage - Получено сообщение из топика

```json
{
  "event": "TopicMessage",
  "topic": "my-topic",
  "peer_id": "12D3KooW...",
  "data": "SGVsbG8gd29ybGQ=",  // base64
  "timestamp": 1234567890
}
```

##### PeerDiscovered - Обнаружен новый пир

```json
{
  "event": "PeerDiscovered",
  "peer_id": "12D3KooW...",
  "addresses": [
    "/ip4/192.168.1.100/tcp/12345"
  ]
}
```

##### PeerDisconnected - Пир отключился

```json
{
  "event": "PeerDisconnected",
  "peer_id": "12D3KooW..."
}
```

## Примеры использования

### Python

```python
import asyncio
from p2p_client import P2PClient

async def main():
    client = P2PClient()
    
    # Подключаемся к WebSocket
    await client.connect_websocket()
    
    # Обработчик сообщений
    client.on_topic_message(lambda event: 
        print(f"Got: {event['data'].decode()}")
    )
    
    # Подписываемся на топик
    await client.subscribe("chat")
    
    # Отправляем сообщение
    await client.publish("chat", b"Hello!")
    
    # Ждем
    await asyncio.sleep(60)

asyncio.run(main())
```

### JavaScript

```javascript
const P2PClient = require('./p2p_client');

async function main() {
    const client = new P2PClient();
    
    // Подключаемся к WebSocket
    await client.connectWebSocket();
    
    // Обработчик сообщений
    client.onTopicMessage((event) => {
        console.log(`Got: ${event.data.toString()}`);
    });
    
    // Подписываемся на топик
    await client.subscribe('chat');
    
    // Отправляем сообщение
    await client.publish('chat', 'Hello!');
}

main();
```

### cURL

```bash
# Получить информацию о себе
curl -X POST http://127.0.0.1:5001/api \
  -H "Content-Type: application/json" \
  -d '{"method":"GetSelfInfo"}'

# Опубликовать сообщение (data в base64)
curl -X POST http://127.0.0.1:5001/api \
  -H "Content-Type: application/json" \
  -d '{
    "method":"Publish",
    "params":{
      "topic":"test",
      "data":"SGVsbG8gV29ybGQh"
    }
  }'
```

## Конфигурация

Создайте файл `config.toml`:

```toml
[network]
listen_port = 0  # 0 = случайный порт
bootstrap_peers = [
    "/ip4/104.131.131.82/tcp/4001/p2p/QmaCpDMGvV2BGHeYERUEnRQAwe3N8SzbUtfsmvsqQLuvuJ"
]
enable_mdns = true
enable_relay = true
data_dir = "./p2p_data"

[api]
listen_addr = "127.0.0.1"
port = 5001
```

Загрузка конфигурации:

```bash
cargo run -- --config config.toml
```

## Сценарии использования

### 1. Чат приложение

```python
# Подписываемся на топик "chat"
await client.subscribe("chat")

# Отправляем сообщения
await client.publish("chat", b"Hello everyone!")

# Обрабатываем входящие
client.on_topic_message(lambda e: print(e['data']))
```

### 2. Обмен файлами

```python
# Читаем файл
with open("file.pdf", "rb") as f:
    data = f.read()

# Отправляем конкретному пиру
await client.send_message(peer_id, data)
```

### 3. Распределенное хранилище

```python
# Публикуем данные в DHT
await client.publish("storage:key123", json.dumps({
    "value": "data",
    "timestamp": time.time()
}).encode())
```

## Расширение клиентов

Вы можете легко создать клиенты на любом языке:

### Java

```java
// HTTP запрос с OkHttp
OkHttpClient client = new OkHttpClient();
String json = "{\"method\":\"GetPeers\"}";
Request request = new Request.Builder()
    .url("http://127.0.0.1:5001/api")
    .post(RequestBody.create(json, MediaType.parse("application/json")))
    .build();
```

### Swift (iOS)

```swift
// URLSession запрос
let url = URL(string: "http://127.0.0.1:5001/api")!
var request = URLRequest(url: url)
request.httpMethod = "POST"
request.setValue("application/json", forHTTPHeaderField: "Content-Type")
request.httpBody = try? JSONEncoder().encode(apiRequest)
```

## Логирование

Уровни логирования через переменную окружения:

```bash
# Детальные логи
RUST_LOG=p2p_daemon=debug cargo run

# Только ошибки
RUST_LOG=p2p_daemon=error cargo run

# Отладка libp2p
RUST_LOG=p2p_daemon=debug,libp2p=debug cargo run
```

## Troubleshooting

### Daemon не запускается

- Проверьте что порт 5001 свободен
- Проверьте права доступа к директории `./p2p_data`

### Не находятся пиры

- Убедитесь что mDNS включен в конфиге
- Добавьте bootstrap peers
- Проверьте файрвол

### WebSocket отключается

- Проверьте сетевое соединение
- Увеличьте timeout в клиенте

## Полезные ссылки

- [libp2p Documentation](https://docs.libp2p.io/)
- [IPFS Bootstrap Nodes](https://docs.ipfs.tech/concepts/nodes/#bootstrap)
- [MultiAddr Spec](https://github.com/multiformats/multiaddr)
