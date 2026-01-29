/**
 * Swift клиент для P2P Daemon
 * Для использования в iOS/macOS приложениях
 */

import Foundation

class P2PClient {
    private let apiUrl: String
    private let wsUrl: String
    private var webSocketTask: URLSessionWebSocketTask?
    
    // Event handlers
    var onMessageReceived: ((String, Data) -> Void)?
    var onTopicMessage: ((String, String, Data) -> Void)?
    var onPeerDiscovered: ((String) -> Void)?
    var onPeerDisconnected: ((String) -> Void)?
    
    init(apiUrl: String = "http://127.0.0.1:5001") {
        self.apiUrl = apiUrl
        self.wsUrl = apiUrl.replacingOccurrences(of: "http://", with: "ws://") + "/ws"
    }
    
    // MARK: - API Methods
    
    /**
     * Отправить прямое сообщение пиру
     */
    func sendMessage(peerId: String, data: Data, completion: @escaping (Result<Response, Error>) -> Void) {
        let encodedData = data.base64EncodedString()
        
        let request = APIRequest(
            method: "SendMessage",
            params: [
                "peer_id": peerId,
                "data": encodedData
            ]
        )
        
        apiRequest(request, completion: completion)
    }
    
    /**
     * Опубликовать сообщение в топик
     */
    func publish(topic: String, data: Data, completion: @escaping (Result<Response, Error>) -> Void) {
        let encodedData = data.base64EncodedString()
        
        let request = APIRequest(
            method: "Publish",
            params: [
                "topic": topic,
                "data": encodedData
            ]
        )
        
        apiRequest(request, completion: completion)
    }
    
    /**
     * Подписаться на топик
     */
    func subscribe(topic: String, completion: @escaping (Result<Response, Error>) -> Void) {
        let request = APIRequest(
            method: "Subscribe",
            params: ["topic": topic]
        )
        
        apiRequest(request, completion: completion)
    }
    
    /**
     * Отписаться от топика
     */
    func unsubscribe(topic: String, completion: @escaping (Result<Response, Error>) -> Void) {
        let request = APIRequest(
            method: "Unsubscribe",
            params: ["topic": topic]
        )
        
        apiRequest(request, completion: completion)
    }
    
    /**
     * Получить список пиров
     */
    func getPeers(completion: @escaping (Result<[Peer], Error>) -> Void) {
        let request = APIRequest(method: "GetPeers", params: nil)
        
        apiRequest(request) { result in
            switch result {
            case .success(let response):
                if let peers = response.data["peers"] as? [[String: Any]] {
                    let peerList = peers.compactMap { dict -> Peer? in
                        guard let peerId = dict["peer_id"] as? String else { return nil }
                        return Peer(peerId: peerId)
                    }
                    completion(.success(peerList))
                } else {
                    completion(.success([]))
                }
            case .failure(let error):
                completion(.failure(error))
            }
        }
    }
    
    /**
     * Получить информацию о себе
     */
    func getSelfInfo(completion: @escaping (Result<SelfInfo, Error>) -> Void) {
        let request = APIRequest(method: "GetSelfInfo", params: nil)
        
        apiRequest(request) { result in
            switch result {
            case .success(let response):
                if let peerId = response.data["peer_id"] as? String,
                   let addresses = response.data["addresses"] as? [String] {
                    let info = SelfInfo(peerId: peerId, addresses: addresses)
                    completion(.success(info))
                } else {
                    completion(.failure(NSError(domain: "P2PClient", code: -1, userInfo: [NSLocalizedDescriptionKey: "Invalid response"])))
                }
            case .failure(let error):
                completion(.failure(error))
            }
        }
    }
    
    // MARK: - WebSocket
    
    /**
     * Подключиться к WebSocket
     */
    func connectWebSocket() {
        guard let url = URL(string: wsUrl) else {
            print("Invalid WebSocket URL")
            return
        }
        
        let session = URLSession(configuration: .default)
        webSocketTask = session.webSocketTask(with: url)
        webSocketTask?.resume()
        
        receiveMessage()
        
        print("WebSocket connected")
    }
    
    /**
     * Отключиться от WebSocket
     */
    func disconnectWebSocket() {
        webSocketTask?.cancel(with: .goingAway, reason: nil)
        webSocketTask = nil
    }
    
    private func receiveMessage() {
        webSocketTask?.receive { [weak self] result in
            switch result {
            case .success(let message):
                switch message {
                case .string(let text):
                    self?.handleEvent(text)
                case .data(let data):
                    if let text = String(data: data, encoding: .utf8) {
                        self?.handleEvent(text)
                    }
                @unknown default:
                    break
                }
                
                // Продолжаем слушать
                self?.receiveMessage()
                
            case .failure(let error):
                print("WebSocket receive error: \(error)")
            }
        }
    }
    
