use async_trait::async_trait;
use crate::domain::entities::{Stock, Analysis};

#[async_trait]
pub trait AiAnalyzer {
    async fn analyze_stock(&self, stock: &Stock) -> anyhow::Result<Analysis>;
    async fn analyze_multiple_stocks(&self, stocks: &[Stock]) -> anyhow::Result<Vec<Analysis>>;
    async fn get_market_sentiment(&self) -> anyhow::Result<String>;
}