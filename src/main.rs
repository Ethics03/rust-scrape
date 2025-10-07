mod scraper;

#[tokio::main]
async fn main() {
    let url = "https://quotes.toscrape.com/page/2/";

    match scraper::scrape(url).await {
        Ok(quotes) => {
            for q in quotes {
                println!("{}\n  -{}\n  Tags: {:?}\n", q.text, q.author, q.tags);
            }
        }
        Err(e) => eprintln!("Error scraping quotes: {}", e),
    }
}
