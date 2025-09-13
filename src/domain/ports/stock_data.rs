use async_trait::async_trait;
use crate::domain::entities::Stock;

#[async_trait]
pub trait StockDataProvider {
    async fn fetch_all_stocks(&self) -> anyhow::Result<Vec<Stock>>;
    async fn fetch_stock(&self, code: &str) -> anyhow::Result<Option<Stock>>;
    async fn fetch_top_stocks(&self, limit: usize) -> anyhow::Result<Vec<Stock>>;
}