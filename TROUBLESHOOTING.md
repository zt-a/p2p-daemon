# Troubleshooting Guide - P2P Daemon

## Проблемы при сборке

### ❌ Error: libp2p does not have feature `mplex`

**Проблема:**
```
error: failed to select a version for `libp2p`.
package `libp2p` does not have feature `mplex`
```

**Причина:** В libp2p 0.54+ протокол `mplex` был удалён в пользу `yamux`.

**Решение:** Уже исправлено в текущей версии. Используется только `yamux`.

### ❌ Compilation errors with libp2p

**Если возникают ошибки компиляции:**

1. Обновите Rust до последней версии:
```bash
rustup update stable
```

2. Очистите кэш cargo:
```bash
cargo clean
rm -rf ~/.cargo/registry/cache
```

3. Пересоберите проект:
```bash
cargo build --release
```

## Проблемы при запуске

### ❌ Address already in use (port 5001)

**Проблема:**
```
Error: Address already in use (os error 98)
```

**Решение 1:** Убейте процесс на порту 5001:
```bash
# Linux/Mac
lsof -ti:5001 | xargs kill -9

# Или найдите и убейте вручную
lsof -i:5001
kill -9 <PID>
```

**Решение 2:** Измените порт в `config.toml`:
```toml
[api]
port = 5002  # Или любой другой свободный порт
```

### ❌ Permission denied creating p2p_data directory

**Проблема:**
```
Error: Permission denied (os error 13)
```

**Решение:**
```bash
# Создайте директорию вручную
mkdir -p ./p2p_data
chmod 755 ./p2p_data

# Или измените путь в config.toml
data_dir = "/tmp/p2p_data"
```

### ❌ No peers discovered

**Проблема:** Daemon запущен, но не находит пиры.

**Решение:**

1. **Проверьте mDNS** (для локальной сети):
```toml
# В config.toml
[network]
enable_mdns = true
```

2. **Добавьте bootstrap peers** (для интернет-сети):
```toml
[network]
bootstrap_peers = [
    "/dnsaddr/bootstrap.libp2p.io/p2p/QmNnooDu7bfjPFoTZYxMNLWUQJyrVwtbZg5gBMjTezGAJN",
    "/dnsaddr/bootstrap.libp2p.io/p2p/QmQCU2EcMqAqQPR2i9bChDtGNJchTbq5TbXJJ16u19uLTa",
]
```

3. **Проверьте файрвол:**
```bash
# Linux - откройте порт
sudo ufw allow <your-p2p-port>/tcp

# Или отключите файрвол для тестирования
sudo ufw disable
```

4. **Проверьте, что daemon слушает:**
```bash
# Должны видеть открытые порты
netstat -tulpn | grep p2p_daemon
```

### ❌ WebSocket connection failed

**Проблема:** Клиент не может подключиться к WebSocket.

**Решение:**

1. Проверьте что daemon запущен:
```bash
curl http://127.0.0.1:5001/
```

2. Проверьте URL в клиенте:
```python
# Должен быть ws://, не wss:// для localhost
client = P2PClient("http://127.0.0.1:5001")
```

3. Проверьте логи daemon:
```bash
RUST_LOG=p2p_daemon=debug cargo run
```

## Проблемы с клиентами

### Python

**❌ ModuleNotFoundError: No module named 'aiohttp'**

```bash
pip install aiohttp websockets
# Или
pip install -r requirements.txt
```

**❌ SSL certificate verification failed**

```python
# Для разработки можно отключить SSL
import ssl
ssl._create_default_https_context = ssl._create_unverified_context
```

### JavaScript/Node.js

**❌ Error: Cannot find module 'axios'**

```bash
npm install axios ws
# Или
npm install
```

**❌ WebSocket connection refused**

Проверьте что используете правильную версию ws:
```bash
npm install ws@^8.14.0
```

### Java

**❌ ClassNotFoundException: okhttp3**

Добавьте зависимости в `pom.xml` (Maven):
```xml
<dependencies>
    <dependency>
        <groupId>com.squareup.okhttp3</groupId>
        <artifactId>okhttp</artifactId>
        <version>4.12.0</version>
    </dependency>
    <dependency>
        <groupId>org.json</groupId>
        <artifactId>json</artifactId>
        <version>20231013</version>
    </dependency>
</dependencies>
```

Или `build.gradle` (Gradle):
```gradle
dependencies {
    implementation 'com.squareup.okhttp3:okhttp:4.12.0'
    implementation 'org.json:json:20231013'
}
```

### Swift/iOS

**❌ Transport security has blocked a cleartext HTTP**

Для разработки добавьте в `Info.plist`:
```xml
<key>NSAppTransportSecurity</key>
<dict>
    <key>NSAllowsArbitraryLoads</key>
    <true/>
</dict>
```

**Для продакшена используйте HTTPS:**
```swift
let client = P2PClient(apiUrl: "https://your-domain.com:5001")
```

## Проблемы производительности

### 🐌 Медленная отправка сообщений

**Причины и решения:**

1. **Слишком большие сообщения:**
```python
# Разбивайте большие сообщения на части
chunk_size = 1024 * 100  # 100KB
for i in range(0, len(data), chunk_size):
    chunk = data[i:i+chunk_size]
    await client.publish(topic, chunk)
```

