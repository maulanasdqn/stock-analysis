use serde::{Deserialize, Serialize};
use crate::domain::entities::{Stock, Analysis};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    StrongBuy,
    Buy,
    Hold,
    Sell,
    StrongSell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub stock: Stock,
    pub action: Action,
    pub confidence: f64,
    pub reasoning: String,
    pub target_price: Option<f64>,
    pub stop_loss: Option<f64>,
    pub time_horizon: String,
    pub risk_factors: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl Recommendation {
    pub fn new(stock: Stock, action: Action, confidence: f64, reasoning: String) -> Self {
        Self {
            stock,
            action,
            confidence,
            reasoning,
            target_price: None,
            stop_loss: None,
            time_horizon: "3-6 months".to_string(),
            risk_factors: vec![],
            created_at: chrono::Utc::now(),
        }
    }

    pub fn from_analysis(analysis: Analysis) -> Self {
        let action = match analysis.score {
            s if s >= 8.5 => Action::StrongBuy,
            s if s >= 7.0 => Action::Buy,
            s if s >= 5.0 => Action::Hold,
            s if s >= 3.0 => Action::Sell,
            _ => Action::StrongSell,
        };

        let confidence = analysis.score / 10.0;

        Self::new(
            analysis.stock,
            action,
            confidence,
            analysis.reasoning,
        )
    }

    pub fn action_string(&self) -> &str {
        match self.action {
            Action::StrongBuy => "STRONG BUY",
            Action::Buy => "BUY",
            Action::Hold => "HOLD",
            Action::Sell => "SELL",
            Action::StrongSell => "STRONG SELL",
        }
    }

    pub fn confidence_percentage(&self) -> f64 {
        self.confidence * 100.0
    }
}