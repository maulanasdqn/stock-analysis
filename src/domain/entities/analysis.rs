use serde::{Deserialize, Serialize};
use crate::domain::entities::Stock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub stock: Stock,
    pub score: f64,
    pub reasoning: String,
    pub technical_indicators: TechnicalIndicators,
    pub fundamental_metrics: FundamentalMetrics,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalIndicators {
    pub rsi: Option<f64>,
    pub moving_average_20: Option<f64>,
    pub moving_average_50: Option<f64>,
    pub bollinger_upper: Option<f64>,
    pub bollinger_lower: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundamentalMetrics {
    pub revenue_growth: Option<f64>,
    pub profit_margin: Option<f64>,
    pub debt_to_equity: Option<f64>,
    pub return_on_equity: Option<f64>,
}

impl Analysis {
    pub fn new(stock: Stock, score: f64, reasoning: String) -> Self {
        Self {
            stock,
            score,
            reasoning,
            technical_indicators: TechnicalIndicators::default(),
            fundamental_metrics: FundamentalMetrics::default(),
            created_at: chrono::Utc::now(),
        }
    }

    pub fn is_bullish(&self) -> bool {
        self.score > 7.0
    }

    pub fn is_bearish(&self) -> bool {
        self.score < 4.0
    }

    pub fn risk_level(&self) -> String {
        match self.score {
            s if s >= 8.0 => "Low".to_string(),
            s if s >= 6.0 => "Medium".to_string(),
            s if s >= 4.0 => "High".to_string(),
            _ => "Very High".to_string(),
        }
    }
}

impl Default for TechnicalIndicators {
    fn default() -> Self {
        Self {
            rsi: None,
            moving_average_20: None,
            moving_average_50: None,
            bollinger_upper: None,
            bollinger_lower: None,
        }
    }
}

impl Default for FundamentalMetrics {
    fn default() -> Self {
        Self {
            revenue_growth: None,
            profit_margin: None,
            debt_to_equity: None,
            return_on_equity: None,
        }
    }
}