use regex::Regex;
use scraper::{Html, Selector};
use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::{Write, stdin};
use std::process::Command;
use std::str;
use std::{thread, time::Duration};

/// gets episode page links listed on the [Entitled Opinions](https://entitled-opinions.com/) website
pub fn get_episode_links() {
    let mut page = 1;
    let mut contains_next_page = true;
    let links_file_name = "song_links.csv";

    // add && page <= n for incremental extracts
    while contains_next_page {
        // TODO remove page number condition
        println!("\n\npage: {page}\n\n");
        let (page_episode_links, next_page_exists) = get_page_links(page);
        let _ = save_links(links_file_name, page_episode_links.clone());

        thread::sleep(Duration::from_secs(3));

        contains_next_page = next_page_exists;

        page += 1;
    }
}

/// Gets episode page links from a specific page of the [Entitled Opinions](https://entitled-opinions.com/) website
fn get_page_links(page: i32) -> (Vec<String>, bool) {
    let url = if page == 1 {
        "https://entitled-opinions.com/episodes/".to_string()
    } else {
        format!("https://entitled-opinions.com/episodes/page/{}/", page)
    };

    println!("\n\n{url}");

    let curl_args = vec!["-X", "GET", "-H", "Accept: application/json", &url];

    let output = Command::new("curl")
        .args(&curl_args)
        .output()
        .expect("error in output");

    let html_content = str::from_utf8(&output.stdout).expect("error in stdout");
    let document = Html::parse_document(html_content);

    let li_selector = Selector::parse("li").unwrap();
    let a_selector = Selector::parse("a").unwrap();

    let mut page_links: Vec<String> = Vec::new();
    for li in document.select(&li_selector) {
        for a in li.select(&a_selector) {
            if let Some(href) = a.value().attr("href") {
                page_links.push(href.to_string());
            }
        }
    }

    let re = Regex::new(r"\d{4}/\d{2}/\d{2}").unwrap();
    let page_episode_links =
        remove_duplicates(page_links.into_iter().filter(|s| re.is_match(s)).collect());

    let next_page_exists = html_content
        .contains(format!("https://entitled-opinions.com/episodes/page/{}", page + 1).as_str());

    (page_episode_links, next_page_exists)
}

/// function to save song links to csv, with one column only.
/// needs to be extended to save other formats.
fn save_links(output_file_name: &'static str, links: Vec<String>) -> Result<(), std::io::Error> {
    let mut file = OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .open(output_file_name)?;
    for link in links {
        writeln!(file, "{}", link)?;
    }
    file.flush()?;
    Ok(())
}

fn remove_duplicates(mut page_links: Vec<String>) -> Vec<String> {
    let page_links_set: HashSet<_> = page_links.drain(..).collect();
    page_links.extend(page_links_set);
    page_links
}
