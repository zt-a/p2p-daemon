#!/usr/bin/env python3
"""
Python клиент для P2P Daemon
Использует HTTP API и WebSocket для взаимодействия с daemon
"""

import asyncio
import base64
import json
import aiohttp
import websockets
from typing import Optional, Callable


class P2PClient:
    """Клиент для работы с P2P Daemon"""
    
    def __init__(self, api_url: str = "http://127.0.0.1:5001"):
        self.api_url = api_url
        self.ws_url = api_url.replace("http://", "ws://") + "/ws"
        self.ws: Optional[websockets.WebSocketClientProtocol] = None
        self.event_handlers = {}
    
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
    
    async def subscribe(self, topic: str) -> dict:
        """Подписаться на топик"""
        request = {
            "method": "Subscribe",
            "params": {
                "topic": topic
            }
        }
        
        return await self._api_request(request)
    
    async def unsubscribe(self, topic: str) -> dict:
        """Отписаться от топика"""
        request = {
            "method": "Unsubscribe",
            "params": {
                "topic": topic
            }
        }
        
        return await self._api_request(request)
    
    async def get_peers(self) -> list:
        """Получить список подключенных пиров"""
        request = {"method": "GetPeers"}
        
        response = await self._api_request(request)
        
        if response.get("type") == "PeerList":
            return response.get("peers", [])
        
        return []
    
    async def get_self_info(self) -> dict:
        """Получить информацию о себе"""
        request = {"method": "GetSelfInfo"}
        
        return await self._api_request(request)
    
    async def connect_websocket(self):
        """Подключиться к WebSocket для получения событий"""
        self.ws = await websockets.connect(self.ws_url)
        
        # Запускаем обработку событий
        asyncio.create_task(self._handle_events())
    
    def on_message(self, handler: Callable):
        """Установить обработчик для входящих сообщений"""
        self.event_handlers["MessageReceived"] = handler
    
    def on_topic_message(self, handler: Callable):
        """Установить обработчик для сообщений из топиков"""
        self.event_handlers["TopicMessage"] = handler
    
    def on_peer_discovered(self, handler: Callable):
        """Установить обработчик для обнаружения новых пиров"""
        self.event_handlers["PeerDiscovered"] = handler
    
    def on_peer_disconnected(self, handler: Callable):
        """Установить обработчик для отключения пиров"""
        self.event_handlers["PeerDisconnected"] = handler
    
    async def _api_request(self, request: dict) -> dict:
        """Выполнить HTTP API запрос"""
        async with aiohttp.ClientSession() as session:
            async with session.post(f"{self.api_url}/api", json=request) as response:
                return await response.json()
    
    async def _handle_events(self):
        """Обработка событий из WebSocket"""
        try:
            async for message in self.ws:
                event = json.loads(message)
                event_type = event.get("event")
                
                handler = self.event_handlers.get(event_type)
                if handler:
                    # Декодируем data если есть
                    if "data" in event:
                        event["data"] = base64.b64decode(event["data"])
                    
                    await handler(event)
        except Exception as e:
            print(f"WebSocket error: {e}")


# Пример использования
async def main():
    client = P2PClient()
    
    # Получаем информацию о себе
    info = await client.get_self_info()
    print(f"Self info: {info}")
    
    # Подключаемся к WebSocket
    await client.connect_websocket()
    
    # Устанавливаем обработчики событий
    async def on_message(event):
        print(f"Received message from {event['peer_id']}: {event['data']}")
    
    async def on_topic_msg(event):
        print(f"Topic '{event['topic']}' message from {event['peer_id']}: {event['data']}")
    
    client.on_message(on_message)
    client.on_topic_message(on_topic_msg)
    
    # Подписываемся на топик
    await client.subscribe("test-topic")
    print("Subscribed to 'test-topic'")
    
    # Публикуем сообщение
    await client.publish("test-topic", b"Hello, P2P world!")
    print("Published message")
    
    # Получаем список пиров
    peers = await client.get_peers()
    print(f"Connected peers: {peers}")
    
    # Ждем события
    await asyncio.sleep(10)


if __name__ == "__main__":
    asyncio.run(main())
