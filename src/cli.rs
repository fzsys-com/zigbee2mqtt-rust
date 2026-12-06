
use clap::Parser;

#[derive(Debug, Clone, Default, Parser)]
#[command(
    name = "zigbee2mqtt-rust",
    version,
    about = "Zigbee to MQTT bridge — port of zigbee2mqtt (Node.js)"
)]
pub struct Args {
    /// MQTT server address
    #[arg(long, default_value = "mqtt://localhost:1883")]
    pub mqtt: String,

    /// Zigbee network key
    #[arg(long)]
    pub network_key: Option<String>,

    /// Zigbee channel
    #[arg(long, default_value_t = 11)]
    pub channel: u8,

    /// Permissive join (allow any device)
    #[arg(long)]
    pub permissive: bool,

    /// Output in JSON format
    #[arg(long)]
    pub json: bool,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Log file path
    #[arg(long)]
    pub log_file: Option<String>,
}
