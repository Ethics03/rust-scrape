mod scraper;

#[tokio::main]
async fn main() {
    //give any page of the url
    let url = "https://quotes.toscrape.com/page/2/";

    //print the quotes here from the return of scraper
    match scraper::scrape(url).await {
        Ok(quotes) => {
            for q in quotes {
                println!("{}\n  -{}\n  Tags: {:?}\n", q.text, q.author, q.tags);
            }
        }
        Err(e) => eprintln!("Error scraping quotes: {}", e),
    }
}
