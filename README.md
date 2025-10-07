# Quotes Scraper in Rust 

A simple Rust project to learn **web scraping**!  
This project is for learning rust. 
This scraper fetches quotes, authors, and tags from [https://quotes.toscrape.com](https://quotes.toscrape.com).

---

## Features

- Scrapes **quote text**, **author**, and **tags** from the website.
- Built with **Rust** using:
  - [`reqwest`](https://crates.io/crates/reqwest) for HTTP requests
  - [`scraper`](https://crates.io/crates/scraper) for HTML parsing
- Fully async using [`tokio`](https://crates.io/crates/tokio)
- Modular structure with `scraper.rs` handling scraping logic
- Learn **selectors, loops, and async programming** in Rust

--- 

## Project Structure

```
src/
├── main.rs # Entry point: runs the scraper and prints output
└── scraper.rs # Contains scraping logic (Quote struct + scrape_quotes function)

```
---

## How it works? 


```
[HTTP GET Request] --> [HTML Response] --> [Parse DOM] --> [Select Elements] --> [Extract Data] --> [Print/Return Quotes] 

```


--- 
