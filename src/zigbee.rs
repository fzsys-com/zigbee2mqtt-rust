//! Zigbee device management.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZigbeeDevice {
    pub ieee_address: String,
    pub friendly_name: String,
    pub model: String,
    pub manufacturer: String,
    pub device_type: String,
    pub interview_completed: bool,
    pub supported: bool,
}

pub struct ZigbeeNetwork {
    network_key: Option<String>,
    channel: u8,
    permissive: bool,
}

impl ZigbeeNetwork {
    pub fn new(network_key: Option<String>, channel: u8, permissive: bool) -> Self {
        Self {
            network_key,
            channel,
            permissive,
        }
    }

    pub async fn start(&self) -> Result<(), String> {
        // Start Zigbee adapter
        Ok(())
    }

    pub async fn join_permissive(&self) -> Result<(), String> {
        // Allow any device to join
        Ok(())
    }

    pub async fn permit_join(&self, time: u32) -> Result<(), String> {
        // Allow specific device to join for `time` seconds
        Ok(())
    }

    pub async fn remove_device(&self, ieee: &str) -> Result<(), String> {
        // Remove device from network
        Ok(())
    }

    pub fn devices(&self) -> Vec<ZigbeeDevice> {
        // Return list of connected devices
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zigbee_network_creation() {
        let network = ZigbeeNetwork::new(
            Some("1234567890abcdef1234567890abcdef".to_string()),
            11,
            false,
        );
        assert_eq!(network.channel, 11);
    }
}
