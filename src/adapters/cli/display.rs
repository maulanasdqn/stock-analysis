use colored::*;
use crate::domain::entities::{Stock, Analysis, Recommendation, Action};

pub struct DisplayService;

impl DisplayService {
    pub fn new() -> Self {
        Self
    }

    pub fn show_header(&self, title: &str) {
        println!("\n{}", "=".repeat(60).blue());
        println!("{}", title.bold().cyan());
        println!("{}\n", "=".repeat(60).blue());
    }

    pub fn show_stock(&self, stock: &Stock) {
        let change_color = if stock.change >= 0.0 { "green" } else { "red" };
        let change_sign = if stock.change >= 0.0 { "+" } else { "" };

        println!("📈 {} ({})", stock.name.bold(), stock.code.yellow());
        println!("   Price: Rp {:.0}", stock.price.to_string().green());
        println!("   Change: {}{:.0} ({}{:.2}%)",
            change_sign,
            stock.change.to_string().color(change_color),
            change_sign,
            stock.change_percent.to_string().color(change_color)
        );
        println!("   Volume: {}", self.format_volume(stock.volume));

        if let Some(pe) = stock.pe_ratio {
            println!("   P/E Ratio: {:.2}", pe);
        }

        if let Some(sector) = &stock.sector {
            println!("   Sector: {}", sector.bright_blue());
        }
    }

    pub fn show_analysis(&self, analysis: &Analysis) {
        self.show_stock(&analysis.stock);

        let score_color = match analysis.score {
            s if s >= 8.0 => "bright_green",
            s if s >= 6.0 => "green",
            s if s >= 5.0 => "yellow",
            s if s >= 3.0 => "red",
            _ => "bright_red",
        };

        println!("   AI Score: {}/10", analysis.score.to_string().color(score_color).bold());
        println!("   Risk Level: {}", analysis.risk_level().bright_magenta());
        println!("   Analysis: {}", analysis.reasoning.bright_white());
        println!();
    }

    pub fn show_recommendation(&self, recommendation: &Recommendation) {
        let action_color = match recommendation.action {
            Action::StrongBuy => "bright_green",
            Action::Buy => "green",
            Action::Hold => "yellow",
            Action::Sell => "red",
            Action::StrongSell => "bright_red",
        };

        println!("🎯 {}", recommendation.action_string().color(action_color).bold());
        println!("   Confidence: {:.1}%", recommendation.confidence_percentage().to_string().bright_cyan());

        if let Some(target) = recommendation.target_price {
            println!("   Target Price: Rp {:.0}", target.to_string().green());
        }

        if let Some(stop_loss) = recommendation.stop_loss {
            println!("   Stop Loss: Rp {:.0}", stop_loss.to_string().red());
        }

        if !recommendation.risk_factors.is_empty() {
            println!("   Risk Factors:");
            for factor in &recommendation.risk_factors {
                println!("   • {}", factor.yellow());
            }
        }

        println!("   Reasoning: {}", recommendation.reasoning.bright_white());
        println!();
    }

    pub fn show_market_sentiment(&self, sentiment: &str) {
        self.show_header("Market Sentiment");
        println!("{}\n", sentiment.bright_white());
    }

    pub fn show_summary_table(&self, analyses: &[Analysis]) {
        println!("{:<8} {:<25} {:<12} {:<8} {:<8} {:<15}",
            "Code".bold(),
            "Name".bold(),
            "Price".bold(),
            "Change%".bold(),
            "Score".bold(),
            "Recommendation".bold()
        );
        println!("{}", "-".repeat(80).bright_black());

        for analysis in analyses {
            let stock = &analysis.stock;
            let change_color = if stock.change_percent >= 0.0 { "green" } else { "red" };
            let score_color = match analysis.score {
                s if s >= 8.0 => "bright_green",
                s if s >= 6.0 => "green",
                s if s >= 5.0 => "yellow",
                s if s >= 3.0 => "red",
                _ => "bright_red",
            };

            let recommendation = match analysis.score {
                s if s >= 8.5 => "STRONG BUY".bright_green(),
                s if s >= 7.0 => "BUY".green(),
                s if s >= 5.0 => "HOLD".yellow(),
                s if s >= 3.0 => "SELL".red(),
                _ => "STRONG SELL".bright_red(),
            };

            println!("{:<8} {:<25} Rp {:<9.0} {:<7.2}% {:<7.1} {}",
                stock.code.yellow(),
                self.truncate_string(&stock.name, 25),
                stock.price,
                stock.change_percent.to_string().color(change_color),
                analysis.score.to_string().color(score_color),
                recommendation
            );
        }
        println!();
    }

    pub fn show_error(&self, error: &str) {
        println!("{} {}", "Error:".red().bold(), error);
    }

    pub fn show_loading(&self, message: &str) {
        println!("⏳ {}", message.bright_yellow());
    }

    fn format_volume(&self, volume: u64) -> String {
        match volume {
            v if v >= 1_000_000_000 => format!("{:.1}B", v as f64 / 1_000_000_000.0),
            v if v >= 1_000_000 => format!("{:.1}M", v as f64 / 1_000_000.0),
            v if v >= 1_000 => format!("{:.1}K", v as f64 / 1_000.0),
            v => v.to_string(),
        }
    }

    fn truncate_string(&self, s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else {
            format!("{}...", &s[..max_len - 3])
        }
    }
}

impl Default for DisplayService {
    fn default() -> Self {
        Self::new()
    }
}