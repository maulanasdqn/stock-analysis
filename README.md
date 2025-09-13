# IDX Stock Analysis

A Rust-based application that analyzes Indonesian Stock Exchange (IDX) stocks using AI-powered recommendations via OpenRouter or Gemini APIs.

## Features

- **Stock Data Collection**: Web scraping of real-time IDX stock data
- **AI Analysis**: Powered by OpenRouter (Claude) or Gemini for intelligent stock analysis
- **Investment Recommendations**: Get buy/sell/hold recommendations with detailed reasoning
- **Stock Screening**: Filter stocks based on AI analysis scores
- **Market Overview**: Current market sentiment and top performers
- **Stock Comparison**: Compare multiple stocks side-by-side

## Architecture

Built using hexagonal architecture pattern for clean separation of concerns:

- **Domain Layer**: Core business logic (entities, services, ports)
- **Adapters**: External integrations (web scraping, AI APIs, CLI)
- **Infrastructure**: Configuration and error handling

## Prerequisites

1. **Rust**: Install from [rustup.rs](https://rustup.rs/)
2. **API Key**: Get either:
   - OpenRouter API key from [openrouter.ai](https://openrouter.ai/)
   - Google Gemini API key from [Google AI Studio](https://makersuite.google.com/)

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd idx-stock-analysis
```

2. Build the project:
```bash
cargo build --release
```

3. Set up your API key:
```bash
export OPENROUTER_API_KEY="your_openrouter_key_here"
# OR
export GEMINI_API_KEY="your_gemini_key_here"
```

## Usage

### Analyze a Specific Stock
```bash
cargo run -- analyze BBRI
```

### Get Top Performing Stocks
```bash
cargo run -- top --limit 10
```

### Compare Multiple Stocks
```bash
cargo run -- compare BBRI TLKM ASII
```

### Market Overview
```bash
cargo run -- market
cargo run -- market --detailed  # with AI analysis
```

### Screen Stocks by Score
```bash
cargo run -- screen --min-score 7.5 --limit 15
```

## Commands

- `analyze <CODE>` - Analyze a specific stock (e.g., BBRI, TLKM)
- `top [--limit N]` - Show top N performing stocks with AI analysis
- `compare <CODE1> <CODE2> ...` - Compare multiple stocks
- `market [--detailed]` - Show market overview and sentiment
- `screen [--min-score N] [--limit N]` - Screen stocks with minimum AI score

## Sample Output

```
============================================================
Analyzing Stock: BBRI
============================================================

⏳ Fetching stock data and running AI analysis...

📈 Bank Rakyat Indonesia (Persero) Tbk (BBRI)
   Price: Rp 4520
   Change: +40 (+0.89%)
   Volume: 45.2M
   P/E Ratio: 12.50
   Sector: Financial Services

   AI Score: 8.2/10
   Risk Level: Low
   Analysis: Strong fundamentals with consistent dividend payments and robust loan growth. Current P/E ratio of 12.5x is attractive compared to sector average. Recent digital transformation initiatives show positive impact on operational efficiency.

🎯 BUY
   Confidence: 82.0%
   Target Price: Rp 5198
   Stop Loss: Rp 4068
   Reasoning: Strong fundamentals with consistent dividend payments and robust loan growth...
```

## Environment Variables

- `OPENROUTER_API_KEY` - Your OpenRouter API key
- `GEMINI_API_KEY` - Your Google Gemini API key
