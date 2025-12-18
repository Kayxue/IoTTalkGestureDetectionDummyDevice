use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceProfile {
    pub dm_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub d_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub u_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_sim: Option<bool>,
    pub df_list: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mqtt_enable: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub profile: DeviceProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterResponse {
    pub d_name: String,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushRequest {
    pub data: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullResponse {
    pub samples: Vec<(String, serde_json::Value)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AliasResponse {
    pub alias_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttMessage {
    pub samples: Vec<(String, serde_json::Value)>,
}

#[derive(Debug, Clone)]
pub enum DeviceState {
    Suspend,
    Resume,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrationResult {
    pub d_name: String,
    pub server: String,
}

