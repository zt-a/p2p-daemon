/**
 * Java клиент для P2P Daemon
 * Использует OkHttp для HTTP и WebSocket
 */

import okhttp3.*;
import org.json.JSONObject;
import org.json.JSONArray;
import java.util.Base64;
import java.util.concurrent.TimeUnit;

public class P2PClient {
    private final String apiUrl;
    private final String wsUrl;
    private final OkHttpClient httpClient;
    private WebSocket webSocket;
    
    // Event handlers
    private MessageHandler onMessageReceived;
    private TopicMessageHandler onTopicMessage;
    private PeerDiscoveredHandler onPeerDiscovered;
    
    public P2PClient(String apiUrl) {
        this.apiUrl = apiUrl;
        this.wsUrl = apiUrl.replace("http://", "ws://") + "/ws";
        this.httpClient = new OkHttpClient.Builder()
                .connectTimeout(10, TimeUnit.SECONDS)
                .readTimeout(30, TimeUnit.SECONDS)
                .build();
    }
    
    public P2PClient() {
        this("http://127.0.0.1:5001");
    }
    
    /**
     * Отправить прямое сообщение пиру
     */
    public Response sendMessage(String peerId, byte[] data) throws Exception {
        String encodedData = Base64.getEncoder().encodeToString(data);
        
        JSONObject params = new JSONObject();
        params.put("peer_id", peerId);
        params.put("data", encodedData);
        
        JSONObject request = new JSONObject();
        request.put("method", "SendMessage");
        request.put("params", params);
        
        return apiRequest(request);
    }
    
    /**
     * Опубликовать сообщение в топик
     */
    public Response publish(String topic, byte[] data) throws Exception {
        String encodedData = Base64.getEncoder().encodeToString(data);
        
        JSONObject params = new JSONObject();
        params.put("topic", topic);
        params.put("data", encodedData);
        
        JSONObject request = new JSONObject();
        request.put("method", "Publish");
        request.put("params", params);
        
        return apiRequest(request);
    }
    
    /**
     * Подписаться на топик
     */
    public Response subscribe(String topic) throws Exception {
        JSONObject params = new JSONObject();
        params.put("topic", topic);
        
        JSONObject request = new JSONObject();
        request.put("method", "Subscribe");
        request.put("params", params);
        
        return apiRequest(request);
    }
    
    /**
     * Отписаться от топика
     */
    public Response unsubscribe(String topic) throws Exception {
        JSONObject params = new JSONObject();
        params.put("topic", topic);
        
        JSONObject request = new JSONObject();
        request.put("method", "Unsubscribe");
        request.put("params", params);
        
        return apiRequest(request);
    }
    
    /**
     * Получить список пиров
     */
    public JSONArray getPeers() throws Exception {
        JSONObject request = new JSONObject();
        request.put("method", "GetPeers");
        
        Response response = apiRequest(request);
        
        if (response.type.equals("PeerList")) {
            return response.data.getJSONArray("peers");
        }
        
        return new JSONArray();
    }
    
    /**
     * Получить информацию о себе
     */
    public Response getSelfInfo() throws Exception {
        JSONObject request = new JSONObject();
        request.put("method", "GetSelfInfo");
        
        return apiRequest(request);
    }
    
    /**
     * Подключиться к WebSocket
     */
    public void connectWebSocket() {
        Request request = new Request.Builder()
                .url(wsUrl)
                .build();
        
        WebSocketListener listener = new WebSocketListener() {
            @Override
            public void onOpen(WebSocket webSocket, okhttp3.Response response) {
                System.out.println("WebSocket connected");
            }
            
            @Override
            public void onMessage(WebSocket webSocket, String text) {
                handleEvent(text);
            }
            
            @Override
            public void onFailure(WebSocket webSocket, Throwable t, okhttp3.Response response) {
                System.err.println("WebSocket error: " + t.getMessage());
            }
            
            @Override
            public void onClosing(WebSocket webSocket, int code, String reason) {
                System.out.println("WebSocket closing: " + reason);
            }
        };
        
        webSocket = httpClient.newWebSocket(request, listener);
    }
    
