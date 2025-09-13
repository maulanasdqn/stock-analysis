use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::domain::entities::{Stock, Analysis};
use crate::domain::ports::AiAnalyzer;

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
    #[serde(rename = "generationConfig")]
    generation_config: GenerationConfig,
}

#[derive(Serialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Serialize)]
struct Part {
    text: String,
}

#[derive(Serialize)]
struct GenerationConfig {
    temperature: f32,
    #[serde(rename = "maxOutputTokens")]
    max_output_tokens: u32,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Vec<Candidate>,
}

#[derive(Deserialize)]
struct Candidate {
    content: ResponseContent,
}

#[derive(Deserialize)]
struct ResponseContent {
    parts: Vec<ResponsePart>,
}

#[derive(Deserialize)]
struct ResponsePart {
    text: String,
}

#[derive(Deserialize)]
struct AnalysisResult {
    score: f64,
    reasoning: String,
    sentiment: String,
}

pub struct GeminiAnalyzer {
    client: Client,
    api_key: String,
    model: String,
}

impl GeminiAnalyzer {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model: "gemini-1.5-pro".to_string(),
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

    fn extract_json_from_text(&self, text: &str) -> anyhow::Result<String> {
        if let Some(start) = text.find('{') {
            if let Some(end) = text.rfind('}') {
                return Ok(text[start..=end].to_string());
            }
        }

        anyhow::bail!("No JSON found in response")
    }
}

#[async_trait]
impl AiAnalyzer for GeminiAnalyzer {
    async fn analyze_stock(&self, stock: &Stock) -> anyhow::Result<Analysis> {
        let request = GeminiRequest {
            contents: vec![Content {
                parts: vec![Part {
                    text: self.create_analysis_prompt(stock),
                }],
            }],
            generation_config: GenerationConfig {
                temperature: 0.3,
                max_output_tokens: 1000,
            },
        };

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        let gemini_response: GeminiResponse = response.json().await?;
        let content = &gemini_response.candidates[0].content.parts[0].text;

        let json_content = self.extract_json_from_text(content)?;

        let analysis_result: AnalysisResult = serde_json::from_str(&json_content)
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

            tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;
        }

        Ok(analyses)
    }

    async fn get_market_sentiment(&self) -> anyhow::Result<String> {
        let request = GeminiRequest {
            contents: vec![Content {
                parts: vec![Part {
                    text: "Provide a brief analysis of current Indonesian stock market (IDX) sentiment and conditions. Focus on key economic indicators, market trends, and investor outlook. Keep response concise (2-3 sentences).".to_string(),
                }],
            }],
            generation_config: GenerationConfig {
                temperature: 0.3,
                max_output_tokens: 200,
            },
        };

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        let gemini_response: GeminiResponse = response.json().await?;
        Ok(gemini_response.candidates[0].content.parts[0].text.clone())
    }
}