use anyhow::Result;
use reqwest::Client;
use sqlx::SqlitePool;
use std::collections::{HashSet, VecDeque};
use url::Url;

use crate::{parser::extract_links, robots::is_allowed};

pub async fn crawl(start: Url, max_depth: usize, client: Client, db: SqlitePool) -> Result<()> {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    queue.push_back((start, 0));

    while let Some((url, depth)) = queue.pop_front() {
        if depth > max_depth || visited.contains(url.as_str()) {
            continue;
        }

        if !is_allowed(&client, &url).await {
            println!("Blocked by robots.txt: {}", url);
            continue;
        }

        println!("Crawling: {}", url);
        visited.insert(url.to_string());

        let response = match client.get(url.as_str()).send().await {
            Ok(r) => r,
            Err(_) => continue,
        };

        let status = response.status().as_u16() as i32;
        let body = response.text().await.unwrap_or_default();

        sqlx::query(
            "INSERT OR IGNORE INTO pages (url, status, crawled_at)
            VALUES (?, ?, datetime('now'))",
        )
        .bind(url.as_str())
        .bind(status)
        .execute(&db)
        .await?;

        let links = extract_links(&url, &body);
        for link in links {
            queue.push_back((link, depth + 1));
        }

        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    Ok(())
}
