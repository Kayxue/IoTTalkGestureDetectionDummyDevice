/// Example: Custom Device Implementation
/// 
/// This example shows how to create a custom device with your own
/// IDF (Input Device Features) and ODF (Output Device Features)

use dummy_device::dai::Dai;
use dummy_device::sa::{SaConfig, SpecializedApp};
use dummy_device::types::RegistrationResult;
use serde_json::Value;
use std::sync::Arc;

/// Custom device implementation
struct CustomDevice {
    counter: std::sync::atomic::AtomicU32,
}

impl CustomDevice {
    fn new() -> Self {
        Self {
            counter: std::sync::atomic::AtomicU32::new(0),
        }
    }
}

impl SpecializedApp for CustomDevice {
    fn on_register(&self, result: &RegistrationResult) {
        println!("╔══════════════════════════════════════════╗");
        println!("║    Custom Device Registered!            ║");
        println!("╠══════════════════════════════════════════╣");
        println!("║ Device Name: {:<27} ║", result.d_name);
        println!("║ Server: {:<32} ║", result.server);
        println!("╚══════════════════════════════════════════╝");
    }

    fn idf_function(&self, idf_name: &str) -> Option<Value> {
        match idf_name {
            "Counter" => {
                // Increment counter and return value
                let count = self.counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Some(serde_json::json!(count))
            }
            "Status" => {
                // Return device status
                Some(serde_json::json!({
                    "online": true,
                    "uptime": "1h 23m",
                    "battery": 95
                }))
            }
            _ => None,
        }
    }

    fn odf_function(&self, odf_name: &str, data: Value) {
        match odf_name {
            "Command" => {
                println!("📨 Received command: {}", data);
                // Process command here
                if let Some(cmd) = data.as_str() {
                    match cmd {
                        "reset" => {
                            println!("🔄 Resetting counter...");
                            self.counter.store(0, std::sync::atomic::Ordering::SeqCst);
                        }
                        "status" => {
                            println!("📊 Current counter: {}", 
                                self.counter.load(std::sync::atomic::Ordering::SeqCst));
                        }
                        _ => {
                            println!("❓ Unknown command: {}", cmd);
                        }
                    }
                }
            }
            "Settings" => {
                println!("⚙️  Received settings update: {}", data);
                // Update device settings here
            }
            _ => {
                println!("❓ Unknown ODF: {} with data: {}", odf_name, data);
            }
        }
    }
}

#[tokio::main]
async fn main() {
    println!("🚀 Starting Custom Device Example...\n");

    // Create configuration
    let mut config = SaConfig::default();
    
    // Customize configuration
    config.server_url = Some("http://localhost:9999".to_string()); // Change to your server
    config.device_model = "CustomDevice".to_string();
    config.device_name = Some("MyCustomDevice".to_string());
    config.idf_list = vec![
        "Counter".to_string(),
        "Status".to_string(),
    ];
    config.odf_list = vec![
        "Command".to_string(),
        "Settings".to_string(),
    ];
    config.exec_interval = 2; // Send data every 2 seconds

    // Optional: Enable MQTT
    // config.mqtt_broker = Some("localhost".to_string());
    // config.mqtt_port = 1883;
    // config.mqtt_user = Some("username".to_string());
    // config.mqtt_pw = Some("password".to_string());

    // Create custom device
    let app = Arc::new(CustomDevice::new());

    // Create and run DAI
    let mut dai = Dai::new(config);

    // Handle shutdown gracefully
    let shutdown_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let shutdown_flag_clone = Arc::clone(&shutdown_flag);
    
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.expect("Failed to listen for ctrl+c");
        println!("\n\n🛑 Received Ctrl+C, shutting down gracefully...");
        shutdown_flag_clone.store(true, std::sync::atomic::Ordering::SeqCst);
        std::process::exit(0);
    });

    // Run the device
    match dai.run(app).await {
        Ok(_) => println!("✅ Device completed successfully"),
        Err(e) => eprintln!("❌ Device error: {}", e),
    }
}

