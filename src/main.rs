mod crawler;
mod db;
mod parser;
mod robots;

use clap::{Parser, Subcommand};
use reqwest::Client;
use url::Url;

#[derive(Parser)]
#[command(name = "crawler")]
#[command(about = "Async Rust Web Crawler")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Crawl {
        #[arg(short, long)]
        url: String,

        #[arg(short, long, default_value_t = 2)]
        depth: usize,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let db = db::init_db().await?;
    let client = Client::builder().user_agent("RustCrawler/1.0").build()?;

    match cli.command {
        Commands::Crawl { url, depth } => {
            let start = Url::parse(&url)?;
            crawler::crawl(start, depth, client, db).await?;
        }
    }

    Ok(())
}
