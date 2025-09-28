mod eo_scrapers;

use eo_scrapers::get_episode_links;

fn main() {
    let episode_links = get_episode_links();
    println!("{} episode links retrieved", episode_links.len())
}
