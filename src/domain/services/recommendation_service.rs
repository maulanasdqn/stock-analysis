use crate::domain::entities::{Analysis, Recommendation, Action};

pub struct RecommendationService;

impl RecommendationService {
    pub fn new() -> Self {
        Self
    }

    pub fn generate_recommendation(&self, analysis: Analysis) -> Recommendation {
        let mut recommendation = Recommendation::from_analysis(analysis);

        recommendation.target_price = self.calculate_target_price(&recommendation);
        recommendation.stop_loss = self.calculate_stop_loss(&recommendation);
        recommendation.risk_factors = self.identify_risk_factors(&recommendation);

        recommendation
    }

    pub fn generate_recommendations(&self, analyses: Vec<Analysis>) -> Vec<Recommendation> {
        analyses
            .into_iter()
            .map(|analysis| self.generate_recommendation(analysis))
            .collect()
    }

    pub fn rank_recommendations(&self, recommendations: &mut [Recommendation]) {
        recommendations.sort_by(|a, b| {
            let score_a = self.calculate_recommendation_score(a);
            let score_b = self.calculate_recommendation_score(b);
            score_b.partial_cmp(&score_a).unwrap()
        });
    }

    pub fn filter_by_action(&self, recommendations: Vec<Recommendation>, action: Action) -> Vec<Recommendation> {
        recommendations
            .into_iter()
            .filter(|rec| std::mem::discriminant(&rec.action) == std::mem::discriminant(&action))
            .collect()
    }

    pub fn filter_by_confidence(&self, recommendations: Vec<Recommendation>, min_confidence: f64) -> Vec<Recommendation> {
        recommendations
            .into_iter()
            .filter(|rec| rec.confidence >= min_confidence)
            .collect()
    }

    fn calculate_target_price(&self, recommendation: &Recommendation) -> Option<f64> {
        match recommendation.action {
            Action::StrongBuy => Some(recommendation.stock.price * 1.25),
            Action::Buy => Some(recommendation.stock.price * 1.15),
            Action::Hold => Some(recommendation.stock.price * 1.05),
            _ => None,
        }
    }

    fn calculate_stop_loss(&self, recommendation: &Recommendation) -> Option<f64> {
        match recommendation.action {
            Action::StrongBuy | Action::Buy => Some(recommendation.stock.price * 0.90),
            Action::Hold => Some(recommendation.stock.price * 0.95),
            _ => None,
        }
    }

    fn identify_risk_factors(&self, recommendation: &Recommendation) -> Vec<String> {
        let mut risk_factors = Vec::new();
        let stock = &recommendation.stock;

        if stock.pe_ratio.unwrap_or(0.0) > 25.0 {
            risk_factors.push("High P/E ratio indicates potential overvaluation".to_string());
        }

        if stock.volume < 100000 {
            risk_factors.push("Low trading volume may indicate liquidity concerns".to_string());
        }

        if stock.change_percent < -10.0 {
            risk_factors.push("Recent significant price decline".to_string());
        }

        if recommendation.confidence < 0.7 {
            risk_factors.push("Lower confidence in analysis due to limited data".to_string());
        }

        risk_factors
    }

    fn calculate_recommendation_score(&self, recommendation: &Recommendation) -> f64 {
        let action_weight = match recommendation.action {
            Action::StrongBuy => 10.0,
            Action::Buy => 8.0,
            Action::Hold => 5.0,
            Action::Sell => 3.0,
            Action::StrongSell => 1.0,
        };

        let confidence_weight = recommendation.confidence * 10.0;
        let performance_weight = recommendation.stock.performance_score();

        (action_weight + confidence_weight + performance_weight) / 3.0
    }
}

impl Default for RecommendationService {
    fn default() -> Self {
        Self::new()
    }
}