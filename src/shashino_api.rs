use std::sync::Arc;
use anyhow::anyhow;
use async_trait::async_trait;
use reqwest::{Client, ClientBuilder, RequestBuilder, Response, StatusCode};
use reqwest::header::HeaderMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use serde_with::{serde_as, DisplayFromStr};
use serenity::all::UserId;
use crate::orbs::{CurrencyProvider, TransactionResult};

#[serde_as]
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct User<'a> {
    #[serde(default, skip)]
    pub shashino: Option<&'a Shashino>,

    #[serde(default, skip)]
    pub id: UserId,
    #[serde(rename = "User")]
    pub name: String,
    #[serde(rename = "Chips")]
    #[serde_as(as = "DisplayFromStr")]
    pub chips: i64,
}

impl<'a> User<'a> {
    pub async fn withdraw(&mut self, chips: u64) -> TransactionResult {
        let Some(shashino) = self.shashino else { return TransactionResult::Error(anyhow!("did you manually create this object?")); };
        match shashino.withdraw(self.id, chips).await {
            TransactionResult::Success => {
                self.chips -= chips as i64;
                TransactionResult::Success
            },
            x => x,
        }
    }
    pub async fn deposit(&mut self, chips: u64) -> TransactionResult {
        let Some(shashino) = self.shashino else { return TransactionResult::Error(anyhow!("did you manually create this object?")); };
        match shashino.deposit(self.id, chips).await {
            TransactionResult::Success => {
                self.chips += chips as i64;
                TransactionResult::Success
            },
            x => x,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ShashinoConfig {
    pub api_key: String,
    pub endpoint: String
}

impl Default for ShashinoConfig {
    fn default() -> Self {
        Self { api_key: "".to_owned(), endpoint: "https://api-shashino.ayakashi.uk/api".to_owned() }
    }
}

impl TryFrom<ShashinoConfig> for Arc<Shashino> {
    type Error = anyhow::Error;

    fn try_from(value: ShashinoConfig) -> Result<Self, Self::Error> {
        Ok(Arc::new(Shashino::new(value)?))
    }
}

impl TryFrom<&Arc<Shashino>> for ShashinoConfig {
    type Error = !;

    fn try_from(value: &Arc<Shashino>) -> Result<Self, Self::Error> {
        Ok(value.config.clone())
    }
}

#[derive(Debug)]
pub struct Shashino {
    pub client: Client,
    pub config: ShashinoConfig,
}

impl Shashino {
    pub fn new(mut config: ShashinoConfig) -> anyhow::Result<Self> {
        config.endpoint = config.endpoint.trim_end_matches('/').into();
        Ok(Self {
            client: {
                let mut headers = HeaderMap::new();
                headers.insert("api-key", config.api_key.parse()?);
                ClientBuilder::new().default_headers(headers).build()?
            },
            config,
        })
    }

    pub async fn get_user(&self, user_id: UserId) -> anyhow::Result<User<'_>> {
        let mut user: User = self.client.get(format!("{}/getuser?userId={}", self.config.endpoint, user_id)).send().await?.json().await?;
        user.shashino = Some(self);
        user.id = user_id;
        Ok(user)
    }

    async fn map_shashino_result(response: Response) -> TransactionResult {
        let status = response.status().as_u16();
        match status {
            201 => TransactionResult::Success,
            500 => TransactionResult::DidNotComplete,
            _ => TransactionResult::Error(anyhow!(response.json::<Value>().await.ok()
                    .and_then(|v| Some(v.get("message")?.as_str()?.into()))
                    .unwrap_or_else(|| format!("error with no message provided: {}", status))
                )),
        }
    }

    pub async fn withdraw(&self, user_id: UserId, chips: u64) -> TransactionResult {
        let response = self.client.put(format!("{}/withdraw?userId={}&chips={}", self.config.endpoint, user_id, chips)).send().await;
        match response {
            Ok(response) => Self::map_shashino_result(response).await,
            Err(e) => TransactionResult::Error(anyhow!(e)),
        }
    }

    pub async fn deposit(&self, user_id: UserId, chips: u64) -> TransactionResult {
        let response = self.client.put(format!("{}/deposit?userId={}&chips={}", self.config.endpoint, user_id, chips)).send().await;
        match response {
            Ok(response) => Self::map_shashino_result(response).await,
            Err(e) => TransactionResult::Error(anyhow!(e)),
        }
    }
}

#[async_trait]
impl CurrencyProvider for Shashino {
    async fn withdraw(&self, user: UserId, count: u64) -> TransactionResult {
        self.withdraw(user, count).await
    }

    async fn deposit(&self, user: UserId, count: u64) -> TransactionResult {
        self.deposit(user, count).await
    }

    async fn get_amount(&self, user: UserId) -> Option<u64> {
        let chips = self.get_user(user).await.ok()?.chips;
        if chips < 0 {
            eprintln!("whoever the hell <@{user}> is, they have negative balance");
            Some(0)
        } else {
            Some(chips as u64)
        }
    }
}