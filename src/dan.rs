use crate::csmapi::CsmApi;
use crate::error::{Error, Result};
use crate::types::*;
use chrono::Local;
use serde_json::Value;
use std::collections::HashMap;
use std::net::UdpSocket;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};
use uuid::Uuid;

pub struct Dan {
    mac_addr: String,
    profile: Arc<RwLock<DeviceProfile>>,
    state: Arc<RwLock<DeviceState>>,
    timestamps: Arc<RwLock<HashMap<String, String>>>,
    selected_df: Arc<RwLock<Vec<String>>>,
    server_disconnect: Arc<RwLock<bool>>,
    csm: CsmApi,
}

impl Dan {
    pub fn new(profile: DeviceProfile, mac_addr: Option<String>) -> Self {
        let mac = mac_addr.unwrap_or_else(Self::get_mac_addr);
        let csm = CsmApi::new();

        Self {
            mac_addr: mac,
            profile: Arc::new(RwLock::new(profile)),
            state: Arc::new(RwLock::new(DeviceState::Resume)),
            timestamps: Arc::new(RwLock::new(HashMap::new())),
            selected_df: Arc::new(RwLock::new(Vec::new())),
            server_disconnect: Arc::new(RwLock::new(false)),
            csm,
        }
    }

    pub fn get_mac_addr() -> String {
        // Generate a unique MAC address using UUID
        let uuid = Uuid::new_v4();
        let bytes = uuid.as_bytes();
        format!(
            "{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5]
        )
    }

    pub fn mac_addr(&self) -> &str {
        &self.mac_addr
    }

    pub async fn set_endpoint(&self, url: &str) {
        self.csm.set_endpoint(url.to_string()).await;
    }

    pub async fn detect_local_ec(&self) -> Result<String> {
        println!("Searching for the IoTtalk server...");
        
        let socket = UdpSocket::bind("0.0.0.0:17000")
            .map_err(|e| Error::IoError(e))?;
        
        let mut buf = [0u8; 1024];
        loop {
            match socket.recv_from(&mut buf) {
                Ok((size, addr)) => {
                    let data = String::from_utf8_lossy(&buf[..size]);
                    if data == "easyconnect" {
                        let host = format!("http://{}:9999", addr.ip());
                        self.csm.set_endpoint(host.clone()).await;
                        return Ok(host);
                    }
                }
                Err(e) => {
                    eprintln!("UDP receive error: {}", e);
                }
            }
        }
    }

    pub async fn register_device(&self) -> Result<RegistrationResult> {
        // Check if endpoint is set, if not, detect it
        if self.csm.get_endpoint().await.is_none() {
            self.detect_local_ec().await?;
        }

        let profile = self.profile.read().await.clone();
        
        // Initialize timestamps
        let mut timestamps = self.timestamps.write().await;
        for df in &profile.df_list {
            timestamps.insert(df.clone(), String::new());
        }
        drop(timestamps);

        // Register with CSM
        let response = self.csm.register(&self.mac_addr, &profile).await?;
        
        // Update profile with device name
        let mut profile_write = self.profile.write().await;
        profile_write.d_name = Some(response.d_name.clone());
        drop(profile_write);

        let endpoint = self.csm.get_endpoint().await.unwrap();
        
        println!(
            "[{}] Create control threading",
            Local::now().format("%Y-%m-%d %H:%M:%S")
        );

        Ok(RegistrationResult {
            d_name: response.d_name,
            server: endpoint,
        })
    }

    pub async fn device_registration_with_retry(
        &self,
        url: Option<&str>,
    ) -> Result<RegistrationResult> {
        if let Some(endpoint) = url {
            self.set_endpoint(endpoint).await;
        }

        loop {
            match self.register_device().await {
                Ok(result) => {
                    let mut disconnect = self.server_disconnect.write().await;
                    *disconnect = false;
                    return Ok(result);
                }
                Err(e) => {
                    eprintln!("Attach failed: {}", e);
                }
            }
            sleep(Duration::from_secs(1)).await;
        }
    }

    pub async fn deregister(&self) -> Result<bool> {
        self.csm.deregister(&self.mac_addr).await
    }

    pub async fn push(&self, feature_name: &str, data: Value) -> Result<bool> {
        let state = self.state.read().await;
        match *state {
            DeviceState::Resume => {
                self.csm.push(&self.mac_addr, feature_name, data).await
            }
            DeviceState::Suspend => Ok(false),
        }
    }

