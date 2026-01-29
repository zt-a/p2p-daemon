#!/usr/bin/env python3
"""
Исправленный клиент для P2P Daemon
"""

import asyncio
import base64
import json
import aiohttp
import websockets
from typing import Optional, Callable, Dict
import sys


class P2PClient:
    """Клиент для взаимодействия с P2P Daemon"""
    
    def __init__(self, api_url: str = "http://127.0.0.1:5001"):
        self.api_url = api_url
        self.ws_url = api_url.replace("http://", "ws://") + "/ws"
        self.ws: Optional[websockets.WebSocketClientProtocol] = None
        self.event_handlers: Dict[str, Callable] = {}
        self._running = False
    
    async def _api_request(self, request: dict) -> dict:
        """Отправка HTTP запроса к daemon"""
        async with aiohttp.ClientSession() as session:
            async with session.post(
                f"{self.api_url}/api",
                json=request,
                headers={"Content-Type": "application/json"}
            ) as response:
                if response.status != 200:
                    raise Exception(f"API error: {response.status}")
                return await response.json()
    
    async def get_self_info(self) -> dict:
        """Получить информацию о себе"""
        request = {"method": "GetSelfInfo"}
        return await self._api_request(request)
    
    async def get_peers(self) -> list:
        """Получить список подключенных пиров"""
        request = {"method": "GetPeers"}
        response = await self._api_request(request)
        
        if response.get("type") == "PeerList":
            return response.get("peers", [])
        return []
    
    async def subscribe(self, topic: str) -> dict:
        """Подписаться на топик"""
        request = {
            "method": "Subscribe",
            "params": {"topic": topic}
        }
        return await self._api_request(request)
    
    async def unsubscribe(self, topic: str) -> dict:
        """Отписаться от топика"""
        request = {
            "method": "Unsubscribe",
            "params": {"topic": topic}
        }
        return await self._api_request(request)
    
    async def publish(self, topic: str, data: bytes) -> dict:
        """Опубликовать сообщение в топик"""
        encoded_data = base64.b64encode(data).decode('utf-8')
        
        request = {
            "method": "Publish",
            "params": {
                "topic": topic,
                "data": encoded_data
            }
        }
        return await self._api_request(request)
    
    async def send_message(self, peer_id: str, data: bytes) -> dict:
        """Отправить прямое сообщение пиру"""
        encoded_data = base64.b64encode(data).decode('utf-8')
        
        request = {
            "method": "SendMessage",
            "params": {
                "peer_id": peer_id,
                "data": encoded_data
            }
        }
        return await self._api_request(request)
    
    async def connect_websocket(self):
        """Подключиться к WebSocket"""
        try:
            self.ws = await websockets.connect(self.ws_url)
            self._running = True
            
            asyncio.create_task(self._handle_events())
            
            print(f"✓ Connected to WebSocket: {self.ws_url}")
        except Exception as e:
            print(f"✗ Failed to connect to WebSocket: {e}")
            raise
    
    async def disconnect_websocket(self):
        """Отключиться от WebSocket"""
        self._running = False
        if self.ws:
            await self.ws.close()
            print("✓ Disconnected from WebSocket")
    
    async def _handle_events(self):
        """Обработка входящих событий из WebSocket"""
        try:
            async for message in self.ws:
                if not self._running:
                    break
                
                try:
                    # Отладочный вывод (можно закомментировать после отладки)
                    # print(f"DEBUG: Raw WS message: {message}")
                    
                    # Парсим JSON
                    event = json.loads(message)
                    # print(f"DEBUG: Parsed event keys: {event.keys()}")
                    
                    # Определяем тип события
                    # Возможные варианты структуры:
                    # 1. {"type": "TopicMessage", "topic": "...", ...}
                    # 2. {"event": "TopicMessage", "topic": "...", ...}
                    # 3. {"TopicMessage": {"topic": "...", ...}}
                    
                    event_type = None
                    event_data = event
                    
                    # Вариант 1: {"type": "..."}
                    if "type" in event:
                        event_type = event["type"]
                    # Вариант 2: {"event": "..."}
                    elif "event" in event:
                        event_type = event["event"]
                    # Вариант 3: вложенная структура
                    else:
                        # Ищем известные типы событий как ключи
                        known_events = ["TopicMessage", "MessageReceived", "PeerDiscovered", "PeerDisconnected"]
                        for evt in known_events:
                            if evt in event:
                                event_type = evt
                                event_data = event[evt]
                                break
                    
                    # print(f"DEBUG: Event type: {event_type}")
                    
                    # Декодируем data из base64
                    if "data" in event_data:
                        try:
                            event_data["data"] = base64.b64decode(event_data["data"])
                        except Exception as e:
                            print(f"Warning: Failed to decode data: {e}")
                    
                    # Вызываем обработчик
                    if event_type:
                        handler = self.event_handlers.get(event_type)
                        if handler:
                            if asyncio.iscoroutinefunction(handler):
                                await handler(event_data)
                            else:
                                handler(event_data)
                        else:
                            print(f"⚠ No handler for event type: {event_type}")
                            print(f"   Available handlers: {list(self.event_handlers.keys())}")
                    else:
                        print(f"⚠ Unknown event structure: {event}")
                
                except json.JSONDecodeError as e:
                    print(f"✗ Failed to parse JSON: {e}")
                    print(f"   Message was: {message}")
                except Exception as e:
                    print(f"✗ Error handling event: {e}")
                    import traceback
                    traceback.print_exc()
        
        except websockets.exceptions.ConnectionClosed:
            print("✗ WebSocket connection closed")
        except Exception as e:
            print(f"✗ WebSocket error: {e}")
            import traceback
            traceback.print_exc()
    
    def on(self, event_type: str, handler: Callable):
        """Регистрация обработчика для любого типа события"""
        self.event_handlers[event_type] = handler
    
    def on_message(self, handler: Callable):
        """Обработчик прямых сообщений"""
        self.event_handlers["MessageReceived"] = handler
    
    def on_topic_message(self, handler: Callable):
        """Обработчик сообщений из топиков"""
        self.event_handlers["TopicMessage"] = handler
    
    def on_peer_discovered(self, handler: Callable):
        """Обработчик обнаружения пиров"""
        self.event_handlers["PeerDiscovered"] = handler
    
    def on_peer_disconnected(self, handler: Callable):
        """Обработчик отключения пиров"""
        self.event_handlers["PeerDisconnected"] = handler


