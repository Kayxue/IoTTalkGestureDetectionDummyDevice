use crate::error::{Error, Result};
use crate::types::*;
use reqwest::Client;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

const TIMEOUT_SECS: u64 = 10;

#[derive(Clone)]
pub struct CsmApi {
    endpoint: Arc<RwLock<Option<String>>>,
    password_key: Arc<RwLock<Option<String>>>,
    client: Client,
}

impl CsmApi {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(TIMEOUT_SECS))
            .build()
            .unwrap();

        Self {
            endpoint: Arc::new(RwLock::new(None)),
            password_key: Arc::new(RwLock::new(None)),
            client,
        }
    }

    pub async fn set_endpoint(&self, endpoint: String) {
        let mut ep = self.endpoint.write().await;
        *ep = Some(endpoint);
    }

    pub async fn get_endpoint(&self) -> Option<String> {
        self.endpoint.read().await.clone()
    }

    async fn get_endpoint_or_error(&self) -> Result<String> {
        self.endpoint
            .read()
            .await
            .clone()
            .ok_or_else(|| Error::CsmError("Endpoint not set".to_string()))
    }

    pub async fn register(
        &self,
        mac_addr: &str,
        profile: &DeviceProfile,
    ) -> Result<RegisterResponse> {
        let endpoint = self.get_endpoint_or_error().await?;
        let url = format!("{}/{}", endpoint, mac_addr);

        let request = RegisterRequest {
            profile: profile.clone(),
        };

        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await?;

        if response.status().as_u16() != 200 {
            let error_text = response.text().await?;
            return Err(Error::CsmError(error_text));
        }

        let result: RegisterResponse = response.json().await?;
        
        // Store password key
        if let Some(ref password) = result.password {
            let mut pw = self.password_key.write().await;
            *pw = Some(password.clone());
        }

        Ok(result)
    }

    pub async fn deregister(&self, mac_addr: &str) -> Result<bool> {
        let endpoint = self.get_endpoint_or_error().await?;
        let url = format!("{}/{}", endpoint, mac_addr);

        let response = self.client.delete(&url).send().await?;

        if response.status().as_u16() != 200 {
            let error_text = response.text().await?;
            return Err(Error::CsmError(error_text));
        }

        Ok(true)
    }

    pub async fn push(
        &self,
        mac_addr: &str,
        df_name: &str,
        data: Value,
    ) -> Result<bool> {
        let endpoint = self.get_endpoint_or_error().await?;
        let url = format!("{}/{}/{}", endpoint, mac_addr, df_name);
        
        let password_key = self.password_key.read().await.clone();
        let request = PushRequest { data };

        let mut req = self.client.put(&url).json(&request);
        
        if let Some(password) = password_key {
            req = req.header("password-key", password);
        }

        let response = req.send().await?;

        if response.status().as_u16() != 200 {
            let error_text = response.text().await?;
            return Err(Error::CsmError(error_text));
        }

        Ok(true)
    }

    pub async fn pull(&self, mac_addr: &str, df_name: &str) -> Result<Vec<(String, Value)>> {
        let endpoint = self.get_endpoint_or_error().await?;
        let url = format!("{}/{}/{}", endpoint, mac_addr, df_name);
        
        let password_key = self.password_key.read().await.clone();

        let mut req = self.client.get(&url);
        
        if let Some(password) = password_key {
            req = req.header("password-key", password);
        }

        let response = req.send().await?;

        if response.status().as_u16() != 200 {
            let error_text = response.text().await?;
            return Err(Error::CsmError(error_text));
        }

        let result: PullResponse = response.json().await?;
        Ok(result.samples)
    }

    pub async fn get_alias(&self, mac_addr: &str, df_name: &str) -> Result<String> {
        let endpoint = self.get_endpoint_or_error().await?;
        let url = format!("{}/get_alias/{}/{}", endpoint, mac_addr, df_name);

        let response = self.client.get(&url).send().await?;

        if response.status().as_u16() != 200 {
            let error_text = response.text().await?;
            return Err(Error::CsmError(error_text));
        }

        let result: AliasResponse = response.json().await?;
        Ok(result.alias_name)
    }

    pub async fn set_alias(&self, mac_addr: &str, df_name: &str, alias: &str) -> Result<bool> {
        let endpoint = self.get_endpoint_or_error().await?;
        let url = format!(
            "{}/set_alias/{}/{}/alias?name={}",
            endpoint, mac_addr, df_name, alias
        );

        let response = self.client.get(&url).send().await?;

        if response.status().as_u16() != 200 {
            let error_text = response.text().await?;
            return Err(Error::CsmError(error_text));
        }

        Ok(true)
    }

    pub async fn tree(&self) -> Result<Value> {
        let endpoint = self.get_endpoint_or_error().await?;
        let url = format!("{}/tree", endpoint);

        let response = self.client.get(&url).send().await?;

        if response.status().as_u16() != 200 {
            let error_text = response.text().await?;
            return Err(Error::CsmError(error_text));
        }

        let result: Value = response.json().await?;
        Ok(result)
    }
}

impl Default for CsmApi {
    fn default() -> Self {
        Self::new()
    }
}

