use crate::data::{SLOW_SET_TITLE, get_extra_markup};
use crate::search::{Excerpt, SearchText, html_text, query_words};
use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
use markdown::mdast::Node;
use rss::{Guid, Item};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::fs;
use std::path::Path;

/// Page descriptions are cut to about the length search engines show.
const DESCRIPTION_LENGTH: usize = 160;

/// Path of the page of the post named `url`, e.g. `/post/the-slow-set`.
/// The one place post links are formatted; the routes in main.rs match it.
#[must_use]
pub fn post_path(url: &str) -> String {
    format!("/post/{url}")
}

#[derive(Clone)]
pub struct Post {
    pub title: String,
    /// The title for search engines and link previews.
    pub search_title: String,
    pub url: String,
    pub published_at: NaiveDateTime,
}

impl Post {
    /// Whether the post's publication time, in Helsinki time, has come by `now`.
    #[must_use]
    pub fn is_published(&self, now: DateTime<Utc>) -> bool {
        self.published_utc()
            .is_some_and(|published_at| published_at <= now)
    }

    /// The post's publication time, given in Helsinki time.
    #[must_use]
    pub fn published_utc(&self) -> Option<DateTime<Utc>> {
        chrono_tz::Europe::Helsinki
            .from_local_datetime(&self.published_at)
            .earliest()
            .map(|published_at| published_at.with_timezone(&Utc))
    }

    /// Path of the post's page, see [`post_path`].
    #[must_use]
    pub fn path(&self) -> String {
        post_path(&self.url)
    }

    /// The post as an RSS item, linking to it under `site_url`.
    #[must_use]
    pub fn to_item(&self, site_url: &str) -> Item {
        let pub_date = chrono_tz::Europe::Helsinki
            .from_local_datetime(&self.published_at)
            .earliest()
            .map(|date| date.to_rfc2822());

        let link = format!("{site_url}{}", self.path());

        Item {
            title: Some(self.title.clone()),
            link: Some(link.clone()),
            description: None,
            author: None,
            categories: Vec::new(),
            comments: None,
            enclosure: None,
            guid: Some(Guid {
                value: link,
                permalink: true,
            }),
            pub_date,
            source: None,
            content: None,
            extensions: BTreeMap::new(),
            itunes_ext: None,
            dublin_core_ext: None,
            atom_ext: None,
        }
    }
}

#[derive(Clone)]
pub struct PostLink {
    pub title: String,
    pub url: String,
}

impl PostLink {
    /// Path of the linked post's page, see [`post_path`].
    #[must_use]
    pub fn path(&self) -> String {
        post_path(&self.url)
    }
}