async def chat_application(api_url: str = "http://127.0.0.1:5001"):
    """Чат-приложение с улучшенной отладкой"""
    print("\n=== P2P Chat Application ===\n")
    
    username = input("Enter your username: ")
    
    client = P2PClient(api_url)
    await client.connect_websocket()
    
    # Обработчик сообщений
    def handle_message(event):
        # print(f"\nDEBUG: Received event in handler: {event}")
        
        # Проверяем разные возможные структуры
        data = None
        if isinstance(event.get('data'), bytes):
            data = event['data'].decode('utf-8')
        elif 'data' in event:
            data = str(event['data'])
        
        if data:
            # Не показываем свои сообщения
            if not data.startswith(f"[{username}]"):
                print(f"\n{data}")
                print("> ", end="", flush=True)
        else:

            pass
            # print(f"\nDEBUG: No data in event: {event}")
    
    client.on_topic_message(handle_message)
    
    # Подписываемся на комнату
    room = "chat-room"
    await client.subscribe(room)
    print(f"✓ Joined {room}")
    print("Type your messages (or 'quit' to exit):\n")
    
    # Цикл отправки сообщений
    try:
        while True:
            try:
                message = await asyncio.get_event_loop().run_in_executor(
                    None, lambda: input("> ")
                )
            except EOFError:
                break
            
            if message.lower() == "quit":
                break
            
            if message.strip():  # Не отправляем пустые сообщения
                formatted = f"[{username}] {message}"
                try:
                    await client.publish(room, formatted.encode('utf-8'))
                except Exception as e:
                    print(f"✗ Failed to publish: {e}")
    
    except KeyboardInterrupt:
        print("\n\nExiting...")
    
    await client.disconnect_websocket()


async def test_basic(api_url: str = "http://127.0.0.1:5001"):
    """Базовый тест для проверки подключения"""
    print("\n=== Basic Connection Test ===\n")
    
    client = P2PClient(api_url)
    
    # 1. Получаем информацию
    try:
        info = await client.get_self_info()
        print(f"✓ Self info: {info}\n")
    except Exception as e:
        print(f"✗ Failed to get self info: {e}\n")
    
    # 2. Получаем список пиров
    try:
        peers = await client.get_peers()
        print(f"✓ Connected peers: {len(peers)}")
        for peer in peers:
            print(f"  - {peer}")
    except Exception as e:
        print(f"✗ Failed to get peers: {e}\n")
    
    # 3. Подключаемся к WebSocket
    try:
        await client.connect_websocket()
        
        # Простой обработчик для любых событий
        def debug_handler(event):
            print(f"✓ Received event: {event}")
        
        client.on_topic_message(debug_handler)
        
        # Подписываемся и публикуем
        await client.subscribe("test-topic")
        print("\n✓ Subscribed to test-topic")
        
        await asyncio.sleep(1)
        
        await client.publish("test-topic", b"Test message from Python!")
        print("✓ Published test message\n")
        
        # Ждём события
        print("Waiting for events (5 seconds)...\n")
        await asyncio.sleep(5)
        
        await client.disconnect_websocket()
    
    except Exception as e:
        print(f"✗ WebSocket test failed: {e}")
        import traceback
        traceback.print_exc()


if __name__ == "__main__":
    api_url: str = "http://127.0.0.1:5001"

    if len(sys.argv) > 1:
        api_url = sys.argv[1]

    print("=" * 50)
    print("P2P Client - Debug Version")
    print("=" * 50)
    print("\n1. Basic connection test")
    print("2. Chat application")
    print("\nq. Quit")
    
    choice = input("\nSelect: ")
    
    try:
        if choice == "1":
            asyncio.run(test_basic(api_url=api_url))
        elif choice == "2":
            asyncio.run(chat_application(api_url=api_url))
        elif choice.lower() == "q":
            pass
        else:
            print("Invalid choice")
    except KeyboardInterrupt:
        print("\n\nInterrupted by user")