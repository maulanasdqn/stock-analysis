use std::sync::Arc;
use crate::domain::entities::{Stock, Analysis};
use crate::domain::ports::{StockDataProvider, AiAnalyzer};

pub struct AnalysisService {
    stock_provider: Arc<dyn StockDataProvider + Send + Sync>,
    ai_analyzer: Arc<dyn AiAnalyzer + Send + Sync>,
}

impl AnalysisService {
    pub fn new(
        stock_provider: Arc<dyn StockDataProvider + Send + Sync>,
        ai_analyzer: Arc<dyn AiAnalyzer + Send + Sync>,
    ) -> Self {
        Self {
            stock_provider,
            ai_analyzer,
        }
    }

    pub async fn analyze_top_stocks(&self, limit: usize) -> anyhow::Result<Vec<Analysis>> {
        let stocks = self.stock_provider.fetch_top_stocks(limit).await?;
        self.ai_analyzer.analyze_multiple_stocks(&stocks).await
    }

    pub async fn analyze_specific_stock(&self, code: &str) -> anyhow::Result<Option<Analysis>> {
        if let Some(stock) = self.stock_provider.fetch_stock(code).await? {
            let analysis = self.ai_analyzer.analyze_stock(&stock).await?;
            Ok(Some(analysis))
        } else {
            Ok(None)
        }
    }

    pub async fn get_market_overview(&self) -> anyhow::Result<(Vec<Stock>, String)> {
        let stocks = self.stock_provider.fetch_top_stocks(10).await?;
        let sentiment = self.ai_analyzer.get_market_sentiment().await?;
        Ok((stocks, sentiment))
    }

    pub async fn screen_stocks(&self, min_score: f64, max_results: usize) -> anyhow::Result<Vec<Analysis>> {
        let stocks = self.stock_provider.fetch_all_stocks().await?;
        let analyses = self.ai_analyzer.analyze_multiple_stocks(&stocks).await?;

        let mut filtered: Vec<Analysis> = analyses
            .into_iter()
            .filter(|analysis| analysis.score >= min_score)
            .collect();

        filtered.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        filtered.truncate(max_results);

        Ok(filtered)
    }

    pub async fn compare_stocks(&self, codes: &[&str]) -> anyhow::Result<Vec<Analysis>> {
        let mut analyses = Vec::new();

        for code in codes {
            if let Ok(Some(analysis)) = self.analyze_specific_stock(code).await {
                analyses.push(analysis);
            }
        }

        analyses.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        Ok(analyses)
    }
}