//! The extra content under a post, from the TOML file next to its markdown,
//! `posts/<url>.toml` in the content: the movements of a set and its video,
//! or a glossary of terms and proverbs.

use crate::assets;
use maud::{Markup, html};
use serde::Deserialize;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extra {
    /// The video of a set, shown above its movements.
    pub video: Option<Video>,
    pub movements: Option<Movements>,
    /// Groups of terms, one after the other.
    #[serde(default)]
    pub glossary: Vec<Terms>,
    pub proverbs: Option<Terms>,
}

/// A video on `YouTube`, as search engines want to know it. Its title and
/// description are the post's for search engines.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Video {
    /// Its id, as in `youtube.com/watch?v=<id>`.
    pub id: String,
    /// When it was published, e.g. "2026-08-18T09:45:59-07:00".
    pub uploaded: String,
    /// Its length in seconds.
    pub seconds: u32,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Movements {
    pub title: String,
    /// Each as [where it starts in the video "MM:SS", or "" without a
    /// video, Chinese, pinyin, English].
    pub names: Vec<[String; 4]>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terms {
    pub title: String,
    /// Each as [Chinese, pinyin, English].
    pub terms: Vec<[String; 3]>,
}

/// The seconds of a time in a video, "MM:SS".
#[must_use]
pub fn seconds(time: &str) -> Option<u32> {
    let (minutes, seconds) = time.split_once(':')?;
    let seconds = seconds
        .parse::<u32>()
        .ok()
        .filter(|&seconds| seconds < 60)?;
    Some(minutes.parse::<u32>().ok()? * 60 + seconds)
}

impl Extra {
    /// Reads `file`. A post without one has no extra content.
    pub fn load(file: &Path) -> Result<Self, String> {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Extra::default()),
            Err(error) => return Err(format!("{}: {error}", file.display())),
        };
        let extra: Extra =
            toml::from_str(&text).map_err(|error| format!("{}: {error}", file.display()))?;
        extra
            .check()
            .map_err(|error| format!("{}: {error}", file.display()))?;
        Ok(extra)
    }

    /// With a video, every movement starts in it, each after the one before.
    fn check(&self) -> Result<(), String> {
        let (Some(video), Some(movements)) = (&self.video, &self.movements) else {
            return Ok(());
        };
        let mut last = 0;
        for [time, .., name] in &movements.names {
            let start =
                seconds(time).ok_or(format!("{name}: start {time:?} is not MM:SS in the video"))?;
            if start < last || start >= video.seconds {
                return Err(format!(
                    "{name}: starts at {time}, before the movement before it or after the video's {} seconds",
                    video.seconds
                ));
            }
            last = start;
        }
        Ok(())
    }

    /// The movements with where they start in the video, in seconds.
    #[must_use]
    pub fn chapters(&self) -> Vec<(u32, &str)> {
        self.movements
            .iter()
            .flat_map(|movements| &movements.names)
            .filter_map(|[time, .., name]| Some((seconds(time)?, name.as_str())))
            .collect()
    }

    /// The content under the post. Chinese text is marked as such, so screen
    /// readers pronounce it as Chinese and browsers pick Chinese forms of the
    /// characters.
    #[must_use]
    pub fn markup(&self) -> Markup {
        html! {
            @if let Some(video) = &self.video {
                div .video data-video-id=(video.id) {
                    // Without JavaScript; the script replaces it with the consent box or the video.
                    a .video-fallback href=(format!("https://www.youtube.com/watch?v={}", video.id)) {
                        "Watch the video on YouTube"
                    }
                }
                script async src=(assets::url(assets::VIDEO_SCRIPT)) {}
            }
            @if let Some(movements) = &self.movements {
                div .names-of-set {
                    div .full { h3 { (movements.title) } }
                    @for (i, [_, characters, pinyin, name]) in movements.names.iter().enumerate() {
                        div .index { (format!("{}.", i + 1)) }
                        (term(characters, pinyin, name))
                    }
                }
            }
            @if !self.glossary.is_empty() {
                div .names-of-set {
                    @for group in &self.glossary {
                        div .full {
                            h3 { (group.title) }
                        }
                        @for [characters, pinyin, translation] in &group.terms {
                            (term(characters, pinyin, translation))
                        }
                    }
                }
            }
            @if let Some(proverbs) = &self.proverbs {
                div .proverbs {
                    div { h3 { (proverbs.title) } }
                    @for [characters, pinyin, translation] in &proverbs.terms {
                        (term(characters, pinyin, translation))
                    }
                }
            }
        }
    }
}

fn term(characters: &str, pinyin: &str, english: &str) -> Markup {
    html! {
        div .characters lang="zh" { (characters) }
        div .pinyin lang="zh-Latn-pinyin" { (pinyin) }
        div .english { (english) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extra(text: &str) -> Result<Extra, String> {
        let extra: Extra = toml::from_str(text).map_err(|error| error.to_string())?;
        extra.check().map(|()| extra)
    }

    const SET: &str = r#"
        [video]
        id = "abc"
        uploaded = "2026-08-18T09:45:59-07:00"
        seconds = 60

        [movements]
        title = "Movements"
        names = [
          ["00:00", "预备式", "Yùbèi shì", "Preparation"],
          ["00:47", "单鞭", "Dān biān", "Single Whip"],
        ]
    "#;

    #[test]
    fn movements_start_in_their_video_in_order() -> Result<(), String> {
        assert_eq!(
            extra(SET)?.chapters(),
            [(0, "Preparation"), (47, "Single Whip")]
        );
        for (from, to) in [
            ("00:47", "01:47"),
            ("00:47", "0:47:00"),
            ("00:47", "00:61"),
            ("\"00:00\"", "\"00:48\""),
        ] {
            assert!(extra(&SET.replacen(from, to, 1)).is_err(), "{to}");
        }
        // Without a video, no times are needed.
        let names = SET.split_once("[movements]").map_or("", |(_, names)| names);
        let without = format!("[movements]{}", names.replace("00:47", ""));
        assert_eq!(extra(&without)?.chapters(), [(0, "Preparation")]);
        Ok(())
    }

    #[test]
    fn misspelled_keys_are_errors() {
        assert!(extra(&SET.replace("uploaded", "upload")).is_err());
        assert!(extra("[proverb]\ntitle = \"P\"\nterms = []").is_err());
        assert!(extra("[[glossary]]\ntitle = \"G\"\nterms = [[\"a\", \"b\"]]").is_err());
    }

    #[test]
    fn a_post_without_a_file_has_nothing_under_it() -> Result<(), String> {
        let extra = Extra::load(Path::new("/no/such/post.toml"))?;
        assert_eq!(extra.markup().into_string(), "");
        Ok(())
    }
}
