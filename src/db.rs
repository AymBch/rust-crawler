use std::{fs, str::FromStr};

use sqlx::{
    Result, SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

pub async fn init_db() -> Result<SqlitePool> {
    let mut path = std::env::current_dir().unwrap();
    path.push("data");

    fs::create_dir_all(&path).unwrap();

    path.push("crawler.db");

    let db_url = format!("sqlite:///{}", path.display());

    println!("DB PATH = {}", path.display());
    println!("DB URL  = {}", db_url);
    let options = SqliteConnectOptions::from_str(path.to_str().unwrap())?.create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::query(
        r#"
            CREATE TABLE IF NOT EXISTS pages (
            id INTEGER PRIMARY KEY,
            url TEXT UNIQUE,
            status INTEGER,
            crawled_at TEXT
            )
            "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}
