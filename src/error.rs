use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("CSM Error: {0}")]
    CsmError(String),
    
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("MQTT error: {0}")]
    MqttError(String),
    
    #[error("Registration failed: {0}")]
    RegistrationError(String),
    
    #[error("Device not found: {0}")]
    DeviceNotFound(String),
    
    #[error("Parse error: {0}")]
    ParseError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

