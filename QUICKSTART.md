# Quick Start Guide

## Build the Project

```bash
cd Dummy_Device_IoTtalk_v1_rust
cargo build --release
```

## Run the Device (Method 1: Direct)

```bash
# Run in debug mode
cargo run --bin dai

# Or run the release binary
./target/release/dai
```

## Run the Device (Method 2: With Agent)

The agent monitors and auto-restarts the device if it crashes:

```bash
# Set your server URL (optional, defaults to http://localhost:9999)
export SERVER_URL="https://your-iottalk-server.com"

# Run the agent
cargo run --release --bin agent
```

## Configuration

Edit the configuration in `src/sa.rs` or create your custom device by implementing the `SpecializedApp` trait.

### Basic Configuration Example

```rust
use dummy_device::sa::SaConfig;

let mut config = SaConfig::default();
config.server_url = Some("https://your-server.com".to_string());
config.device_model = "MyDevice".to_string();
config.idf_list = vec!["Sensor1".to_string()];
config.odf_list = vec!["Control1".to_string()];
config.exec_interval = 1; // seconds
```

### MQTT Configuration (Optional)

```rust
config.mqtt_broker = Some("mqtt.your-server.com".to_string());
config.mqtt_port = 1883;
config.mqtt_user = Some("username".to_string());
config.mqtt_pw = Some("password".to_string());
config.mqtt_encryption = false; // Set to true for TLS
```

## Custom Device Implementation

See `examples/custom_device.rs` for a complete example:

```bash
cargo run --example custom_device
```

## Project Structure

```
src/
├── lib.rs          # Library root & module exports
├── error.rs        # Error types
├── types.rs        # Common data structures
├── csmapi.rs       # CSM API client (HTTP)
├── dan.rs          # Device Application Network
├── sa.rs           # Specialized Application config
├── dai.rs          # Device Application Interface (main logic)
└── bin/
    ├── dai.rs      # DAI executable
    └── agent.rs    # Monitoring agent
```

## Testing the Device

1. Ensure your IoTtalk server is running
2. Update `server_url` in the configuration
3. Run the device:
   ```bash
   cargo run --bin dai
   ```
4. Check the device appears on your IoTtalk dashboard

## Common Issues

### Issue: Connection refused
- **Solution**: Verify server URL is correct and reachable

### Issue: Device not appearing on server
- **Solution**: Check device_model matches a model on the server

### Issue: MQTT connection failed
- **Solution**: Verify MQTT broker address, port, and credentials

## Development

### Format code
```bash
cargo fmt
```

### Run linter
```bash
cargo clippy
```

### Run tests
```bash
cargo test
```

### Build for release (optimized)
```bash
cargo build --release
```

The release binary will be in `target/release/dai` and `target/release/agent`.

## Environment Variables

- `SERVER_URL`: IoTtalk server URL (used by agent)
- `RUST_LOG`: Set logging level (e.g., `RUST_LOG=debug cargo run --bin dai`)

## Next Steps

1. Customize device features in `src/sa.rs`
2. Implement your IDF/ODF functions
3. Test with your IoTtalk server
4. Deploy using the agent for production use

