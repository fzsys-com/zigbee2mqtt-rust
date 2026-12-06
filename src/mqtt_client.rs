//! MQTT client wrapper.

use tokio::sync::mpsc;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MqttMessage {
    pub topic: String,
    pub payload: String,
    pub qos: u8,
}

pub struct MqttClient {
    broker: String,
    sender: mpsc::Sender<MqttMessage>,
    receiver: mpsc::Receiver<MqttMessage>,
}

impl MqttClient {
    pub fn new(broker: String) -> (Self, mpsc::Receiver<MqttMessage>) {
        let (tx, rx) = mpsc::channel(100);
        let (_tx2, rx2) = mpsc::channel(100);
        
        let client = Self {
            broker,
            sender: tx,
            receiver: rx2,
        };
        
        (client, rx)
    }

    pub async fn publish(&self, topic: &str, payload: &str) -> Result<(), String> {
        let msg = MqttMessage {
            topic: topic.to_string(),
            payload: payload.to_string(),
            qos: 0,
        };
        self.sender.send(msg).await.map_err(|e| e.to_string())
    }

    pub async fn subscribe(&self, topic: &str) -> Result<(), String> {
        // Subscribe to topic
        Ok(())
    }

    pub fn broker(&self) -> &str {
        &self.broker
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mqtt_client_creation() {
        let (client, _rx) = MqttClient::new("mqtt://localhost:1883".to_string());
        assert_eq!(client.broker(), "mqtt://localhost:1883");
    }
}
