EO site
- [x] get all the episode links. 
  - [ ] Store links in csv file after every page scrape
- [ ] Visit links multithread and get song:artist pairs
- [ ] Save song artist pairs to csv
- [ ] flag for full or n pages
- [ ] refactor to use sets instead of vector to prevent duplicates



Spotify API
https://developer.spotify.com/documentation/web-api/reference/add-tracks-to-playlist
Add track to playlist. For each track (multithreaded):
- Get track id 
  - search for track
  - select the most popular one that matches the artist
  - add track-id to csv
- add track_ids to playlist

Aspirational
- check links file for last episode date and only scrape from latest to that date


https://entitled-opinions.com/episodes/page/6 - with formatting
https://entitled-opinions.com/episodes/page/6/ - without formatting