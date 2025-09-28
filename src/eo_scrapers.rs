use regex::Regex;
use reqwest::blocking::get;
use scraper::{Html, Selector};

pub fn get_episode_links() -> Vec<String> {
    let mut page = 1;
    let mut episode_links: Vec<String> = Vec::new();
    let mut contains_next_page = true;

    while contains_next_page && page <= 3 {
        // TODO remove page number condition
        let (page_episode_links, next_page_exists) = get_page_links(page);
        contains_next_page = next_page_exists;

        episode_links.extend(page_episode_links);
        page += 1;
    }
    episode_links
}

fn get_page_links(page: i32) -> (Vec<String>, bool) {
    let url = format!("https://entitled-opinions.com/episodes/page/{}", page);
    let response = get(url);
    let html_content = response.unwrap().text().unwrap();
    let document = Html::parse_document(&html_content);

    let li_selector = Selector::parse("li").unwrap();
    let a_selector = Selector::parse("a").unwrap();

    let mut li_count = 0;

    let mut page_links: Vec<String> = Vec::new();
    for li in document.select(&li_selector) {
        for a in li.select(&a_selector) {
            if let Some(href) = a.value().attr("href") {
                page_links.push(href.to_string());
            }
        }
        li_count += 1;
    }

    let re = Regex::new(r"\d{4}/\d{2}/\d{2}").unwrap();
    let page_episode_links = page_links.into_iter().filter(|s| re.is_match(s)).collect();

    let next_page_exists = html_content
        .contains(format!("https://entitled-opinions.com/episodes/page/{}", page + 1).as_str());

    (page_episode_links, next_page_exists)
}
