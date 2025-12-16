use reqwest::Client;
use robotstxt::DefaultMatcher;
use url::Url;

pub async fn is_allowed(client: &Client, url: &Url) -> bool {
    let host = match url.host_str() {
        Some(h) => h,
        None => return true,
    };

    let robots_url = format!("{}://{}/robots.txt", url.scheme(), host);

      let resp = match client.get(&robots_url).send().await {
        Ok(r) => r,
        Err(_) => return true, // fail-open
    };

    // ❗ IMPORTANT: status check
    if !resp.status().is_success() {
        return true;
    }

    // ❗ IMPORTANT: content-type check
    if let Some(ct) = resp.headers().get(reqwest::header::CONTENT_TYPE) {
        if !ct.to_str().unwrap_or("").starts_with("text/plain") {
            return true;
        }
    }

    let body = match resp.text().await {
        Ok(t) => t,
        Err(_) => return true,
    };

    // ❗ SAFETY: catch panics from robotstxt
    let result = std::panic::catch_unwind(|| {
        let mut matcher = DefaultMatcher::default();
        matcher.one_agent_allowed_by_robots(&body, "RustCrawler", url.as_str())
    });

    result.unwrap_or(true) // fail-open on panic
}