    /**
     * Установить обработчик входящих сообщений
     */
    public void onMessageReceived(MessageHandler handler) {
        this.onMessageReceived = handler;
    }
    
    /**
     * Установить обработчик сообщений из топиков
     */
    public void onTopicMessage(TopicMessageHandler handler) {
        this.onTopicMessage = handler;
    }
    
    /**
     * Установить обработчик обнаружения пиров
     */
    public void onPeerDiscovered(PeerDiscoveredHandler handler) {
        this.onPeerDiscovered = handler;
    }
    
    /**
     * Выполнить HTTP API запрос
     */
    private Response apiRequest(JSONObject request) throws Exception {
        RequestBody body = RequestBody.create(
            request.toString(),
            MediaType.parse("application/json")
        );
        
        Request httpRequest = new Request.Builder()
                .url(apiUrl + "/api")
                .post(body)
                .build();
        
        try (okhttp3.Response httpResponse = httpClient.newCall(httpRequest).execute()) {
            if (!httpResponse.isSuccessful()) {
                throw new Exception("API request failed: " + httpResponse);
            }
            
            String responseBody = httpResponse.body().string();
            JSONObject json = new JSONObject(responseBody);
            
            return new Response(
                json.getString("type"),
                json.has("message") ? json.getString("message") : null,
                json
            );
        }
    }
    
    /**
     * Обработка событий из WebSocket
     */
    private void handleEvent(String text) {
        try {
            JSONObject event = new JSONObject(text);
            String eventType = event.getString("event");
            
            switch (eventType) {
                case "MessageReceived":
                    if (onMessageReceived != null) {
                        String peerId = event.getString("peer_id");
                        byte[] data = Base64.getDecoder().decode(event.getString("data"));
                        onMessageReceived.handle(peerId, data);
                    }
                    break;
                    
                case "TopicMessage":
                    if (onTopicMessage != null) {
                        String topic = event.getString("topic");
                        String peerId = event.getString("peer_id");
                        byte[] data = Base64.getDecoder().decode(event.getString("data"));
                        onTopicMessage.handle(topic, peerId, data);
                    }
                    break;
                    
                case "PeerDiscovered":
                    if (onPeerDiscovered != null) {
                        String peerId = event.getString("peer_id");
                        onPeerDiscovered.handle(peerId);
                    }
                    break;
            }
        } catch (Exception e) {
            System.err.println("Error handling event: " + e.getMessage());
        }
    }
    
    /**
     * Response wrapper
     */
    public static class Response {
        public final String type;
        public final String message;
        public final JSONObject data;
        
        public Response(String type, String message, JSONObject data) {
            this.type = type;
            this.message = message;
            this.data = data;
        }
    }
    
    // Event handler interfaces
    @FunctionalInterface
    public interface MessageHandler {
        void handle(String peerId, byte[] data);
    }
    
    @FunctionalInterface
    public interface TopicMessageHandler {
        void handle(String topic, String peerId, byte[] data);
    }
    
    @FunctionalInterface
    public interface PeerDiscoveredHandler {
        void handle(String peerId);
    }
    
    /**
     * Пример использования
     */
    public static void main(String[] args) throws Exception {
        P2PClient client = new P2PClient();
        
        // Получаем информацию о себе
        Response info = client.getSelfInfo();
        System.out.println("Self info: " + info.data);
        
        // Подключаемся к WebSocket
        client.connectWebSocket();
        
        // Устанавливаем обработчики
        client.onTopicMessage((topic, peerId, data) -> {
            String message = new String(data);
            System.out.println("Topic '" + topic + "' from " + peerId + ": " + message);
        });
        
        // Подписываемся на топик
        client.subscribe("test-topic");
        System.out.println("Subscribed to 'test-topic'");
        
        // Публикуем сообщение
        client.publish("test-topic", "Hello from Java!".getBytes());
        System.out.println("Published message");
        
        // Ждем события
        Thread.sleep(10000);
    }
}
