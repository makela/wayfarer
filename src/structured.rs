//! Structured data (schema.org, JSON-LD) for search engines: who wrote a
//! post and when, and the movements in the slow set's video. The JSON is
//! written by hand, as its shapes are small and fixed.

use crate::extra::Video;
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

/// The video of a set on the post's page at `url`, with each movement as a
/// part of it. A part's address has its time, from which the page starts the
/// video (`?t=`, see video.js). Its title and description are the post's for
/// search engines.
fn video(page: &PostPage, video: &Video, url: &str) -> String {
    let parts = page.extra.chapters();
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
        string(&page.post.search_title),
        string(
            page.post
                .search_description
                .as_deref()
                .unwrap_or(&page.description)
        ),
        string(&format!(
            "https://i.ytimg.com/vi/{}/maxresdefault.jpg",
            video.id
        )),
        string(&video.uploaded),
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
        page.post.published_at.strftime("%Y-%m-%d"),
        string(&format!("{site_url}/about")),
        string(&url),
    );
    html! {
        script type="application/ld+json" { (PreEscaped(article)) }
        @if let Some(set) = &page.extra.video {
            script type="application/ld+json" { (PreEscaped(video(page, set, &url))) }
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
    fn every_movement_is_a_part_of_the_video() -> Result<(), String> {
        let posts = crate::posts::tests::sample_posts()?;
        let page = posts.post_map.get("the-slow-set").ok_or("no slow set")?;
        let set = page.extra.video.as_ref().ok_or("no video")?;
        let json = video(page, set, "https://example.test");
        assert_eq!(json.matches(r#""@type":"Clip""#).count(), 5);
        assert!(json.contains(
            r#"{"@type":"Clip","name":"4. Single Whip","startOffset":47,"endOffset":65,"url":"https://example.test?t=47"}"#
        ));
        // The last until the end of the video.
        assert!(
            json.contains(r#""startOffset":65,"endOffset":1801,"#),
            "{json}"
        );
        Ok(())
    }
}