2. **Много одновременных запросов:**
```python
# Используйте batching
import asyncio

# Плохо
for msg in messages:
    await client.publish(topic, msg)

# Хорошо
await asyncio.gather(*[
    client.publish(topic, msg)
    for msg in messages
])
```

3. **Сеть перегружена:**
- Уменьшите heartbeat интервал в GossipSub
- Используйте прямые сообщения вместо pub/sub для большого трафика

### 💾 Высокое потребление памяти

**Решения:**

1. **Ограничьте количество сообщений в очереди:**
```rust
// В config.rs добавьте лимиты
pub max_message_queue_size: usize = 1000,
```

2. **Закрывайте неактивные соединения:**
```rust
// Настройте idle timeout в swarm config
.with_idle_connection_timeout(Duration::from_secs(30))
```

3. **Мониторинг памяти:**
```bash
# Linux
watch -n 1 'ps aux | grep p2p_daemon'

# Mac
top -pid $(pgrep p2p_daemon)
```

## Отладка

### Включение детальных логов

**Rust daemon:**
```bash
# Все модули - debug
RUST_LOG=debug cargo run

# Только наш код
RUST_LOG=p2p_daemon=debug cargo run

# Включая libp2p
RUST_LOG=p2p_daemon=debug,libp2p=debug cargo run

# Trace level (очень детальный)
RUST_LOG=p2p_daemon=trace,libp2p=trace cargo run
```

**Python клиент:**
```python
import logging
logging.basicConfig(level=logging.DEBUG)
```

**JavaScript клиент:**
```javascript
// Добавьте в начало файла
process.env.DEBUG = '*';
```

### Проверка подключения к API

```bash
# Базовая проверка
curl http://127.0.0.1:5001/

# Получить информацию о себе
curl -X POST http://127.0.0.1:5001/api \
  -H "Content-Type: application/json" \
  -d '{"method":"GetSelfInfo"}'

# Получить список пиров
curl -X POST http://127.0.0.1:5001/api \
  -H "Content-Type: application/json" \
  -d '{"method":"GetPeers"}'
```

### Проверка WebSocket

```bash
# Используйте websocat (установите: cargo install websocat)
websocat ws://127.0.0.1:5001/ws

# Или wscat (npm install -g wscat)
wscat -c ws://127.0.0.1:5001/ws
```

### Анализ сетевого трафика

```bash
# Перехват P2P трафика
sudo tcpdump -i any -n port <p2p-port> -w p2p_traffic.pcap

# Анализ в Wireshark
wireshark p2p_traffic.pcap
```

## Известные проблемы и ограничения

### 1. NAT Traversal не гарантирован

**Проблема:** В некоторых сетях (симметричный NAT, корпоративные файрволы) прямое соединение невозможно.

**Решение:**
- Используйте relay nodes
- Настройте UPnP если доступен
- Используйте VPN для тестирования

### 2. Большие файлы в GossipSub

**Проблема:** GossipSub не оптимизирован для больших файлов (>1MB).

**Решение:**
- Используйте прямые сообщения (Request-Response)
- Разбивайте на chunks
- Или используйте BitTorrent-подобный протокол

### 3. Bootstrap peers недоступны

**Проблема:** Публичные bootstrap ноды могут быть недоступны.

**Решение:**
- Запустите свои bootstrap ноды
- Используйте mDNS для локальной сети
- Храните список известных пиров

## Полезные команды

### Мониторинг

```bash
# CPU и память
htop -p $(pgrep p2p_daemon)

# Сетевые соединения
netstat -anp | grep p2p_daemon

# Открытые файлы
lsof -p $(pgrep p2p_daemon)

# Логи в реальном времени
tail -f /var/log/p2p_daemon.log
```

### Очистка

```bash
# Очистить данные P2P
rm -rf ./p2p_data

# Очистить кэш Rust
cargo clean

# Полная переустановка зависимостей
rm Cargo.lock
cargo clean
cargo build --release
```

## Получение помощи

Если проблема не решена:

1. **Проверьте логи:**
```bash
RUST_LOG=debug cargo run 2>&1 | tee debug.log
```

2. **Соберите информацию о системе:**
```bash
rustc --version
cargo --version
uname -a
```

3. **Создайте минимальный воспроизводимый пример**

4. **Откройте issue** с:
   - Описанием проблемы
   - Логами
   - Версией ОС и Rust
   - Шагами для воспроизведения

## FAQ

**Q: Можно ли использовать в продакшене?**
A: Да, но добавьте authentication, rate limiting, и мониторинг.

**Q: Поддерживается ли IPv6?**
A: Да, libp2p поддерживает IPv6 автоматически.

**Q: Можно ли запустить несколько daemon на одной машине?**
A: Да, используйте разные порты для каждого:
```toml
[api]
port = 5001  # Первый daemon
port = 5002  # Второй daemon
```

**Q: Как обновить libp2p до новой версии?**
A: Измените версию в Cargo.toml и запустите:
```bash
cargo update
cargo build --release
```

**Q: Безопасно ли использовать в публичной сети?**
A: Трафик шифруется (Noise), но добавьте:
- Аутентификацию API
- Rate limiting
- Валидацию входных данных
