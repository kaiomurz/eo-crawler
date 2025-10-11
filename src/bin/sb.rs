use std::process::Command;
use std::str;

fn main() {
    let url = "https://entitled-opinions.com/episodes/";
    // let url = "https://entitled-opinions.com/episodes/";
    let curl_args = vec!["-X", "GET", "-H", "Accept: application/json", url];

    let output = Command::new("curl")
        .args(&curl_args)
        .output()
        .expect("error in output");

    let stdout = str::from_utf8(&output.stdout).expect("error in stdout");
    println!("{}", stdout)
}

// use regex::Regex;
// use reqwest::blocking::get;
// use scraper::{Html, Selector};
// fn main() {
//     let html = r#"
//         <div class="entry-content wp-block-post-content is-layout-flow wp-block-post-content-is-layout-flow">
//             <p>A conversation about the uses and abuses of action in the history of philosophy and contemporary society with Grant Dowling. Songs in this episode: “Silence Must Be Heard” by Enigma, and “Easy Does It” by Supertramp.</p>
//             <p>Second paragraph text here.</p>
//         </div>
//     "#;

//     let podcast_details = extract_podcast_details(html).unwrap();

//     println!("{}", podcast_details)
// }

// fn extract_podcast_details(html: &'static str) -> Option<String> {
//     let document = Html::parse_document(html);
//     let div_selector = Selector::parse("div.entry-content.wp-block-post-content.is-layout-flow.wp-block-post-content-is-layout-flow").unwrap();
//     let p_selector = Selector::parse("p:first-child").unwrap();

//     if let Some(div) = document.select(&div_selector).next() {
//         if let Some(p_element) = div.select(&p_selector).next() {
//             // return Some(p_element.inner_html());
//             return Some(p_element.text().collect::<Vec<_>>().join(""));
//         } else {
//             println!("no paragraph found");
//             None
//         }
//     } else {
//         println!("no relavant div found");
//         None
//     }
// }
