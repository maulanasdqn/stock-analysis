use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "idx-analysis")]
#[command(about = "IDX Stock Analysis Tool with AI-powered recommendations")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Analyze(AnalyzeArgs),
    Top(TopArgs),
    Compare(CompareArgs),
    Market(MarketArgs),
    Screen(ScreenArgs),
}

#[derive(Args)]
pub struct AnalyzeArgs {
    #[arg(help = "Stock code to analyze (e.g., BBRI, TLKM)")]
    pub code: String,
}

#[derive(Args)]
pub struct TopArgs {
    #[arg(short, long, default_value = "10", help = "Number of top stocks to analyze")]
    pub limit: usize,

    #[arg(long, help = "Use OpenRouter API")]
    pub openrouter: bool,

    #[arg(long, help = "Use Gemini API")]
    pub gemini: bool,
}

#[derive(Args)]
pub struct CompareArgs {
    #[arg(help = "Stock codes to compare (e.g., BBRI TLKM ASII)")]
    pub codes: Vec<String>,
}

#[derive(Args)]
pub struct MarketArgs {
    #[arg(long, help = "Show detailed market overview")]
    pub detailed: bool,
}

#[derive(Args)]
pub struct ScreenArgs {
    #[arg(short, long, default_value = "7.0", help = "Minimum score for filtering")]
    pub min_score: f64,

    #[arg(short, long, default_value = "20", help = "Maximum number of results")]
    pub limit: usize,
}