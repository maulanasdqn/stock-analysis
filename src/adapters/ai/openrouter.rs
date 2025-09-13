use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::domain::entities::{Stock, Analysis};
use crate::domain::ports::AiAnalyzer;

#[derive(Serialize)]
struct OpenRouterRequest {
    model: String,
    messages: Vec<Message>,
    max_tokens: u32,
    temperature: f32,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct OpenRouterResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

#[derive(Deserialize)]
struct AnalysisResult {
    score: f64,
    reasoning: String,
    sentiment: String,
}

pub struct OpenRouterAnalyzer {
    client: Client,
    api_key: String,
    model: String,
}

impl OpenRouterAnalyzer {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model: "anthropic/claude-3.5-sonnet".to_string(),
        }
    }

    fn create_analysis_prompt(&self, stock: &Stock) -> String {
        format!(
            r#"Analyze this Indonesian stock for investment potential. Provide your analysis as JSON with exact fields:

Stock Details:
- Code: {}
- Name: {}
- Price: Rp {}
- Change: {} ({:.2}%)
- Volume: {}
- Market Cap: {:?}
- P/E Ratio: {:?}
- Sector: {:?}

Analyze based on:
1. Technical indicators (price momentum, volume)
2. Fundamental metrics (P/E ratio, market cap)
3. Market conditions and sector performance
4. Indonesian market context

Respond with JSON format:
{{
  "score": <number 1-10>,
  "reasoning": "<detailed analysis explaining the score>",
  "sentiment": "<bullish/bearish/neutral>"
}}

Score meaning: 1-3=Strong Sell, 4-6=Hold, 7-8=Buy, 9-10=Strong Buy"#,
            stock.code,
            stock.name,
            stock.price,
            stock.change,
            stock.change_percent,
            stock.volume,
            stock.market_cap,
            stock.pe_ratio,
            stock.sector
        )
    }
}

#[async_trait]
impl AiAnalyzer for OpenRouterAnalyzer {
    async fn analyze_stock(&self, stock: &Stock) -> anyhow::Result<Analysis> {
        let request = OpenRouterRequest {
            model: self.model.clone(),
            messages: vec![Message {
                role: "user".to_string(),
                content: self.create_analysis_prompt(stock),
            }],
            max_tokens: 1000,
            temperature: 0.3,
        };

        let response = self
            .client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        let openrouter_response: OpenRouterResponse = response.json().await?;
        let content = &openrouter_response.choices[0].message.content;

        let analysis_result: AnalysisResult = serde_json::from_str(content)
            .map_err(|_| anyhow::anyhow!("Failed to parse AI response as JSON"))?;

        Ok(Analysis::new(
            stock.clone(),
            analysis_result.score,
            analysis_result.reasoning,
        ))
    }

    async fn analyze_multiple_stocks(&self, stocks: &[Stock]) -> anyhow::Result<Vec<Analysis>> {
        let mut analyses = Vec::new();

        for stock in stocks {
            match self.analyze_stock(stock).await {
                Ok(analysis) => analyses.push(analysis),
                Err(e) => eprintln!("Failed to analyze {}: {}", stock.code, e),
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
        }

        Ok(analyses)
    }

    async fn get_market_sentiment(&self) -> anyhow::Result<String> {
        let request = OpenRouterRequest {
            model: self.model.clone(),
            messages: vec![Message {
                role: "user".to_string(),
                content: "Provide a brief analysis of current Indonesian stock market (IDX) sentiment and conditions. Focus on key economic indicators, market trends, and investor outlook. Keep response concise (2-3 sentences).".to_string(),
            }],
            max_tokens: 200,
            temperature: 0.3,
        };

        let response = self
            .client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        let openrouter_response: OpenRouterResponse = response.json().await?;
        Ok(openrouter_response.choices[0].message.content.clone())
    }
}