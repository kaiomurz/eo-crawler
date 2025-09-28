// use regex::Regex;
// use reqwest::blocking::get;
// use scraper::{Html, Selector};
fn main() {
    let text = "A conversation about Carl Jung, the Red Book, and Jung’s descent into the unconscious with Laura Wittman, Associate Professor of French and Italian at Stanford University. Songs in this episode: “Into the Night” by Julee Cruise, and “End of the Night” by The Doors.";
    let split_text = text.split("Songs in this episode: ");
    let songs_text = split_text.to_owned().nth(1).unwrap();
    let songs = songs_text.split(", and ");
    let first = songs.to_owned().nth(0).unwrap();
    let second = songs.to_owned().nth(1).unwrap();
    let (first_song, first_artist) = get_song_artist(first);
    println!("{} {}", first_song, first_artist);
    let (second_song, second_artist) = get_song_artist(second);
    println!("{} {}", second_song, second_artist);

    // println!("{} ", first_song_str);
}

fn get_song_artist(first: &str) -> (String, String) {
    let split_song_artist = first.split(" by ");
    let song_str = split_song_artist.to_owned().nth(0).unwrap().to_owned();
    // let first_song = first_song_str[1..first_song_str.len() - 1].to_owned();
    let song = song_str
        .chars()
        .skip(1)
        .take(song_str.chars().count() - 2)
        .collect::<String>();
    let artist = split_song_artist.to_owned().nth(1).unwrap().to_owned();
    (song, artist)
}
