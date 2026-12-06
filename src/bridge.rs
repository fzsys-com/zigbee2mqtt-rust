//! Bridge between Zigbee and MQTT.

use crate::mqtt_client::MqttClient;
use crate::zigbee::ZigbeeNetwork;

pub struct Bridge {
    mqtt: MqttClient,
    zigbee: ZigbeeNetwork,
}

impl Bridge {
    pub fn new(mqtt: MqttClient, zigbee: ZigbeeNetwork) -> Self {
        Self { mqtt, zigbee }
    }

    pub async fn start(&self) -> Result<(), String> {
        self.zigbee.start().await?;
        Ok(())
    }

    pub async fn on_device_join(&self, device: &crate::zigbee::ZigbeeDevice) {
        let topic = format!("zigbee2mqtt/{}", device.friendly_name);
        let payload = serde_json::to_string(&device).unwrap();
        let _ = self.mqtt.publish(&topic, &payload).await;
    }

    pub async fn on_device_leave(&self, ieee: &str) {
        let topic = format!("zigbee2mqtt/bridge/event");
        let payload = serde_json::json!({
            "type": "device_leave",
            "device": ieee,
        }).to_string();
        let _ = self.mqtt.publish(&topic, &payload).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zigbee::ZigbeeDevice;

    #[tokio::test]
    async fn test_bridge_creation() {
        let (mqtt, _rx) = MqttClient::new("mqtt://localhost:1883".to_string());
        let zigbee = ZigbeeNetwork::new(None, 11, false);
        let bridge = Bridge::new(mqtt, zigbee);
        // Bridge created successfully
    }
}
