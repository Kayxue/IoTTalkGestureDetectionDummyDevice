# Dummy Device IoTtalk v1 (Rust)

A Rust implementation of the IoTtalk Dummy Device, providing device connectivity to IoTtalk servers with support for both HTTP and MQTT protocols.

## Features

- Device registration and management with IoTtalk servers
- Support for both HTTP and MQTT communication protocols
- Input Device Features (IDF) for sensor data
- Output Device Features (ODF) for control signals
- Automatic reconnection and error handling
- Control channel management (SUSPEND/RESUME)
- Device monitoring agent with auto-restart capabilities

## Prerequisites

Before using this implementation, ensure you have:

- Rust 1.70 or later installed
- IoTtalk server URL
- (Optional) MQTT broker for MQTT-based communication

## Installation

1. Clone or download this repository
2. Build the project:

```bash
cargo build --release
```

## Configuration

### Device Configuration

Edit the `SaConfig` in your custom application or modify the defaults in `src/sa.rs`:

```rust
pub struct SaConfig {
    pub server_url: Option<String>,      // IoTtalk server URL
    pub mqtt_broker: Option<String>,     // MQTT broker address (None = HTTP only)
    pub mqtt_port: u16,                  // MQTT port (default: 1883)
    pub mqtt_encryption: bool,           // Enable SSL/TLS for MQTT
    pub mqtt_user: Option<String>,       // MQTT username
    pub mqtt_pw: Option<String>,         // MQTT password
    pub device_model: String,            // Device model name
    pub device_name: Option<String>,     // Custom device name
    pub device_id: Option<String>,       // Device ID (None = auto-generate)
    pub idf_list: Vec<String>,           // List of Input Device Features
    pub odf_list: Vec<String>,           // List of Output Device Features
    pub exec_interval: u64,              // Execution interval in seconds
}
```

### Custom Device Implementation

To create a custom device, implement the `SpecializedApp` trait:

```rust
use dummy_device::sa::SpecializedApp;
use dummy_device::types::RegistrationResult;
use serde_json::Value;

pub struct MyCustomDevice;

impl SpecializedApp for MyCustomDevice {
    fn on_register(&self, result: &RegistrationResult) {
        println!("Device registered: {}", result.d_name);
        // Add custom initialization here
    }

    fn idf_function(&self, idf_name: &str) -> Option<Value> {
        match idf_name {
            "Temperature" => {
                // Return temperature sensor data
                Some(serde_json::json!(25.5))
            }
            _ => None,
        }
    }

    fn odf_function(&self, odf_name: &str, data: Value) {
        match odf_name {
            "LED_Control" => {
                println!("LED control received: {}", data);
                // Handle LED control
            }
            _ => {}
        }
    }
}
```

## Running the Application

### Method 1: Direct Execution (Recommended for testing)

Run the Device Application Interface directly:

```bash
cargo run --release --bin dai
```

### Method 2: Using the Agent (Recommended for production)

The agent monitors the DAI process and automatically restarts it if needed:

1. First, ensure the DAI binary is built:
```bash
cargo build --release
```

2. Set the server URL (optional):
```bash
export SERVER_URL="https://your-iottalk-server.com"
```

3. Run the agent:
```bash
cargo run --release --bin agent
```

The agent provides:
- Automatic restart if DAI crashes
- Scheduled restart at a specific time (default: 03:00)
- Connection monitoring and recovery

## Project Structure

```
src/
├── lib.rs              # Library root
├── error.rs            # Error types and Result alias
├── types.rs            # Common data structures
├── csmapi.rs           # CSM API client (HTTP requests)
├── dan.rs              # Device Application Network (registration, control)
├── sa.rs               # Specialized Application (device configuration)
├── dai.rs              # Device Application Interface (main logic)
├── main.rs             # Main entry point (info only)
└── bin/
    ├── dai.rs          # DAI executable
    └── agent.rs        # Agent executable
```

## Communication Protocols

### HTTP Mode
When `mqtt_broker` is `None`, the device uses HTTP polling:
- IDFs are pushed via HTTP PUT
- ODFs are pulled via HTTP GET
- Control channel uses HTTP polling

### MQTT Mode
When `mqtt_broker` is set, the device uses MQTT:
- IDFs are published to topics: `{device_id}//{idf_name}`
- ODFs are subscribed to topics: `{device_id}//{odf_name}`
- Real-time bidirectional communication

## Environment Variables

- `SERVER_URL`: IoTtalk server URL (used by agent)

## Examples

### Example 1: Simple Sensor Device

```rust
use dummy_device::dai::Dai;
use dummy_device::sa::{SaConfig, SpecializedApp};
use serde_json::Value;
use std::sync::Arc;

struct TemperatureSensor;

impl SpecializedApp for TemperatureSensor {
    fn idf_function(&self, idf_name: &str) -> Option<Value> {
        match idf_name {
            "Temperature" => Some(serde_json::json!(read_temperature())),
            _ => None,
        }
    }

    fn odf_function(&self, _odf_name: &str, _data: Value) {}
}

#[tokio::main]
async fn main() {
    let mut config = SaConfig::default();
    config.server_url = Some("https://your-server.com".to_string());
    config.device_model = "TempSensor".to_string();
    config.idf_list = vec!["Temperature".to_string()];
    config.odf_list = vec![];

    let app = Arc::new(TemperatureSensor);
    let mut dai = Dai::new(config);
    
    dai.run(app).await.unwrap();
}
```

### Example 2: Actuator Device with MQTT

```rust
let mut config = SaConfig::default();
config.server_url = Some("https://your-server.com".to_string());
config.mqtt_broker = Some("mqtt.your-server.com".to_string());
config.mqtt_port = 1883;
config.device_model = "SmartLight".to_string();
config.idf_list = vec![];
config.odf_list = vec!["Light_Control".to_string()];
```

## Troubleshooting

### Connection Issues
- Verify server URL is correct
- Check firewall settings
- Ensure server is accessible from your network

### MQTT Connection Failed
- Verify MQTT broker address and port
- Check MQTT credentials
- Ensure MQTT broker allows connections

### Device Not Registering
- Check server logs
- Verify device model exists on server
- Ensure network connectivity

## Development

### Building for Development
```bash
cargo build
```

### Running Tests
```bash
cargo test
```

### Code Formatting
```bash
cargo fmt
```

### Linting
```bash
cargo clippy
```

## Comparison with Python Version

This Rust implementation provides:
- **Better Performance**: Native compilation and efficient async I/O
- **Type Safety**: Compile-time guarantees prevent many runtime errors
- **Memory Safety**: No garbage collection overhead, automatic memory management
- **Concurrency**: Built-in async/await with Tokio for efficient multitasking
- **Error Handling**: Explicit Result types for robust error management

## License

This project follows the same license as the original Python implementation.

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## Acknowledgments

Based on the Python implementation: [Dummy_Device_IoTtalk_v1_py](https://github.com/IoTtalk/Dummy_Device_IoTtalk_v1_py)

