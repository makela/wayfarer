use crate::extra::Extra;
use crate::search::{Excerpt, SearchText, html_text, query_words};
use jiff::{
    Timestamp,
    civil::DateTime,
    tz::{AmbiguousOffset, TimeZone},
};
use markdown::mdast::Node;
use maud::Markup;
use rss::{Guid, Item};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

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
    /// The description for search engines and link previews, if not the
    /// first paragraph.
    pub search_description: Option<String>,
    pub url: String,
    pub published_at: DateTime,
}

/// The time zone of the posts' times, by the system's time zones, which are
/// updated with the system, or without them, by those built in.
static HELSINKI: LazyLock<TimeZone> = LazyLock::new(|| {
    TimeZone::get("Europe/Helsinki").unwrap_or_else(|error| {
        tracing::error!(%error, "No Helsinki time: the posts' times are taken as UTC");
        TimeZone::UTC
    })
});

impl Post {
    /// Whether the post's publication time, in Helsinki time, has come by `now`.
    #[must_use]
    pub fn is_published(&self, now: Timestamp) -> bool {
        self.published_utc()
            .is_some_and(|published_at| published_at <= now)
    }

    /// The post's publication time, given in Helsinki time.
    #[must_use]
    pub fn published_utc(&self) -> Option<Timestamp> {
        let time = HELSINKI.to_ambiguous_timestamp(self.published_at);
        match time.offset() {
            // Skipped, when clocks go forward
            AmbiguousOffset::Gap { .. } => None,
            // The first of the two, when they go back
            _ => time.earlier().ok(),
        }
    }

    /// Path of the post's page, see [`post_path`].
    #[must_use]
    pub fn path(&self) -> String {
        post_path(&self.url)
    }

