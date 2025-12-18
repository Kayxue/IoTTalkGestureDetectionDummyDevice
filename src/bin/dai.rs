use dummy_device::dai::Dai;
use dummy_device::sa::{GestureDetector, SaConfig};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    // Create configuration
    let config = SaConfig::default();

    // Create the gesture detector application
    let app = Arc::new(GestureDetector::new());

    // Create and run DAI
    let mut dai = Dai::new(config);

    // Setup ctrl+c handler
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.expect("Failed to listen for ctrl+c");
        println!("\n\n👋 收到 Ctrl+C，正在關閉... (Received Ctrl+C, shutting down...)");
        std::process::exit(0);
    });

    match dai.run(app).await {
        Ok(_) => println!("✅ DAI 已完成 (DAI completed successfully)"),
        Err(e) => eprintln!("❌ DAI 錯誤 (DAI error): {}", e),
    }
}

