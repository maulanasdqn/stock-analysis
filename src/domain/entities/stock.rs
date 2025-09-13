use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stock {
    pub code: String,
    pub name: String,
    pub price: f64,
    pub change: f64,
    pub change_percent: f64,
    pub volume: u64,
    pub market_cap: Option<f64>,
    pub pe_ratio: Option<f64>,
    pub sector: Option<String>,
    pub last_updated: chrono::DateTime<chrono::Utc>,
}

impl Stock {
    pub fn new(code: String, name: String, price: f64) -> Self {
        Self {
            code,
            name,
            price,
            change: 0.0,
            change_percent: 0.0,
            volume: 0,
            market_cap: None,
            pe_ratio: None,
            sector: None,
            last_updated: chrono::Utc::now(),
        }
    }

    pub fn is_valid(&self) -> bool {
        self.price > 0.0 && !self.code.is_empty() && !self.name.is_empty()
    }

    pub fn performance_score(&self) -> f64 {
        let volume_score = (self.volume as f64).ln() / 20.0;
        let price_score = if self.change_percent > 0.0 { self.change_percent } else { 0.0 };
        let pe_score = self.pe_ratio.map(|pe| if pe > 0.0 && pe < 20.0 { 10.0 / pe } else { 0.0 }).unwrap_or(0.0);

        (volume_score + price_score + pe_score) / 3.0
    }
}