    pub async fn pull(&self, feature_name: &str) -> Result<Option<Value>> {
        let state = self.state.read().await;
        if matches!(*state, DeviceState::Suspend) {
            return Ok(None);
        }
        drop(state);

        let data = self.csm.pull(&self.mac_addr, feature_name).await?;

        if data.is_empty() {
            return Ok(None);
        }

        let mut timestamps = self.timestamps.write().await;
        let timestamp = timestamps.get(feature_name).cloned().unwrap_or_default();

        if timestamp == data[0].0 {
            return Ok(None);
        }

        timestamps.insert(feature_name.to_string(), data[0].0.clone());
        
        if !data[0].1.is_null() {
            Ok(Some(data[0].1.clone()))
        } else {
            Ok(None)
        }
    }

    pub async fn get_alias(&self, feature_name: &str) -> Result<String> {
        self.csm.get_alias(&self.mac_addr, feature_name).await
    }

    pub async fn set_alias(&self, feature_name: &str, alias: &str) -> Result<bool> {
        self.csm.set_alias(&self.mac_addr, feature_name, alias).await
    }

    pub async fn is_server_disconnected(&self) -> bool {
        *self.server_disconnect.read().await
    }

    pub async fn set_server_disconnected(&self, disconnected: bool) {
        let mut disconnect = self.server_disconnect.write().await;
        *disconnect = disconnected;
    }

    pub fn get_csm(&self) -> CsmApi {
        self.csm.clone()
    }

    pub async fn get_profile(&self) -> DeviceProfile {
        self.profile.read().await.clone()
    }

    pub async fn control_channel(&self) {
        println!(
            "[{}] Device state: {:?}",
            Local::now().format("%Y-%m-%d %H:%M:%S"),
            *self.state.read().await
        );

        let csm = self.csm.clone();
        let mac_addr = self.mac_addr.clone();
        let state = Arc::clone(&self.state);
        let selected_df = Arc::clone(&self.selected_df);
        let server_disconnect = Arc::clone(&self.server_disconnect);
        let profile = Arc::clone(&self.profile);

        tokio::spawn(async move {
            let mut control_channel_timestamp: Option<String> = None;

            loop {
                sleep(Duration::from_secs(2)).await;

                match csm.pull(&mac_addr, "__Ctl_O__").await {
                    Ok(ch) => {
                        if !ch.is_empty() {
                            if control_channel_timestamp.as_ref() == Some(&ch[0].0) {
                                continue;
                            }
                            control_channel_timestamp = Some(ch[0].0.clone());

                            if let Some(cmd_array) = ch[0].1.as_array() {
                                if cmd_array.is_empty() {
                                    continue;
                                }

                                let cmd = cmd_array[0].as_str().unwrap_or("");

                                match cmd {
                                    "RESUME" => {
                                        println!(
                                            "[{}] Device state: RESUME.",
                                            Local::now().format("%Y-%m-%d %H:%M:%S")
                                        );
                                        let mut s = state.write().await;
                                        *s = DeviceState::Resume;
                                    }
                                    "SUSPEND" => {
                                        println!(
                                            "[{}] Device state: SUSPEND.",
                                            Local::now().format("%Y-%m-%d %H:%M:%S")
                                        );
                                        let mut s = state.write().await;
                                        *s = DeviceState::Suspend;
                                    }
                                    "SET_DF_STATUS" => {
                                        if let Some(params) = cmd_array.get(1) {
                                            let _ = csm.push(
                                                &mac_addr,
                                                "__Ctl_I__",
                                                serde_json::json!(["SET_DF_STATUS_RSP", {"cmd_params": params}])
                                            ).await;

                                            // Update selected DFs
                                            if let Some(cmd_params) = params.get("cmd_params") {
                                                if let Some(status_array) = cmd_params.get(0) {
                                                    if let Some(status) = status_array.as_array() {
                                                        let profile_data = profile.read().await;
                                                        let mut selected = selected_df.write().await;
                                                        selected.clear();
                                                        
                                                        for (index, s) in status.iter().enumerate() {
                                                            if s.as_str() == Some("1") {
                                                                if let Some(df) = profile_data.df_list.get(index) {
                                                                    selected.push(df.clone());
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        let mut disconnect = server_disconnect.write().await;
                        *disconnect = false;
                    }
                    Err(e) => {
                        eprintln!(
                            "[{}] Control CH err: {}",
                            Local::now().format("%Y-%m-%d %H:%M:%S"),
                            e
                        );
                        let mut disconnect = server_disconnect.write().await;
                        *disconnect = true;
                        sleep(Duration::from_secs(10)).await;
                    }
                }
            }
        });
    }
}

