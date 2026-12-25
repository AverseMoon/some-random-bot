use async_trait::async_trait;
use serenity::all::UserId;

pub enum TransactionResult {
    Success,
    DidNotComplete,
    Error(anyhow::Error),
}

#[async_trait]
pub trait CurrencyProvider: Send + Sync {
    async fn withdraw(&self, user: UserId, count: u64) -> TransactionResult;
    async fn deposit(&self, user: UserId, count: u64) -> TransactionResult;
    async fn get_amount(&self, user: UserId) -> Option<u64>;
    
    async fn parse_amount(&self, user: UserId, amount: &str) -> Option<u64> {
        Some(match amount {
            "all" => self.get_amount(user).await?,
            _ => amount.parse::<u64>().ok()?,
        })
    }
}