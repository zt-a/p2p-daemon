/**
 * JavaScript/Node.js клиент для P2P Daemon
 * Использует HTTP API и WebSocket для взаимодействия с daemon
 */

const axios = require('axios');
const WebSocket = require('ws');

class P2PClient {
    constructor(apiUrl = 'http://127.0.0.1:5002') {
        this.apiUrl = apiUrl;
        this.wsUrl = apiUrl.replace('http://', 'ws://') + '/ws';
        this.ws = null;
        this.eventHandlers = {};
    }

    /**
     * Отправить прямое сообщение пиру
     */
    async sendMessage(peerId, data) {
        const encodedData = Buffer.from(data).toString('base64');
        
        const request = {
            method: 'SendMessage',
            params: {
                peer_id: peerId,
                data: encodedData
            }
        };
        
        return await this._apiRequest(request);
    }

    /**
     * Опубликовать сообщение в топик
     */
    async publish(topic, data) {
        const encodedData = Buffer.from(data).toString('base64');
        
        const request = {
            method: 'Publish',
            params: {
                topic: topic,
                data: encodedData
            }
        };
        
        return await this._apiRequest(request);
    }

    /**
     * Подписаться на топик
     */
    async subscribe(topic) {
        const request = {
            method: 'Subscribe',
            params: { topic }
        };
        
        return await this._apiRequest(request);
    }

    /**
     * Отписаться от топика
     */
    async unsubscribe(topic) {
        const request = {
            method: 'Unsubscribe',
            params: { topic }
        };
        
        return await this._apiRequest(request);
    }

    /**
     * Получить список подключенных пиров
     */
    async getPeers() {
        const request = { method: 'GetPeers' };
        const response = await this._apiRequest(request);
        
        if (response.type === 'PeerList') {
            return response.peers;
        }
        
        return [];
    }

    /**
     * Получить информацию о себе
     */
    async getSelfInfo() {
        const request = { method: 'GetSelfInfo' };
        return await this._apiRequest(request);
    }

    /**
     * Подключиться к WebSocket для получения событий
     */
    async connectWebSocket() {
        return new Promise((resolve, reject) => {
            this.ws = new WebSocket(this.wsUrl);
            
            this.ws.on('open', () => {
                console.log('WebSocket connected');
                resolve();
            });
            
            this.ws.on('message', (data) => {
                this._handleEvent(JSON.parse(data.toString()));
            });
            
            this.ws.on('error', (error) => {
                console.error('WebSocket error:', error);
                reject(error);
            });
            
            this.ws.on('close', () => {
                console.log('WebSocket disconnected');
            });
        });
    }

    /**
     * Установить обработчик для входящих сообщений
     */
    onMessage(handler) {
        this.eventHandlers['MessageReceived'] = handler;
    }

    /**
     * Установить обработчик для сообщений из топиков
     */
    onTopicMessage(handler) {
        this.eventHandlers['TopicMessage'] = handler;
    }

    /**
     * Установить обработчик для обнаружения новых пиров
     */
    onPeerDiscovered(handler) {
        this.eventHandlers['PeerDiscovered'] = handler;
    }

    /**
     * Установить обработчик для отключения пиров
     */
    onPeerDisconnected(handler) {
        this.eventHandlers['PeerDisconnected'] = handler;
    }

    /**
     * Выполнить HTTP API запрос
     */
    async _apiRequest(request) {
        try {
            const response = await axios.post(`${this.apiUrl}/api`, request);
            return response.data;
        } catch (error) {
            console.error('API request error:', error.response?.data || error.message);
            throw error;
        }
    }

    /**
     * Обработка событий из WebSocket
     */
    _handleEvent(event) {
        const eventType = event.event;
        const handler = this.eventHandlers[eventType];
        
        if (handler) {
            // Декодируем data если есть
            if (event.data) {
                event.data = Buffer.from(event.data, 'base64');
            }
            
            handler(event);
        }
    }
}

// Пример использования
async function main() {
    const client = new P2PClient();
    
    try {
        // Получаем информацию о себе
        const info = await client.getSelfInfo();
        console.log('Self info:', info);
        
        // Подключаемся к WebSocket
        await client.connectWebSocket();
        
        // Устанавливаем обработчики событий
        client.onMessage((event) => {
            console.log(`Received message from ${event.peer_id}:`, event.data.toString());
        });
        
        client.onTopicMessage((event) => {
            console.log(`Topic '${event.topic}' message from ${event.peer_id}:`, event.data.toString());
        });
        
        client.onPeerDiscovered((event) => {
            console.log(`Peer discovered: ${event.peer_id}`);
        });
        
        // Подписываемся на топик
        await client.subscribe('test-topic');
        console.log("Subscribed to 'test-topic'");
        
        // Публикуем сообщение
        await client.publish('test-topic', 'Hello, P2P world!');
        console.log('Published message');
        
        // Получаем список пиров
        const peers = await client.getPeers();
        console.log('Connected peers:', peers);
        
        // Ждем события
        setTimeout(() => {
            console.log('Done');
            process.exit(0);
        }, 10000);
        
    } catch (error) {
        console.error('Error:', error);
        process.exit(1);
    }
}

// Запуск если это главный модуль
if (require.main === module) {
    main();
}

module.exports = P2PClient;
