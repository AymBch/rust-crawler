use scraper::{Html, Selector};
use url::Url;

pub fn extract_links(base: &Url, body: &str) -> Vec<Url> {
    let document = Html::parse_document(body);
    let selector = Selector::parse("a").unwrap();

    document
        .select(&selector)
        .filter_map(|el| el.value().attr("href"))
        .filter_map(|href| base.join(href).ok())
        .collect()
}
