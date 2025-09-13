mod domain;
mod adapters;
mod infrastructure;

use adapters::cli::CliApp;
use infrastructure::config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::new();
    let app = CliApp::new(config);
    app.run().await
}
