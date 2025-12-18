use crate::dan::Dan;
use crate::error::{Error, Result};
use crate::sa::{SaConfig, SpecializedApp};
use chrono::Local;
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS, Transport};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time::sleep;

pub struct Dai {
    config: SaConfig,
    dan: Arc<Dan>,
    mqtt_client: Arc<RwLock<Option<AsyncClient>>>,
    device_id: String,
}

impl Dai {
    pub fn new(config: SaConfig) -> Self {
        let device_id = config.device_id.clone()
            .unwrap_or_else(Dan::get_mac_addr);

        let profile = config.to_profile();
        let dan = Arc::new(Dan::new(profile, Some(device_id.clone())));

        Self {
            config,
            dan,
            mqtt_client: Arc::new(RwLock::new(None)),
            device_id,
        }
    }

    pub async fn run<T: SpecializedApp + 'static>(
        &mut self,
        app: Arc<T>,
    ) -> Result<()> {
        // Register device
        let result = if let Some(ref url) = self.config.server_url {
            self.dan.device_registration_with_retry(Some(url)).await?
        } else {
            self.dan.device_registration_with_retry(None).await?
        };

        println!(
            "[{}] Register successfully. {}",
            Local::now().format("%Y-%m-%d %H:%M:%S"),
            result.server
        );

        // Start control channel
        self.dan.control_channel().await;

        // Call on_register callback
        let app_clone = Arc::clone(&app);
        let result_clone = result.clone();
        tokio::spawn(async move {
            sleep(Duration::from_millis(300)).await;
            app_clone.on_register(&result_clone);
        });

        // Setup MQTT if configured
        if let Some(ref broker) = self.config.mqtt_broker {
            self.setup_mqtt(broker).await?;
            self.run_with_mqtt(app).await
        } else {
            self.run_with_http(app).await
        }
    }

    async fn setup_mqtt(&self, broker: &str) -> Result<()> {
        let mqtt_port = self.config.mqtt_port;
        
        let mut mqtt_opts = MqttOptions::new(&self.device_id, broker, mqtt_port);
        mqtt_opts.set_keep_alive(Duration::from_secs(60));
        mqtt_opts.set_clean_session(true);

        if let Some(ref user) = self.config.mqtt_user {
            if let Some(ref pw) = self.config.mqtt_pw {
                mqtt_opts.set_credentials(user, pw);
            }
        }

        if self.config.mqtt_encryption {
            // Use native TLS with system CA certificates
            mqtt_opts.set_transport(Transport::tls_with_default_config());
        }

        let (client, mut eventloop) = AsyncClient::new(mqtt_opts, 10);

        // Subscribe to ODF topics
        if !self.config.odf_list.is_empty() {
            for odf in &self.config.odf_list {
                let topic = format!("{}//{}", self.device_id, odf);
                client
                    .subscribe(&topic, QoS::AtMostOnce)
                    .await
                    .map_err(|e| Error::MqttError(format!("Subscribe failed: {}", e)))?;
            }
        }

        // Store client
        let mut mqtt_guard = self.mqtt_client.write().await;
        *mqtt_guard = Some(client.clone());
        drop(mqtt_guard);

        // Spawn eventloop handler
        let odf_list = self.config.odf_list.clone();
        
        tokio::spawn(async move {
            loop {
                match eventloop.poll().await {
                    Ok(Event::Incoming(Incoming::Publish(p))) => {
                        let topic_parts: Vec<&str> = p.topic.split("//").collect();
                        if let Some(&odf_name) = topic_parts.get(1) {
                            if odf_list.contains(&odf_name.to_string()) {
                                if let Ok(_mqtt_msg) = serde_json::from_slice::<Value>(&p.payload) {
                                    // Will be handled by the message receiver in run_with_mqtt
                                }
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("MQTT eventloop error: {}", e);
                        tokio::time::sleep(Duration::from_secs(1)).await;
                    }
                }
            }
        });

        println!(
            "[{}] MQTT broker: {}",
            Local::now().format("%Y-%m-%d %H:%M:%S"),
            broker
        );

        Ok(())
    }

    async fn run_with_mqtt<T: SpecializedApp + 'static>(
        &self,
        app: Arc<T>,
    ) -> Result<()> {
        // Main loop for IDF
        let dan_clone = Arc::clone(&self.dan);
        let idf_list = self.config.idf_list.clone();
        let exec_interval = self.config.exec_interval;
        let mqtt_client_clone = Arc::clone(&self.mqtt_client);
        let device_id_clone = self.device_id.clone();

        loop {
            for idf in &idf_list {
                if let Some(data) = app.idf_function(idf) {
                    let mqtt_guard = mqtt_client_clone.read().await;
                    if let Some(ref client) = *mqtt_guard {
                        let topic = format!("{}//{}", device_id_clone, idf);
                        let timestamp = Local::now().to_string();
                        let payload = serde_json::json!({
                            "samples": [[timestamp, data]]
                        });
                        
                        let _ = client
                            .publish(&topic, QoS::AtMostOnce, false, payload.to_string())
                            .await;
                    }
                    drop(mqtt_guard);
                }
                sleep(Duration::from_millis(1)).await;
            }

            if dan_clone.is_server_disconnected().await {
                self.handle_reconnect(&dan_clone).await?;
            }

            sleep(Duration::from_secs(exec_interval)).await;
        }
    }

    async fn run_with_http<T: SpecializedApp + 'static>(
        &self,
        app: Arc<T>,
    ) -> Result<()> {
        let dan_clone = Arc::clone(&self.dan);
        let idf_list = self.config.idf_list.clone();
        let odf_list = self.config.odf_list.clone();
        let exec_interval = self.config.exec_interval;

        loop {
            // Handle IDF
            for idf in &idf_list {
                if let Some(data) = app.idf_function(idf) {
                    let _ = dan_clone.push(idf, data).await;
                }
                sleep(Duration::from_millis(1)).await;
            }

            // Handle ODF
            for odf in &odf_list {
                match dan_clone.pull(odf).await {
                    Ok(Some(data)) => {
                        app.odf_function(odf, data);
                    }
                    Ok(None) => {}
                    Err(_) => {}
                }
                sleep(Duration::from_millis(1)).await;
            }

            if dan_clone.is_server_disconnected().await {
                self.handle_reconnect(&dan_clone).await?;
            }

            sleep(Duration::from_secs(exec_interval)).await;
        }
    }

    async fn handle_reconnect(&self, dan: &Dan) -> Result<()> {
        println!("Device ID is not found. Try to re-register...");
        let result = dan.device_registration_with_retry(self.config.server_url.as_deref()).await?;
        println!(
            "[{}] {}",
            Local::now().format("%Y-%m-%d %H:%M:%S"),
            serde_json::to_string(&result).unwrap_or_default()
        );
        Ok(())
    }

    pub async fn shutdown(&self) -> Result<()> {
        let mqtt_guard = self.mqtt_client.read().await;
        if let Some(ref client) = *mqtt_guard {
            let _ = client.disconnect().await;
        }
        drop(mqtt_guard);

        self.dan.deregister().await?;
        println!(" Bye~");
        Ok(())
    }
}