/// Published posts as (title, place, url, published at in Helsinki time "YYYY-MM-DD HH:MM").
/// The place is where the post is from, with the year, for its title in search
/// engines and link previews: "Do Bigger: Sandy Island Camp 2025". It is empty
/// when the title already says it, or the post isn't from anywhere.
/// Note: The last post is first, so prepend new stories!
#[rustfmt::skip]
const POSTS: &[(&str, &str, &str, &str)] = &[
    // ("The Sword Set", "", "the-sword-set", "2026-08-08 08:08"),
    // ("Chinese Glossary", "", "chinese-glossary", "2026-08-08 08:08"),
    ("Study Your Movements", "Helsinki Workshop 2026", "study-your-movements", "2026-11-16 17:42"),
    ("Don't Think — Just Do", "Sandy Island Camp 2026", "dont-think-just-do", "2026-10-24 15:28"),
    ("Learn by Watching", "La Honda Camp 2026", "learn-by-watching", "2026-10-08 11:41"),
    ("The Slow Set", "", "the-slow-set", "2026-08-18 19:52"),
    ("Come to the Center", "Copenhagen, Lapland and Valsesia 2026", "june-2026", "2026-07-05 22:26"),
    ("Be Aware of Your Body", "Etna Camp 2026", "etna-2026", "2026-05-29 13:17"),
    ("Remember by Yourself", "Palermo and Mèze 2026", "april-2026", "2026-04-30 16:34"),
    ("Take Your Time", "Helsinki and Mariehamn 2026", "march-2026", "2026-03-31 16:21"),
    ("Be a Shadow", "Pyrenees, Helsinki and Florence 2026", "february-2026", "2026-02-28 12:32"),
    ("Do Your Own Way", "Winter Camp in Felton 2026", "january-2026", "2026-02-11 14:27"),
    ("Use Your Mind", "Copenhagen, Helsinki and Mariehamn 2025", "december-2025", "2025-12-14 11:44"),
    ("Practice On Your Own", "Palermo, Arezzo and Città di Castello 2025", "november-2025", "2025-12-03 18:28"),
    ("Don't Stop", "Helsinki Workshop 2025", "october-2025", "2025-10-20 17:55"),
    ("Do Bigger", "Sandy Island Camp 2025", "sandy-2025", "2025-09-23 14:05"),
    ("Always Practice", "La Honda Camp 2025", "la-honda-2025", "2025-09-13 18:08"),
    ("Together", "Mera Camp 2025", "mera-2025", "2025-07-02 10:44"),
    ("Don't Do Anything Extra", "Lapland Camp 2025", "lapland-2025", "2025-06-25 20:25"),
    ("Raise Your Spirit", "Copenhagen Workshop 2025", "may-2025", "2025-06-20 14:22"),
    ("Don't Teach Too Much", "Mèze and Helsinki 2025", "april-2025", "2025-04-17 14:31"),
    ("Pay Attention", "Palermo Workshop 2025", "march-2025", "2025-04-08 09:45"),
    ("Match Your Energy", "Pyrenees and Helsinki 2025", "february-2025", "2025-02-13 09:45"),
    ("Know Your Space", "Winter Camp in Felton 2025", "january-2025", "2025-01-31 17:32"),
    ("It's all about the Body", "Helsinki and Mariehamn 2024", "december-2024", "2024-12-02 17:46"),
    ("Play Tai Chi", "Palermo, Arezzo and Voiron 2024", "november-2024", "2024-11-30 22:02"),
    ("Copenhagen, October 2024", "", "october-2024", "2024-10-23 17:05"),
    ("Sandy Island 2024", "", "sandy-2024", "2024-09-18 15:15"),
    ("Lapland and Mera 2024", "", "june-2024", "2024-06-20 12:21"),
    ("Etna Camp 2024", "", "etna-2024", "2024-05-22 12:02"),
    ("Mèze and Mariehamn, March 2024", "", "march-2024", "2024-04-04 18:22"),
    ("Helsinki and Palermo, February 2024", "", "february-2024", "2024-02-29 21:05"),
    ("Modesto and Vermont 2023", "", "modesto-and-vermont-2023", "2024-01-06 14:45"),
    ("Sandy Island 2023", "", "sandy-2023", "2023-12-12 15:00"),
    ("European Tour 2023", "", "november-2023", "2023-11-10 16:05"),
    ("Bosco Falconeria, Harvest of Catarratto", "", "bosco-harvest-2023", "2023-10-27 17:15"),
];

/// The title for search engines and link previews, with the place.
fn search_title(title: &str, place: &str, url: &str) -> String {
    if url == "the-slow-set" {
        SLOW_SET_TITLE.to_string()
    } else if place.is_empty() {
        title.to_string()
    } else {
        format!("{title}: {place}")
    }
}

fn get_posts() -> Result<Vec<Post>, String> {
    POSTS
        .iter()
        .map(|&(title, place, url, published_at)| {
            let published_at = NaiveDateTime::parse_from_str(published_at, "%Y-%m-%d %H:%M")
                .map_err(|error| {
                    format!("invalid date {published_at:?} for post {url}: {error}")
                })?;
            Ok(Post {
                title: title.into(),
                search_title: search_title(title, place, url),
                url: url.into(),
                published_at,
            })
        })
        .collect()
}

/// Collects the plain text of a markdown node, without formatting.
fn plain_text(node: &Node, text: &mut String) {
    match node {
        Node::Text(t) => text.push_str(&t.value),
        Node::InlineCode(code) => text.push_str(&code.value),
        Node::Break(_) => text.push(' '),
        _ => {
            for child in node.children().into_iter().flatten() {
                plain_text(child, text);
            }
        }
    }
}

