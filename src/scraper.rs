use reqwest;
use scraper::{Html, Selector};

pub struct Quote {
    pub text: String,
    pub author: String,
    pub tags: Vec<String>,
}

pub async fn scrape(url: &str) -> Result<Vec<Quote>, Box<dyn std::error::Error>> {
    let html = reqwest::get(url).await?.text().await?;

    //the reference of the html document parsed
    let document = Html::parse_document(&html);

    let quote_select = Selector::parse("div.quote").unwrap();
    let text_select = Selector::parse("span.text").unwrap();
    let author_select = Selector::parse("small.author").unwrap();
    let tags_select = Selector::parse("div.tags a.tag").unwrap();

    let mut quotes = Vec::new();

    for quote in document.select(&quote_select) {
        let text = quote
            .select(&text_select)
            .next()
            .map(|q| q.text().collect::<String>())
            .unwrap_or_default();

        let author = quote
            .select(&author_select)
            .next()
            .map(|a| a.text().collect::<String>())
            .unwrap_or_default();

        let tags = quote
            .select(&tags_select)
            .map(|t| t.text().collect::<String>())
            .collect();

        quotes.push(Quote { text, author, tags });
    }

    Ok(quotes)
}