    // MARK: - Private Methods
    
    private func apiRequest(_ request: APIRequest, completion: @escaping (Result<Response, Error>) -> Void) {
        guard let url = URL(string: "\(apiUrl)/api") else {
            completion(.failure(NSError(domain: "P2PClient", code: -1, userInfo: [NSLocalizedDescriptionKey: "Invalid URL"])))
            return
        }
        
        var urlRequest = URLRequest(url: url)
        urlRequest.httpMethod = "POST"
        urlRequest.setValue("application/json", forHTTPHeaderField: "Content-Type")
        
        do {
            let encoder = JSONEncoder()
            urlRequest.httpBody = try encoder.encode(request)
        } catch {
            completion(.failure(error))
            return
        }
        
        let task = URLSession.shared.dataTask(with: urlRequest) { data, response, error in
            if let error = error {
                completion(.failure(error))
                return
            }
            
            guard let data = data else {
                completion(.failure(NSError(domain: "P2PClient", code: -1, userInfo: [NSLocalizedDescriptionKey: "No data"])))
                return
            }
            
            do {
                let decoder = JSONDecoder()
                let apiResponse = try decoder.decode(Response.self, from: data)
                completion(.success(apiResponse))
            } catch {
                completion(.failure(error))
            }
        }
        
        task.resume()
    }
    
    private func handleEvent(_ text: String) {
        guard let data = text.data(using: .utf8),
              let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let eventType = json["event"] as? String else {
            return
        }
        
        switch eventType {
        case "MessageReceived":
            guard let peerId = json["peer_id"] as? String,
                  let dataStr = json["data"] as? String,
                  let data = Data(base64Encoded: dataStr) else { return }
            onMessageReceived?(peerId, data)
            
        case "TopicMessage":
            guard let topic = json["topic"] as? String,
                  let peerId = json["peer_id"] as? String,
                  let dataStr = json["data"] as? String,
                  let data = Data(base64Encoded: dataStr) else { return }
            onTopicMessage?(topic, peerId, data)
            
        case "PeerDiscovered":
            guard let peerId = json["peer_id"] as? String else { return }
            onPeerDiscovered?(peerId)
            
        case "PeerDisconnected":
            guard let peerId = json["peer_id"] as? String else { return }
            onPeerDisconnected?(peerId)
            
        default:
            break
        }
    }
}

// MARK: - Data Models

struct APIRequest: Codable {
    let method: String
    let params: [String: String]?
}

struct Response: Codable {
    let type: String
    let message: String?
    
    var data: [String: Any] {
        // Для простоты используем динамический словарь
        // В реальном приложении лучше использовать конкретные типы
        return [:]
    }
    
    enum CodingKeys: String, CodingKey {
        case type, message
    }
}

struct Peer {
    let peerId: String
}

struct SelfInfo {
    let peerId: String
    let addresses: [String]
}

// MARK: - Usage Example

func example() {
    let client = P2PClient()
    
    // Получаем информацию о себе
    client.getSelfInfo { result in
        switch result {
        case .success(let info):
            print("Self info: \(info.peerId)")
            print("Addresses: \(info.addresses)")
        case .failure(let error):
            print("Error: \(error)")
        }
    }
    
    // Подключаемся к WebSocket
    client.connectWebSocket()
    
    // Устанавливаем обработчики
    client.onTopicMessage = { topic, peerId, data in
        if let message = String(data: data, encoding: .utf8) {
            print("Topic '\(topic)' from \(peerId): \(message)")
        }
    }
    
    client.onPeerDiscovered = { peerId in
        print("Peer discovered: \(peerId)")
    }
    
    // Подписываемся на топик
    client.subscribe(topic: "test-topic") { result in
        switch result {
        case .success:
            print("Subscribed to 'test-topic'")
        case .failure(let error):
            print("Subscribe error: \(error)")
        }
    }
    
    // Публикуем сообщение
    let message = "Hello from iOS!".data(using: .utf8)!
    client.publish(topic: "test-topic", data: message) { result in
        switch result {
        case .success:
            print("Published message")
        case .failure(let error):
            print("Publish error: \(error)")
        }
    }
    
    // Получаем список пиров
    client.getPeers { result in
        switch result {
        case .success(let peers):
            print("Connected peers: \(peers.count)")
            for peer in peers {
                print("  - \(peer.peerId)")
            }
        case .failure(let error):
            print("Get peers error: \(error)")
        }
    }
}
