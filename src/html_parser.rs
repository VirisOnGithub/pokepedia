use scraper::{Html, Selector};

use crate::Logger;

pub trait HtmlParser {
    fn image(&self, selector: &str) -> Option<(String, Vec<u8>)>;
    fn text(&self, selector: &str) -> Option<String>;
    fn texts(&self, selector: &str) -> Option<Vec<String>>;
    fn hrefs(&self, selector: &str) -> Option<Vec<String>>;
}

impl HtmlParser for Html {
    fn image(&self, selector: &str) -> Option<(String, Vec<u8>)> {
        let image_select = Selector::parse(selector).ok()?;
        let image_url = self
            .select(&image_select)
            .next()
            .and_then(|img| img.value().attr("src"))
            .map(|src| {
                if src.starts_with("//") {
                    format!("https:{}", src)
                } else if src.starts_with("http") {
                    src.to_string()
                } else {
                    format!("https://www.pokepedia.fr{}", src)
                }
            })
            .unwrap_or_default();
        let parser_logger = Logger::new("parser");
        parser_logger.log(format!("image_url = {:?}", image_url));
        let image_bytes = if image_url.is_empty() {
            None
        } else {
            match reqwest::blocking::Client::new()
            .get(&image_url)
            .header("User-Agent", "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .header("Referer", "https://www.pokepedia.fr/")
            .send()
        {
            Ok(resp) => {
                parser_logger.log(format!("image response status: {}", resp.status()));
                match resp.bytes() {
                    Ok(b) => {
                        parser_logger.log(format!("image bytes received: {}", b.len()));
                        Some(b.to_vec())
                    }
                    Err(e) => {
                        parser_logger.log(format!("failed to read image bytes: {}", e));
                        None
                    }
                }
            }
            Err(e) => {
                parser_logger.log(format!("image download error: {:#?}", e));
                None
            }
        }
        };
        Some((image_url, image_bytes.unwrap_or_default()))
    }

    fn text(&self, selector: &str) -> Option<String> {
        let text_select = Selector::parse(selector).ok()?;
        self.select(&text_select)
            .next()
            .map(|elem| elem.text().collect::<Vec<_>>().join(" ").trim().to_string())
    }

    fn texts(&self, selector: &str) -> Option<Vec<String>> {
        let text_select = Selector::parse(selector).ok()?;
        Some(
            self.select(&text_select)
                .map(|elem| elem.text().collect::<Vec<_>>().join(" ").trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
        )
    }

    fn hrefs(&self, selector: &str) -> Option<Vec<String>> {
        let link_select = Selector::parse(selector).ok()?;
        Some(
            self.select(&link_select)
                .filter_map(|elem| elem.value().attr("href").map(|h| h.to_string()))
                .collect(),
        )
    }
}
