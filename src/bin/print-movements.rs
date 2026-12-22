//! Prints the movements of a set with where they start in its video, as
//! chapters for the video's description on `YouTube`:
//!
//!   cargo run --bin print-movements ../wayfarer-content/posts/the-slow-set.toml
use std::io::Write;
use std::path::Path;
use taichiwayfarer::extra::Extra;

fn main() -> Result<(), String> {
    let file = std::env::args()
        .nth(1)
        .ok_or("give the post's TOML file, e.g. posts/the-slow-set.toml")?;
    let extra = Extra::load(Path::new(&file))?;
    let movements = extra
        .movements
        .ok_or(format!("{file} has no [movements]"))?;
    let mut out = std::io::stdout().lock();
    for (i, [time, characters, pinyin, name]) in movements.names.iter().enumerate() {
        writeln!(out, "{time} {}. {characters} - {pinyin} - {name}", i + 1)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}