/// All text of a markdown document for searching, with descriptions of images
/// and a space after each block, so words of separate paragraphs don't join.
fn document_text(node: &Node, text: &mut String) {
    match node {
        Node::Text(t) => text.push_str(&t.value),
        Node::InlineCode(code) => text.push_str(&code.value),
        Node::Code(code) => text.push_str(&code.value),
        Node::Image(image) => text.push_str(&image.alt),
        _ => {
            for child in node.children().into_iter().flatten() {
                document_text(child, text);
            }
        }
    }
    if matches!(
        node,
        Node::Paragraph(_)
            | Node::Heading(_)
            | Node::ListItem(_)
            | Node::TableCell(_)
            | Node::Code(_)
            | Node::Image(_)
            | Node::Break(_)
    ) {
        text.push(' ');
    }
}

fn first_image(node: &Node) -> Option<&markdown::mdast::Image> {
    match node {
        Node::Image(image) => Some(image),
        _ => node.children()?.iter().find_map(first_image),
    }
}

/// An image shown in a post.
#[derive(Clone)]
pub struct PostImage {
    /// Its URL, e.g. `/static/img/photo.jpg`.
    pub src: String,
    pub alt: String,
    /// Width and height, known for images under `/static/`.
    pub size: Option<(usize, usize)>,
}

/// Shortens text to at most `max` characters, cutting at a word boundary.
fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max - 1).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{}…", cut.trim_end_matches([' ', ',', '.', ';', ':', '-']))
}

/// Returns the first paragraph as a short description, and the first image
/// without its size.
fn summarize(input: &str) -> Result<(Option<String>, Option<PostImage>), String> {
    let tree = markdown::to_mdast(input, &markdown::ParseOptions::default())
        .map_err(|error| error.to_string())?;
    let description = tree.children().into_iter().flatten().find_map(|node| {
        let Node::Paragraph(_) = node else {
            return None;
        };
        let mut text = String::new();
        plain_text(node, &mut text);
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        (!text.is_empty()).then(|| truncate(&text, DESCRIPTION_LENGTH))
    });
    let image = first_image(&tree).map(|image| PostImage {
        src: image.url.clone(),
        alt: image.alt.clone(),
        size: None,
    });
    Ok((description, image))
}

