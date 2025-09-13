use std::sync::Arc;
use clap::Parser;
use crate::adapters::cli::{Cli, Commands, DisplayService};
use crate::adapters::web::IdxScraper;
use crate::adapters::ai::{OpenRouterAnalyzer, GeminiAnalyzer};
use crate::domain::services::{AnalysisService, RecommendationService};
use crate::domain::ports::AiAnalyzer;
use crate::infrastructure::config::Config;

pub struct CliApp {
    config: Config,
    display: DisplayService,
}

impl CliApp {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            display: DisplayService::new(),
        }
    }

    pub async fn run(&self) -> anyhow::Result<()> {
        let cli = Cli::parse();

        match cli.command {
            Commands::Analyze(args) => self.handle_analyze(args.code).await,
            Commands::Top(args) => self.handle_top_stocks(args).await,
            Commands::Compare(args) => self.handle_compare(args.codes).await,
            Commands::Market(args) => self.handle_market_overview(args.detailed).await,
            Commands::Screen(args) => self.handle_screen_stocks(args.min_score, args.limit).await,
        }
    }

    async fn handle_analyze(&self, code: String) -> anyhow::Result<()> {
        self.display.show_header(&format!("Analyzing Stock: {}", code.to_uppercase()));
        self.display.show_loading("Fetching stock data and running AI analysis...");

        let analysis_service = self.create_analysis_service().await?;

        match analysis_service.analyze_specific_stock(&code).await? {
            Some(analysis) => {
                let recommendation_service = RecommendationService::new();
                let recommendation = recommendation_service.generate_recommendation(analysis.clone());

                self.display.show_analysis(&analysis);
                self.display.show_recommendation(&recommendation);
            }
            None => {
                self.display.show_error(&format!("Stock '{}' not found", code));
            }
        }

        Ok(())
    }

    async fn handle_top_stocks(&self, args: crate::adapters::cli::TopArgs) -> anyhow::Result<()> {
        self.display.show_header(&format!("Top {} Performing Stocks", args.limit));
        self.display.show_loading("Fetching and analyzing top stocks...");

        let analysis_service = self.create_analysis_service().await?;
        let analyses = analysis_service.analyze_top_stocks(args.limit).await?;

        if analyses.is_empty() {
            self.display.show_error("No stocks found to analyze");
            return Ok(());
        }

        let recommendation_service = RecommendationService::new();
        let recommendations = recommendation_service.generate_recommendations(analyses.clone());

        self.display.show_summary_table(&analyses);

        for recommendation in recommendations.iter().take(5) {
            self.display.show_recommendation(recommendation);
        }

        Ok(())
    }

    async fn handle_compare(&self, codes: Vec<String>) -> anyhow::Result<()> {
        if codes.is_empty() {
            self.display.show_error("Please provide at least one stock code");
            return Ok(());
        }

        self.display.show_header(&format!("Comparing Stocks: {}", codes.join(", ")));
        self.display.show_loading("Analyzing stocks for comparison...");

        let analysis_service = self.create_analysis_service().await?;
        let code_refs: Vec<&str> = codes.iter().map(|s| s.as_str()).collect();
        let analyses = analysis_service.compare_stocks(&code_refs).await?;

        if analyses.is_empty() {
            self.display.show_error("No valid stocks found for comparison");
            return Ok(());
        }

        self.display.show_summary_table(&analyses);

        let recommendation_service = RecommendationService::new();
        for analysis in analyses {
            let recommendation = recommendation_service.generate_recommendation(analysis);
            self.display.show_recommendation(&recommendation);
        }

        Ok(())
    }

    async fn handle_market_overview(&self, detailed: bool) -> anyhow::Result<()> {
        self.display.show_header("Market Overview");
        self.display.show_loading("Fetching market data and sentiment...");

        let analysis_service = self.create_analysis_service().await?;
        let (stocks, sentiment) = analysis_service.get_market_overview().await?;

        self.display.show_market_sentiment(&sentiment);

        if detailed {
            let ai_analyzer = self.get_ai_analyzer().await?;
            let analyses = ai_analyzer.analyze_multiple_stocks(&stocks).await?;
            self.display.show_summary_table(&analyses);
        } else {
            println!("{:<8} {:<25} {:<12} {:<8} {:<8}",
                "Code".bold(),
                "Name".bold(),
                "Price".bold(),
                "Change%".bold(),
                "Volume".bold()
            );
            println!("{}", "-".repeat(65).bright_black());

            for stock in stocks {
                let change_color = if stock.change_percent >= 0.0 { "green" } else { "red" };
                println!("{:<8} {:<25} Rp {:<9.0} {:<7.2}% {}",
                    stock.code.yellow(),
                    self.truncate_string(&stock.name, 25),
                    stock.price,
                    stock.change_percent.to_string().color(change_color),
                    self.format_volume(stock.volume)
                );
            }
        }

        Ok(())
    }

    async fn handle_screen_stocks(&self, min_score: f64, limit: usize) -> anyhow::Result<()> {
        self.display.show_header(&format!("Stock Screening (Score >= {:.1})", min_score));
        self.display.show_loading("Screening stocks with AI analysis...");

        let analysis_service = self.create_analysis_service().await?;
        let analyses = analysis_service.screen_stocks(min_score, limit).await?;

        if analyses.is_empty() {
            self.display.show_error(&format!("No stocks found with score >= {:.1}", min_score));
            return Ok(());
        }

        self.display.show_summary_table(&analyses);

        let recommendation_service = RecommendationService::new();
        for analysis in analyses.iter().take(3) {
            let recommendation = recommendation_service.generate_recommendation(analysis.clone());
            self.display.show_recommendation(&recommendation);
        }

        Ok(())
    }

    async fn create_analysis_service(&self) -> anyhow::Result<AnalysisService> {
        let stock_provider = Arc::new(IdxScraper::new());

        let ai_analyzer: Arc<dyn AiAnalyzer + Send + Sync> = if let Some(openrouter_key) = &self.config.openrouter_api_key {
            Arc::new(OpenRouterAnalyzer::new(openrouter_key.clone()))
        } else if let Some(gemini_key) = &self.config.gemini_api_key {
            Arc::new(GeminiAnalyzer::new(gemini_key.clone()))
        } else {
            return Err(anyhow::anyhow!("No AI API key configured. Please set OPENROUTER_API_KEY or GEMINI_API_KEY environment variable"));
        };

        Ok(AnalysisService::new(stock_provider, ai_analyzer))
    }

    async fn get_ai_analyzer(&self) -> anyhow::Result<Arc<dyn AiAnalyzer + Send + Sync>> {
        if let Some(openrouter_key) = &self.config.openrouter_api_key {
            Ok(Arc::new(OpenRouterAnalyzer::new(openrouter_key.clone())))
        } else if let Some(gemini_key) = &self.config.gemini_api_key {
            Ok(Arc::new(GeminiAnalyzer::new(gemini_key.clone())))
        } else {
            Err(anyhow::anyhow!("No AI API key configured. Please set OPENROUTER_API_KEY or GEMINI_API_KEY environment variable"))
        }
    }

    fn truncate_string(&self, s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else {
            format!("{}...", &s[..max_len - 3])
        }
    }

    fn format_volume(&self, volume: u64) -> String {
        match volume {
            v if v >= 1_000_000_000 => format!("{:.1}B", v as f64 / 1_000_000_000.0),
            v if v >= 1_000_000 => format!("{:.1}M", v as f64 / 1_000_000.0),
            v if v >= 1_000 => format!("{:.1}K", v as f64 / 1_000.0),
            v => v.to_string(),
        }
    }
}

use colored::Colorize;