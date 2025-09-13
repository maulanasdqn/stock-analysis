use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub openrouter_api_key: Option<String>,
    pub gemini_api_key: Option<String>,
}

impl Config {
    pub fn new() -> Self {
        Self {
            openrouter_api_key: env::var("OPENROUTER_API_KEY").ok(),
            gemini_api_key: env::var("GEMINI_API_KEY").ok(),
        }
    }

    pub fn has_ai_api_key(&self) -> bool {
        self.openrouter_api_key.is_some() || self.gemini_api_key.is_some()
    }

    pub fn get_ai_provider(&self) -> Option<String> {
        if self.openrouter_api_key.is_some() {
            Some("OpenRouter".to_string())
        } else if self.gemini_api_key.is_some() {
            Some("Gemini".to_string())
        } else {
            None
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}