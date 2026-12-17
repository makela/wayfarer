//! Structured data (schema.org, JSON-LD) for search engines: who wrote a
//! post and when, and the movements in the slow set's video. The JSON is
//! written by hand, as its shapes are small and fixed.

use crate::data::{self, SetVideo};
use crate::posts::PostPage;
use maud::{Markup, PreEscaped, html};
use std::fmt::Write as _;

/// JSON string literal. `<`, `>` and `&` are escaped too, so that the result
/// is safe inside a `<script>` element.
fn string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() || matches!(c, '<' | '>' | '&') => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The seconds of a time in a video, "MM:SS".
fn seconds(time: &str) -> Option<u32> {
    let (minutes, seconds) = time.split_once(':')?;
    Some(minutes.parse::<u32>().ok()? * 60 + seconds.parse::<u32>().ok()?)
}

/// The video of a set, with each movement as a part of it. A part's address
/// has its time, from which the page starts the video (`?t=`, see video.js).
fn video(video: &SetVideo, url: &str) -> String {
    let parts: Vec<(u32, &str)> = video
        .names
        .iter()
        .filter_map(|&(time, _, _, name)| Some((seconds(time)?, name)))
        .collect();
    let clips: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(i, &(start, name))| {
            let end = parts.get(i + 1).map_or(video.seconds, |next| next.0);
            format!(
                r#"{{"@type":"Clip","name":{},"startOffset":{start},"endOffset":{end},"url":{}}}"#,
                string(&format!("{}. {name}", i + 1)),
                string(&format!("{url}?t={start}")),
            )
        })
        .collect();
    format!(
        r#"{{"@context":"https://schema.org","@type":"VideoObject","name":{},"description":{},"thumbnailUrl":{},"uploadDate":{},"duration":"PT{}S","embedUrl":{},"hasPart":[{}]}}"#,
        string(video.title),
        string(video.description),
        string(&format!(
            "https://i.ytimg.com/vi/{}/maxresdefault.jpg",
            video.id
        )),
        string(video.uploaded),
        video.seconds,
        string(&format!("https://www.youtube.com/embed/{}", video.id)),
        clips.join(","),
    )
}

/// The structured data of a post's page on the site at `site_url`.
#[must_use]
pub fn post(page: &PostPage, site_url: &str) -> Markup {
    let url = format!("{site_url}{}", page.post.path());
    let image = page
        .image
        .as_ref()
        .filter(|image| image.src.starts_with('/'))
        .map(|image| {
            format!(
                r#","image":{}"#,
                string(&format!("{site_url}{}", image.src))
            )
        })
        .unwrap_or_default();
    let article = format!(
        r#"{{"@context":"https://schema.org","@type":"BlogPosting","headline":{},"datePublished":"{}","author":{{"@type":"Person","name":"Timo","url":{}}},"mainEntityOfPage":{}{image}}}"#,
        string(&page.post.title),
        page.post.published_at.format("%Y-%m-%d"),
        string(&format!("{site_url}/about")),
        string(&url),
    );
    html! {
        script type="application/ld+json" { (PreEscaped(article)) }
        @if let Some(set) = data::set_video(&page.post.url) {
            script type="application/ld+json" { (PreEscaped(video(&set, &url))) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_are_safe_in_a_script() {
        assert_eq!(
            string("</script>\"&\n"),
            r#""\u003c/script\u003e\"\u0026\u000a""#
        );
    }

    #[test]
    fn every_movement_is_a_part_of_the_video() {
        let set = data::set_video("the-slow-set").map(|set| video(&set, "https://example.test"));
        let json = set.unwrap_or_default();
        assert_eq!(json.matches(r#""@type":"Clip""#).count(), 89);
        assert!(json.contains(
            r#"{"@type":"Clip","name":"4. Single Whip","startOffset":47,"endOffset":65,"url":"https://example.test?t=47"}"#
        ));
        let mut last = 0;
        for (time, ..) in data::get_slow_set_names() {
            let start = seconds(time);
            assert!(start.is_some_and(|start| start >= last), "{time}");
            last = start.unwrap_or_default();
        }
        assert!(last < 1801);
    }
}
