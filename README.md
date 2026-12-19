# Tai Chi Wayfarer

*Blog about my love to Tai Chi — https://www.taichiwayfarer.com*

A small Rust server (axum + maud) that renders the posts from markdown files,
with an RSS feed (`/feed.xml`), a sitemap (`/sitemap.xml`), `/robots.txt` and a
search (`/search?q=…`, see `src/search.rs`). Search ignores case and accents, so
"man quan" finds "màn quán", and also covers the extra content under posts.
Readers can subscribe to new posts by email, see [Subscribers](#subscribers).

## Development

Enter the dev shell with direnv (`.envrc`) or `nix develop`, then:

```sh
just watch     # run on http://localhost:3000 with Tailwind, restart and reload on changes
cargo test     # tests
nix build      # the deployable package, into ./result
```

`just watch` restarts the server when code, posts, static files or `.env`
change, and the browser reloads by itself.

The dev shell also enables a pre-commit hook (`.githooks/pre-commit`) that runs
`cargo fmt --check`, `cargo clippy` and `cargo test`. Outside the dev shell it
starts one itself. It also refuses staged images that contain a GPS location.
Skip it once with `git commit --no-verify`.

## Configuration

All settings are optional environment variables, read also from a `.env` file.
See `.env.example` for the list and defaults: `HOST`, `PORT`, `SITE_URL`,
`NOINDEX`, `POST_DIR`, `STATIC_DIR`, `DEV`, `RUST_LOG`, and for the
database and the subscribers `DATABASE_URL`, `MAIL_FROM`, `NOTIFY_EMAIL` and
`SMTP_*`.

The server refuses to start if a post file, an image a post shows or a static
file the pages link to is missing, and logs which one.

## Writing a post

1. Write the post in `posts/<name>.md`.
2. Add it to the top of `POSTS` in `src/posts.rs`, newest first:
   `("Title", "Sandy Island Camp 2026", "<name>", "2026-10-24 15:28")`, with
   the time in Helsinki time. The second is where the post is from, for its
   title in search engines: "Do Bigger: Sandy Island Camp 2025". Leave it empty,
   `""`, if the title already says it.
   A post with a time in the future is published when that time comes, without
   a restart. Until then it is left out of the posts, the feed, the sitemap and
   search, and its page is not found. In dev mode (`just watch`) scheduled
   posts show up right away. A line commented out there is a draft.
3. Put photos in `dist/img` and show them with `![Description](/static/img/photo.jpg)`.
   Full-size photos are fine, they are resized when the package is built.
   The pre-commit hook refuses photos with a GPS location, since the
   originals are public in the repository. Remove it with
   `exiftool -gps:all= -overwrite_original dist/img/photo.jpg`.

The first paragraph becomes the post's description for search engines, link
previews, the feed and the subscribers' email, and the first photo its preview
image.

When the post is published, the subscribers get it by email, within a minute.
A post whose date is over a week in the past when it's added isn't sent.

Extra content under some posts, such as the movement names of the slow set, is
in `get_extra_markup` in `src/data.rs`.

The tests check that every post has its file and photos, that dates are valid
and in order, and that names are unique.
Otherwise the tests see the site as it was on November 1, 2026, so a new post
cannot break them.

## Subscribers

The form on `/subscribe`, linked from the front page, signs readers up for new
posts by email, with an optional note about themselves. They confirm with a
link they get by email, and you get an email with their note, which you can
reply to. Every post email has a link to unsubscribe, also as a one-click
button in mail apps; it deletes the address. Sign-ups not confirmed within a
week are deleted. `/privacy`, linked from the form only, tells readers this.

The subscribers are in the site's SQLite database (`DATABASE_URL`, by default
`sqlite://taichiwayfarer.db`, which git ignores; see `src/db.rs`). The server sends the emails itself
(`src/newsletter.rs`), by SMTP, e.g. through Gmail. Without `SMTP_HOST` it
takes no sign-ups, and hides the link to the form; in development (`DEV`) it
takes them but only logs the emails, and `RUST_LOG=taichiwayfarer=debug` shows
the whole email with its links.

The first time the server runs, it marks the posts published so far as sent
without sending them.

```sh
cargo run -- subscribers list                # email, subscribed, confirmed, note
cargo run -- subscribers import < emails.txt # one address a line, as confirmed
cargo run -- subscribers remove a@example.com
```

Imported addresses count as confirmed, for people who asked for updates before
the form, and get a welcome email telling how it works now. On the server, use
`sudo taichiwayfarer-www-subscribers …` instead (see below).

## Deployment

`nix/package.nix` builds the server with the posts and static files. On the
way it builds a minified `styles.css`, and resizes the photos to at most
1200 px without metadata such as GPS locations. The originals stay as they are.

`nix/module.nix` is a NixOS module that runs the site as a hardened systemd
service, one per instance, listening on 127.0.0.1:3000 by default. With a
`domain`, nginx serves it there with a Let's Encrypt certificate; without one,
set `siteUrl` and put a reverse proxy with TLS in front yourself
(`nginxLocations` has the locations for nginx). Usage, for example with a
`www` instance and a test copy that search engines don't index, is described
at the top of the module.

For the emails, the `www` instance needs `smtp` settings; the example at the
top of the module sends through Gmail. That needs a Gmail app password
(Google Account → Security → 2-Step Verification → App passwords) in a file
only root can read, e.g. `/var/lib/secrets/taichiwayfarer/gmail-app-password`.
Gmail allows about 500 emails a day and keeps a copy of each in Sent.

The module's `taichiwayfarer-<name>-subscribers` runs the subscribers command
for an instance, e.g. `sudo taichiwayfarer-www-subscribers import < emails.txt`.

To publish, update the clone the server builds from and switch:

```sh
git pull
sudo nixos-rebuild switch
```

`sudo nixos-rebuild switch --rollback` returns to the previous version.

## Styles and static files

- Styles: `input.css`, built by Tailwind into `dist/styles.css`, which is not committed.
- Fonts are self-hosted in `dist/fonts` (SIL Open Font License). The files in
  `PRELOADED_FONTS` (`src/assets.rs`) must match the `@font-face` URLs in `input.css`.
- Files listed in `VERSIONED_FILES` (`src/assets.rs`) get a content hash in
  their URL and are cached for a year, other static files for a day.
- Static files the page layout links to are listed in `LINKED_FILES`
  (`src/assets.rs`), so add new ones there.
- Icons: `dist/favicon.svg` is the yin-yang, the same as on taichichuan.mobi.
  `favicon.ico` (16, 32 and 48 px) and `apple-touch-icon.png` (180 px, on the
  page background) are made from it. Render the SVG with libvips (librsvg):
  ImageMagick's own SVG renderer draws this yin-yang mirrored.

  ```sh
  vipsthumbnail dist/favicon.svg --size 148 -o yy.v
  vips flatten yy.v yy-flat.v --background '15 23 43'
  vips embed yy-flat.v 'dist/apple-touch-icon.png[keep=none,compression=9]' \
      16 16 180 180 --extend background --background '15 23 43'
  ```
- YouTube videos load only after the visitor accepts YouTube's cookies,
  see `dist/embed-video.js`.

## License

The code is under the MIT license, see `LICENSE`. The posts in `posts/` and
the photos in `dist/img/` are all rights reserved. The fonts in `dist/fonts/`
are under the SIL Open Font License, with their license files next to them.