/// Adds the size of each local image (`/static/...`, read from `static_dir`)
/// to its `<img>` tag, so the text doesn't jump while photos load, and lets
/// all but the first image load only when scrolled into view.
fn enhance_images(html: &str, static_dir: &Path) -> Result<String, String> {
    const IMG: &str = "<img src=\"";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    let mut first = true;
    while let Some(start) = rest.find(IMG) {
        out.push_str(&rest[..start]);
        rest = &rest[start + IMG.len()..];
        let src = &rest[..rest.find('"').ok_or("unterminated <img> src")?];
        out.push_str("<img");
        if let Some(path) = src.strip_prefix("/static/") {
            let file = static_dir.join(path);
            let size = imagesize::size(&file)
                .map_err(|error| format!("image {}: {error}", file.display()))?;
            write!(out, r#" width="{}" height="{}""#, size.width, size.height)
                .map_err(|error| error.to_string())?;
        }
        if !first {
            out.push_str(r#" loading="lazy""#);
        }
        first = false;
        out.push_str(r#" src=""#);
    }
    out.push_str(rest);
    Ok(out)
}

/// A Chinese character.
fn is_han(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{20000}'..='\u{3ffff}')
}

/// Marks the Chinese in a post's HTML as Chinese, with the punctuation within
/// it, for screen readers to pronounce and browsers to choose the font. Tags
/// are left as they are, also with Chinese in an image's description.
fn mark_chinese(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find(|c| c == '<' || is_han(c)) {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        if rest.starts_with('<') {
            let end = rest.find('>').map_or(rest.len(), |end| end + 1);
            out.push_str(&rest[..end]);
            rest = &rest[end..];
        } else {
            let is_chinese = |c: char| {
                is_han(c) || matches!(c, '\u{3001}'..='\u{303f}' | '\u{ff01}'..='\u{ff65}')
            };
            let end = rest.find(|c| !is_chinese(c)).unwrap_or(rest.len());
            out.push_str(r#"<span lang="zh">"#);
            out.push_str(&rest[..end]);
            out.push_str("</span>");
            rest = &rest[end..];
        }
    }
    out.push_str(rest);
    out
}

#[derive(Clone)]
pub struct PostPage {
    pub post: Post,
    pub content: String,
    /// The post's text and the extra content under it, for searching.
    pub search_text: SearchText,
    pub description: String,
    /// The first image of the post, for link previews and search results.
    pub image: Option<PostImage>,
    pub previous_link: Option<PostLink>,
    pub next_link: Option<PostLink>,
}

#[derive(Clone)]
pub struct PostRepository {
    pub post_list: Vec<Post>,
    pub post_map: HashMap<String, PostPage>,
}

impl PostRepository {
    /// Loads the posts from `post_dir`. Images they refer to under `/static/`
    /// must exist in `static_dir`.
    pub fn new(post_dir: &Path, static_dir: &Path) -> Result<Self, String> {
        let post_list = get_posts()?;
        let mut post_map: HashMap<String, PostPage> = HashMap::new();
        let mut next_link: Option<PostLink> = None;
        for post in post_list.clone() {
            if let Some(next) = next_link.clone()
                && let Some(next_page) = post_map.get_mut(&next.url)
            {
                next_page.previous_link = Some(PostLink {
                    title: post.title.clone(),
                    url: post.url.clone(),
                });
            }
            let file = post_dir.join(format!("{}.md", post.url));
            let input = fs::read_to_string(&file)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            let content = enhance_images(&mark_chinese(&markdown::to_html(&input)), static_dir)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            let (description, mut image) =
                summarize(&input).map_err(|error| format!("{}: {error}", file.display()))?;
            if let Some(image) = &mut image {
                image.size = image
                    .src
                    .strip_prefix("/static/")
                    .and_then(|path| imagesize::size(static_dir.join(path)).ok())
                    .map(|size| (size.width, size.height));
            }
            let tree = markdown::to_mdast(&input, &markdown::ParseOptions::default())
                .map_err(|error| format!("{}: {error}", file.display()))?;
            let mut text = String::new();
            document_text(&tree, &mut text);
            text.push_str(&html_text(&get_extra_markup(&post.url).into_string()));
            post_map.insert(
                post.url.clone(),
                PostPage {
                    post: post.clone(),
                    content,
                    search_text: SearchText::new(&text),
                    description: description.unwrap_or_else(|| post.title.clone()),
                    image,
                    next_link,
                    previous_link: None,
                },
            );
            next_link = Some(PostLink {
                title: post.title.clone(),
                url: post.url.clone(),
            });
        }
        Ok(PostRepository {
            post_list,
            post_map,
        })
    }

    /// The posts published by `now`, newest first. A post with a later
    /// publication time stays hidden until then.
    pub fn published(&self, now: DateTime<Utc>) -> impl Iterator<Item = &Post> {
        self.post_list
            .iter()
            .filter(move |post| post.is_published(now))
    }

    /// The page of the post named `url`, if it is published by `now`.
    #[must_use]
    pub fn published_page(&self, url: &str, now: DateTime<Utc>) -> Option<&PostPage> {
        self.post_map
            .get(url)
            .filter(|page| page.post.is_published(now))
    }

    /// Posts published by `now` with a word starting with each word of `query`
    /// in their title or text. Those with the words together as a phrase come
    /// first, then those with more of the words in their title, otherwise
    /// newest first.
    #[must_use]
    pub fn search(&self, query: &str, now: DateTime<Utc>) -> Vec<SearchHit<'_>> {
        let words = query_words(query);
        if words.is_empty() {
            return Vec::new();
        }
        let phrase = words.join(" ");
        let mut hits: Vec<((bool, usize), SearchHit)> = self
            .published(now)
            .filter_map(|post| {
                let page = self.post_map.get(&post.url)?;
                let title = SearchText::new(&post.title);
                let in_title = |word: &str| title.contains(word);
                if !words
                    .iter()
                    .all(|word| in_title(word) || page.search_text.contains(word))
                {
                    return None;
                }
                // Around the words as a phrase if they appear together, else the first word.
                let has_phrase = in_title(&phrase) || page.search_text.contains(&phrase);
                let excerpt = page
                    .search_text
                    .excerpt(&phrase)
                    .or_else(|| words.iter().find_map(|word| page.search_text.excerpt(word)));
                let words_in_title = words.iter().filter(|word| in_title(word)).count();
                Some(((has_phrase, words_in_title), SearchHit { post, excerpt }))
            })
            .collect();
        // A stable sort, so posts that rank the same stay newest first.
        hits.sort_by_key(|(rank, _)| std::cmp::Reverse(*rank));
        hits.into_iter().map(|(_, hit)| hit).collect()
    }
}

/// A post found by a search, with an excerpt around the first match in its text.
pub struct SearchHit<'a> {
    pub post: &'a Post,
    pub excerpt: Option<Excerpt>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_the_chinese_of_a_post() {
        assert_eq!(
            mark_chinese("<p>Push hands, 推手 <em>tuīshǒu</em>: 有人若无人。无人若有人。</p>"),
            "<p>Push hands, <span lang=\"zh\">推手</span> <em>tuīshǒu</em>: \
             <span lang=\"zh\">有人若无人。无人若有人。</span></p>"
        );
        let image = r#"<img src="/a.jpg" alt="推手" /> &lt;"#;
        assert_eq!(mark_chinese(image), image);
    }

    #[test]
    fn every_post_file_loads() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let result = PostRepository::new(&root.join("posts"), &root.join("dist"));
        assert!(result.is_ok(), "{:?}", result.err());
    }

    #[test]
    fn search_titles_tell_the_place() {
        assert_eq!(
            search_title("Do Bigger", "Sandy Island Camp 2025", "sandy-2025"),
            "Do Bigger: Sandy Island Camp 2025"
        );
        assert_eq!(
            search_title("Etna Camp 2024", "", "etna-2024"),
            "Etna Camp 2024"
        );
    }

    #[test]
    fn every_post_date_is_valid() -> Result<(), String> {
        for post in get_posts()? {
            // Fails for times skipped when clocks go forward in Helsinki
            assert!(
                post.to_item("https://example.com").pub_date.is_some(),
                "{} has no valid Helsinki time",
                post.url
            );
        }
        Ok(())
    }

    #[test]
    fn summary_uses_first_paragraph_and_image() -> Result<(), String> {
        let input = "![Group](/static/img/group.jpg)\n\nWe *practiced* the `slow set`.\n\nMore.";
        let (description, image) = summarize(input)?;
        assert_eq!(description.as_deref(), Some("We practiced the slow set."));
        let image = image.ok_or("no image")?;
        assert_eq!(
            (image.src.as_str(), image.alt.as_str()),
            ("/static/img/group.jpg", "Group")
        );
        Ok(())
    }

    #[test]
    fn images_get_size_and_lazy_loading() -> Result<(), String> {
        let static_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("dist");
        let html = markdown::to_html(
            "![RSS](/static/img/rss.png)\n\n![Cup](/static/img/kofi-cup.png)\n\n![Ext](https://example.com/a.jpg)",
        );
        let html = enhance_images(&html, &static_dir)?;
        let cup =
            imagesize::size(static_dir.join("img/kofi-cup.png")).map_err(|e| e.to_string())?;
        let rss = imagesize::size(static_dir.join("img/rss.png")).map_err(|e| e.to_string())?;
        assert!(
            html.contains(&format!(
                r#"<img width="{}" height="{}" src="/static/img/rss.png""#,
                rss.width, rss.height
            )),
            "{html}"
        );
        assert!(
            html.contains(&format!(
                r#"<img width="{}" height="{}" loading="lazy" src="/static/img/kofi-cup.png""#,
                cup.width, cup.height
            )),
            "{html}"
        );
        assert!(
            html.contains(r#"<img loading="lazy" src="https://example.com/a.jpg""#),
            "{html}"
        );
        Ok(())
    }

    #[test]
    fn missing_image_is_an_error() {
        let static_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("dist");
        let html = markdown::to_html("![Typo](/static/img/no-such-photo.jpg)");
        assert!(enhance_images(&html, &static_dir).is_err());
    }

    fn repository() -> Result<PostRepository, String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        PostRepository::new(&root.join("posts"), &root.join("dist"))
    }

    fn found(repository: &PostRepository, query: &str) -> Vec<String> {
        repository
            .search(query, Utc::now())
            .iter()
            .map(|hit| hit.post.url.clone())
            .collect()
    }

    #[test]
    fn search_finds_posts_by_text_title_and_extra_content() -> Result<(), String> {
        let posts = repository()?;
        // In the movement names under the post, not in its markdown.
        assert!(found(&posts, "single whip").contains(&"the-slow-set".to_string()));
        // Accents don't matter, and the excerpt keeps them. The phrase ranks first.
        let hits = posts.search("MAN QUAN", Utc::now());
        let hit = hits.first().ok_or("no hit for man quan")?;
        assert_eq!(hit.post.url, "the-slow-set");
        assert_eq!(
            hit.excerpt.as_ref().map(|e| e.matched.as_str()),
            Some("màn quán")
        );
        // Every word must match.
        assert_eq!(
            found(&posts, "single whip qwertyuiop"),
            Vec::<String>::new()
        );
        assert_eq!(found(&posts, ""), Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn scheduled_posts_stay_hidden_until_published() -> Result<(), String> {
        let posts = repository()?;
        let newest = posts.post_list.first().ok_or("no posts")?;
        // A minute before the newest post's time, and at it.
        let at = chrono_tz::Europe::Helsinki
            .from_local_datetime(&newest.published_at)
            .earliest()
            .ok_or("no Helsinki time")?
            .with_timezone(&Utc);
        let before = at - chrono::Duration::minutes(1);

        assert!(!newest.is_published(before) && newest.is_published(at));
        assert!(posts.published(before).all(|post| post.url != newest.url));
        assert_eq!(posts.published(before).count(), posts.post_list.len() - 1);
        assert!(posts.published_page(&newest.url, before).is_none());
        assert!(posts.published_page(&newest.url, at).is_some());
        let query = newest.title.clone();
        assert!(
            !posts
                .search(&query, before)
                .iter()
                .any(|hit| hit.post.url == newest.url)
        );
        assert!(
            posts
                .search(&query, at)
                .iter()
                .any(|hit| hit.post.url == newest.url)
        );
        Ok(())
    }

    #[test]
    fn search_puts_title_matches_first() -> Result<(), String> {
        let posts = repository()?;
        let urls = found(&posts, "slow set");
        assert_eq!(
            urls.first().map(String::as_str),
            Some("the-slow-set"),
            "{urls:?}"
        );
        assert!(urls.len() > 1, "{urls:?}");
        Ok(())
    }

    #[test]
    fn long_description_is_cut_at_a_word() {
        let text = "word ".repeat(50);
        let description = truncate(text.trim(), DESCRIPTION_LENGTH);
        assert!(description.chars().count() <= DESCRIPTION_LENGTH);
        assert!(description.ends_with("word…"), "{description}");
    }

    #[test]
    fn post_urls_are_unique() -> Result<(), String> {
        let posts = get_posts()?;
        let mut seen = std::collections::HashSet::new();
        for post in &posts {
            assert!(seen.insert(&post.url), "duplicate post url {}", post.url);
        }
        Ok(())
    }

    #[test]
    fn posts_are_sorted_newest_first() -> Result<(), String> {
        let posts = get_posts()?;
        for pair in posts.windows(2) {
            assert!(
                pair[0].published_at > pair[1].published_at,
                "{} must be newer than {}",
                pair[0].url,
                pair[1].url
            );
        }
        Ok(())
    }
}