    /// The post as an RSS item, linking to it under `site_url`.
    #[must_use]
    pub fn to_item(&self, site_url: &str) -> Item {
        let pub_date = self.published_utc().map(|date| {
            date.to_zoned_datetime(HELSINKI.clone())
                .strftime("%a, %-d %b %Y %H:%M:%S %z")
                .to_string()
        });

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

/// A post as `posts.toml` in the content lists it, see the README.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    title: String,
    /// Where the post is from, with the year, for its title in search engines
    /// and link previews: "Do Bigger: Sandy Island Camp 2025". None when the
    /// title already says it, or the post isn't from anywhere.
    #[serde(default)]
    place: String,
    /// Its name in its address and of its files: `/post/<url>`, `posts/<url>.md`.
    url: String,
    /// When it's published, in Helsinki time, "YYYY-MM-DD HH:MM".
    published: String,
    /// A title for search engines in place of the title and the place.
    search_title: Option<String>,
    /// A description for search engines in place of the first paragraph.
    search_description: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    #[serde(default)]
    post: Vec<Entry>,
}

/// The title for search engines and link previews, with the place.
fn search_title(title: &str, place: &str) -> String {
    if place.is_empty() {
        title.to_string()
    } else {
        format!("{title}: {place}")
    }
}

/// The posts of `posts.toml`, as `text`: newest first, each name once, made
/// of a-z, 0-9 and dashes, and each time one that Helsinki has.
fn parse_list(text: &str) -> Result<Vec<Post>, String> {
    let list: List = toml::from_str(text).map_err(|error| error.to_string())?;
    let mut urls = HashSet::new();
    let mut posts: Vec<Post> = Vec::new();
    for entry in list.post {
        let url = entry.url;
        let valid_name = !url.is_empty()
            && url
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !valid_name {
            return Err(format!(
                "post {url:?}: use only a-z, 0-9 and dashes in its url"
            ));
        }
        if !urls.insert(url.clone()) {
            return Err(format!("post {url}: listed twice"));
        }
        let published_at =
            DateTime::strptime("%Y-%m-%d %H:%M", &entry.published).map_err(|error| {
                format!(
                    "post {url}: published {:?} is not \"YYYY-MM-DD HH:MM\": {error}",
                    entry.published
                )
            })?;
        let post = Post {
            search_title: entry
                .search_title
                .unwrap_or_else(|| search_title(&entry.title, &entry.place)),
            title: entry.title,
            search_description: entry.search_description,
            url,
            published_at,
        };
        // Times skipped when clocks go forward in Helsinki
        if post.published_utc().is_none() {
            return Err(format!(
                "post {}: published {} is a time that Helsinki skips",
                post.url, post.published_at
            ));
        }
        if let Some(newer) = posts.last()
            && newer.published_at <= post.published_at
        {
            return Err(format!(
                "post {}: list it after {}, which is older: newest first",
                post.url, newer.url
            ));
        }
        posts.push(post);
    }
    Ok(posts)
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

/// The addresses of the local photos in a markdown document, `/static/img/...`.
fn local_photos(node: &Node, photos: &mut Vec<String>) {
    if let Node::Image(image) = node
        && image.url.starts_with("/static/img/")
    {
        photos.push(image.url.clone());
    }
    for child in node.children().into_iter().flatten() {
        local_photos(child, photos);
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

/// Where the site's static files and the photos of the posts are.
pub struct Files<'a> {
    /// The site's own, served under `/static/`.
    pub static_dir: &'a Path,
    /// The posts, their list and their photos, which are served under
    /// `/static/img/` too, if the site has no picture of the same name.
    pub content_dir: &'a Path,
}

impl Files<'_> {
    /// The file of a local image, e.g. `/static/img/photo.jpg`; none for an
    /// image on another site.
    #[must_use]
    pub fn image(&self, src: &str) -> Option<PathBuf> {
        let path = src.strip_prefix("/static/")?;
        let file = self.static_dir.join(path);
        if !file.exists() && path.starts_with("img/") {
            return Some(self.content_dir.join(path));
        }
        Some(file)
    }
}

/// Adds the size of each local image (see [`Files::image`]) to its `<img>`
/// tag, so the text doesn't jump while photos load, and lets all but the
/// first image load only when scrolled into view.
fn enhance_images(html: &str, files: &Files) -> Result<String, String> {
    const IMG: &str = "<img src=\"";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    let mut first = true;
    while let Some(start) = rest.find(IMG) {
        out.push_str(&rest[..start]);
        rest = &rest[start + IMG.len()..];
        let src = &rest[..rest.find('"').ok_or("unterminated <img> src")?];
        out.push_str("<img");
        if let Some(file) = files.image(src) {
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
    /// The local photos it shows, as `/static/img/photo.jpg`.
    pub photos: Vec<String>,
    pub previous_link: Option<PostLink>,
    pub next_link: Option<PostLink>,
    /// The content under the post, such as the movements of a set.
    pub extra: Extra,
    /// The same as shown.
    pub extra_markup: Markup,
}

#[derive(Clone)]
pub struct PostRepository {
    pub post_list: Vec<Post>,
    pub post_map: HashMap<String, PostPage>,
}

impl PostRepository {
    /// Loads the posts listed in `posts.toml` of the content directory, with
    /// their markdown and extra content from `posts/` there. Images they show
    /// must exist, see [`Files::image`].
    pub fn new(files: &Files) -> Result<Self, String> {
        let list = files.content_dir.join("posts.toml");
        let post_list = fs::read_to_string(&list)
            .map_err(|error| error.to_string())
            .and_then(|text| parse_list(&text))
            .map_err(|error| format!("{}: {error}", list.display()))?;
        let post_dir = files.content_dir.join("posts");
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
            let content = enhance_images(&mark_chinese(&markdown::to_html(&input)), files)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            let (description, mut image) =
                summarize(&input).map_err(|error| format!("{}: {error}", file.display()))?;
            if let Some(image) = &mut image {
                image.size = files
                    .image(&image.src)
                    .and_then(|file| imagesize::size(file).ok())
                    .map(|size| (size.width, size.height));
            }
            let tree = markdown::to_mdast(&input, &markdown::ParseOptions::default())
                .map_err(|error| format!("{}: {error}", file.display()))?;
            let mut text = String::new();
            document_text(&tree, &mut text);
            let mut photos = Vec::new();
            local_photos(&tree, &mut photos);
            let extra = Extra::load(&post_dir.join(format!("{}.toml", post.url)))?;
            let extra_markup = extra.markup();
            text.push_str(&html_text(&extra_markup.clone().into_string()));
            post_map.insert(
                post.url.clone(),
                PostPage {
                    post: post.clone(),
                    content,
                    search_text: SearchText::new(&text),
                    description: description.unwrap_or_else(|| post.title.clone()),
                    image,
                    photos,
                    next_link,
                    previous_link: None,
                    extra,
                    extra_markup,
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
    pub fn published(&self, now: Timestamp) -> impl Iterator<Item = &Post> {
        self.post_list
            .iter()
            .filter(move |post| post.is_published(now))
    }

    /// The page of the post named `url`, if it is published by `now`.
    #[must_use]
    pub fn published_page(&self, url: &str, now: Timestamp) -> Option<&PostPage> {
        self.post_map
            .get(url)
            .filter(|page| page.post.is_published(now))
    }

    /// Whether a post published by `now` shows the photo at `src`, e.g.
    /// `/static/img/photo.jpg`. Until then, a post's photos aren't shown
    /// either.
    #[must_use]
    pub fn shows_photo(&self, src: &str, now: Timestamp) -> bool {
        self.published(now).any(|post| {
            self.post_map
                .get(&post.url)
                .is_some_and(|page| page.photos.iter().any(|photo| photo == src))
        })
    }

    /// Posts published by `now` with a word starting with each word of `query`
    /// in their title or text. Those with the words together as a phrase come
    /// first, then those with more of the words in their title, otherwise
    /// newest first.
    #[must_use]
    pub fn search(&self, query: &str, now: Timestamp) -> Vec<SearchHit<'_>> {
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
pub(crate) mod tests {
    use super::*;

    /// The site's files with the sample posts of tests/content.
    pub(crate) fn sample_files() -> Files<'static> {
        Files {
            static_dir: Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/dist")),
            content_dir: Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/content")),
        }
    }

    pub(crate) fn sample_posts() -> Result<PostRepository, String> {
        PostRepository::new(&sample_files())
    }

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
    fn the_sample_posts_load() {
        let result = sample_posts();
        assert!(result.is_ok(), "{:?}", result.err());
    }

    #[test]
    fn search_titles_tell_the_place() -> Result<(), String> {
        let posts = parse_list(
            r#"
            [[post]]
            title = "Do Bigger"
            place = "Sandy Island Camp 2025"
            url = "sandy-2025"
            published = "2025-09-23 14:05"

            [[post]]
            title = "The Slow Set"
            url = "the-slow-set"
            published = "2024-08-18 19:52"
            search_title = "Tai Chi Slow Set"

            [[post]]
            title = "Etna Camp 2024"
            url = "etna-2024"
            published = "2024-05-22 12:02"
            "#,
        )?;
        let titles: Vec<&str> = posts
            .iter()
            .map(|post| post.search_title.as_str())
            .collect();
        assert_eq!(
            titles,
            [
                "Do Bigger: Sandy Island Camp 2025",
                "Tai Chi Slow Set",
                "Etna Camp 2024"
            ]
        );
        Ok(())
    }

    fn list_of(posts: &[(&str, &str)]) -> String {
        let mut list = String::new();
        for (url, published) in posts {
            let _ = writeln!(
                list,
                "[[post]]\ntitle = \"T\"\nurl = \"{url}\"\npublished = \"{published}\""
            );
        }
        list
    }

    #[test]
    fn the_list_is_newest_first_with_each_post_once() -> Result<(), String> {
        let ok = list_of(&[("b", "2026-02-01 10:00"), ("a", "2026-01-01 10:00")]);
        assert_eq!(parse_list(&ok)?.len(), 2);
        for wrong in [
            // Oldest first
            list_of(&[("a", "2026-01-01 10:00"), ("b", "2026-02-01 10:00")]),
            // The same time
            list_of(&[("a", "2026-01-01 10:00"), ("b", "2026-01-01 10:00")]),
            // Twice
            list_of(&[("a", "2026-02-01 10:00"), ("a", "2026-01-01 10:00")]),
            // Not a name of a file
            list_of(&[("../a", "2026-01-01 10:00")]),
            list_of(&[("A", "2026-01-01 10:00")]),
            list_of(&[("", "2026-01-01 10:00")]),
            // Not a time
            list_of(&[("a", "2026-01-01")]),
            // Clocks go forward from 3 to 4 in Helsinki that night.
            list_of(&[("a", "2026-03-29 03:30")]),
            // A misspelled key
            ok.replace("published", "publish"),
        ] {
            assert!(parse_list(&wrong).is_err(), "{wrong}");
        }
        // Without posts, as a new content directory.
        assert_eq!(parse_list("")?.len(), 0);
        Ok(())
    }

    #[test]
    fn a_missing_file_is_named() -> Result<(), String> {
        let files = Files {
            static_dir: Path::new("/no/such/dist"),
            content_dir: Path::new("/no/such/content"),
        };
        let error = PostRepository::new(&files).err().ok_or("loaded")?;
        assert!(error.contains("/no/such/content/posts.toml"), "{error}");
        Ok(())
    }

    #[test]
    fn photos_are_the_sites_or_the_contents() {
        let files = sample_files();
        let site = files.static_dir.join("img/rss.png");
        let content = files.content_dir.join("img/canyon.jpg");
        assert_eq!(files.image("/static/img/rss.png"), Some(site));
        assert_eq!(files.image("/static/img/canyon.jpg"), Some(content));
        // Only photos come from the content.
        assert_eq!(
            files.image("/static/posts.toml"),
            Some(files.static_dir.join("posts.toml"))
        );
        assert_eq!(files.image("https://example.com/a.jpg"), None);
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
        let files = sample_files();
        let static_dir = files.static_dir;
        let html = markdown::to_html(
            "![RSS](/static/img/rss.png)\n\n![Cup](/static/img/kofi-cup.png)\n\n![Ext](https://example.com/a.jpg)",
        );
        let html = enhance_images(&html, &files)?;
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
        let html = markdown::to_html("![Typo](/static/img/no-such-photo.jpg)");
        assert!(enhance_images(&html, &sample_files()).is_err());
    }

    fn found(repository: &PostRepository, query: &str) -> Vec<String> {
        repository
            .search(query, Timestamp::now())
            .iter()
            .map(|hit| hit.post.url.clone())
            .collect()
    }

    #[test]
    fn search_finds_posts_by_text_title_and_extra_content() -> Result<(), String> {
        let posts = sample_posts()?;
        // In the movement names under the post, not in its markdown.
        assert!(found(&posts, "single whip").contains(&"the-slow-set".to_string()));
        // Accents don't matter, and the excerpt keeps them. The phrase ranks first.
        let hits = posts.search("MAN QUAN", Timestamp::now());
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
        let posts = sample_posts()?;
        let newest = posts.post_list.first().ok_or("no posts")?;
        // A minute before the newest post's time, and at it.
        let at = newest.published_utc().ok_or("no Helsinki time")?;
        let before = at - jiff::SignedDuration::from_mins(1);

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
        let posts = sample_posts()?;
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
}
