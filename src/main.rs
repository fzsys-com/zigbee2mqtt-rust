//! zigbee2mqtt-rust: Zigbee to MQTT bridge.

mod cli;
mod mqtt_client;
mod zigbee;
mod bridge;

use clap::Parser;
use cli::Args;
use mqtt_client::MqttClient;
use zigbee::ZigbeeNetwork;
use bridge::Bridge;

#[tokio::main]
async fn main() {
    let args = Args::parse();
    
    if args.verbose {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .init();
    }
    
    let (mqtt, _rx) = MqttClient::new(args.mqtt.clone());
    let zigbee = ZigbeeNetwork::new(
        args.network_key,
        args.channel,
        args.permissive,
    );
    
    let bridge = Bridge::new(mqtt, zigbee);
    
    match bridge.start().await {
        Ok(()) => {
            println!("Zigbee2MQTT bridge started");
            println!("MQTT: {}", args.mqtt);
            println!("Channel: {}", args.channel);
            println!("Permissive: {}", args.permissive);
        }
        Err(e) => {
            eprintln!("Failed to start bridge: {}", e);
            std::process::exit(1);
        }
    }
}
