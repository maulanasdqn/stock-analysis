use async_trait::async_trait;
use reqwest::Client;
use scraper::{Html, Selector};
use crate::domain::entities::Stock;
use crate::domain::ports::StockDataProvider;

pub struct IdxScraper {
    client: Client,
    base_url: String,
}

impl IdxScraper {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("Failed to create HTTP client"),
            base_url: "https://www.idx.co.id".to_string(),
        }
    }

    async fn fetch_page(&self, url: &str) -> anyhow::Result<String> {
        let response = self.client.get(url).send().await?;
        let html = response.text().await?;
        Ok(html)
    }

    fn parse_stock_from_row(&self, row_html: &str) -> anyhow::Result<Stock> {
        let document = Html::parse_fragment(row_html);

        let code_selector = Selector::parse("td:nth-child(1)").unwrap();
        let name_selector = Selector::parse("td:nth-child(2)").unwrap();
        let price_selector = Selector::parse("td:nth-child(3)").unwrap();
        let change_selector = Selector::parse("td:nth-child(4)").unwrap();
        let volume_selector = Selector::parse("td:nth-child(5)").unwrap();

        let code = document.select(&code_selector)
            .next()
            .ok_or_else(|| anyhow::anyhow!("Stock code not found"))?
            .text()
            .collect::<String>()
            .trim()
            .to_string();

        let name = document.select(&name_selector)
            .next()
            .ok_or_else(|| anyhow::anyhow!("Stock name not found"))?
            .text()
            .collect::<String>()
            .trim()
            .to_string();

        let price_text = document.select(&price_selector)
            .next()
            .ok_or_else(|| anyhow::anyhow!("Stock price not found"))?
            .text()
            .collect::<String>()
            .trim()
            .replace(",", "");

        let price = price_text.parse::<f64>()
            .unwrap_or(0.0);

        let change_text = document.select(&change_selector)
            .next()
            .map(|el| el.text().collect::<String>())
            .unwrap_or_default()
            .trim()
            .replace(",", "");

        let change = change_text.parse::<f64>().unwrap_or(0.0);

        let volume_text = document.select(&volume_selector)
            .next()
            .map(|el| el.text().collect::<String>())
            .unwrap_or_default()
            .trim()
            .replace(",", "");

        let volume = volume_text.parse::<u64>().unwrap_or(0);

        let change_percent = if price > 0.0 { (change / price) * 100.0 } else { 0.0 };

        let mut stock = Stock::new(code, name, price);
        stock.change = change;
        stock.change_percent = change_percent;
        stock.volume = volume;

        Ok(stock)
    }
}

#[async_trait]
impl StockDataProvider for IdxScraper {
    async fn fetch_all_stocks(&self) -> anyhow::Result<Vec<Stock>> {
        let url = format!("{}/id/data-pasar/ringkasan-perdagangan/ringkasan-saham/", self.base_url);
        let html = self.fetch_page(&url).await?;
        let document = Html::parse_document(&html);

        let table_selector = Selector::parse("table.table tbody tr").unwrap();
        let mut stocks = Vec::new();

        for row in document.select(&table_selector) {
            let row_html = row.html();
            if let Ok(stock) = self.parse_stock_from_row(&row_html) {
                if stock.is_valid() {
                    stocks.push(stock);
                }
            }
        }

        Ok(stocks)
    }

    async fn fetch_stock(&self, code: &str) -> anyhow::Result<Option<Stock>> {
        let stocks = self.fetch_all_stocks().await?;
        Ok(stocks.into_iter().find(|s| s.code.eq_ignore_ascii_case(code)))
    }

    async fn fetch_top_stocks(&self, limit: usize) -> anyhow::Result<Vec<Stock>> {
        let mut stocks = self.fetch_all_stocks().await?;
        stocks.sort_by(|a, b| b.performance_score().partial_cmp(&a.performance_score()).unwrap());
        stocks.truncate(limit);
        Ok(stocks)
    }
}

impl Default for IdxScraper {
    fn default() -> Self {
        Self::new()
    }
}