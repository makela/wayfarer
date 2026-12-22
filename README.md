# Tai Chi Wayfarer

*Blog about my love to Tai Chi — https://www.taichiwayfarer.com*

A small Rust server (axum + maud) that renders the posts from markdown files,
with an RSS feed (`/feed.xml`), a sitemap (`/sitemap.xml`), `/robots.txt` and a
search (`/search?q=…`, see `src/search.rs`). Search ignores case and accents, so
"man quan" finds "màn quán", and also covers the extra content under posts.
Readers can subscribe to new posts by email, see [Subscribers](#subscribers).

The posts and their photos are in a private repository of their own, see
[Posts](#posts), so that a post isn't public before its time.

## Development

Clone the posts next to this repository, as `../wayfarer-content`, or set
`CONTENT_DIR` in `.env` to where they are.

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
`NOINDEX`, `CONTENT_DIR`, `STATIC_DIR`, `DEV`, `RUST_LOG`, and for the
database and the subscribers `DATABASE_URL`, `MAIL_FROM`, `NOTIFY_EMAIL` and
`SMTP_*`.

The server refuses to start if a post file, an image a post shows or a static
file the pages link to is missing, or the list of posts has a mistake, and
logs which. `taichiwayfarer check` (`cargo run -- check`) loads the posts the
same way and stops there.

## Posts

The posts are in the content directory (`CONTENT_DIR`), a clone of their own
private repository, `wayfarer-content`. Its README tells how to write and
publish a post. In it:

- `posts.toml` lists the posts, newest first, with their titles, places and
  times (`Entry` in `src/posts.rs`).
- `posts/<name>.md` is a post, and `posts/<name>.toml` the extra content under
  it, if any: the movements of a set and its video, or a glossary
  (`src/extra.rs`).
- `img/` has the photos the posts show as `/static/img/<photo>`. The site's
  own pictures in `dist/img` come first, so a post can show those too.
  A photo of `img/` is served only once a post that shows it is published
  (in dev mode, at once), so a scheduled post's photos aren't out before it.

A post with a time in the future is published when that time comes, without a
restart. Until then it is left out of the posts, the feed, the sitemap and
search, and its page is not found. In dev mode (`just watch`) scheduled posts
show up right away.

The first paragraph becomes the post's description for search engines, link
previews, the feed and the subscribers' email, and the first photo its preview
image.

When the post is published, the subscribers get it by email, within a minute.
A post whose date is over a week in the past when it's added isn't sent.

`nix run .#prepare-content -- <content> <output>` checks the posts with the
site (`check`) and copies them to the output with the photos resized to at
most 1200 px, without metadata such as GPS locations
(`nix/prepare-content.nix`). The content's `just publish` runs it from GitHub
and copies the output to the server.

`cargo run --bin print-movements <content>/posts/the-slow-set.toml` prints the
movements of a set with their times, for the video's chapters on YouTube.

The tests use the sample posts in `tests/content`, and see the site as it was
on November 1, 2026.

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

`nix/package.nix` builds the server with its static files. On the way it
builds a minified `styles.css`, and resizes the site's pictures as
`prepare-content` does the posts' photos (`nix/resize-images.sh`). The
originals stay as they are.

`nix/module.nix` is a NixOS module that runs the site as a hardened systemd
service, one per instance, listening on 127.0.0.1:3000 by default. With a
`domain`, nginx serves it there with a Let's Encrypt certificate; without one,
set `siteUrl` and put a reverse proxy with TLS in front yourself
(`nginxLocations` has the locations for nginx). Usage, for example with a
`www` instance and a test copy that search engines don't index, is described
at the top of the module. `nix build .#checks.x86_64-linux.module -L` runs it
in a virtual machine with the sample posts (`nix/test.nix`).

Each instance reads the posts from its `contentDir`, e.g.
`/srv/taichiwayfarer-content`, through the group `taichiwayfarer`, which the
module creates. The directory must not be under /home, which the service
can't see. Your login on the server must be in that group for the copies to
keep it, see the content's README.

For the emails, the `www` instance needs `smtp` settings; the example at the
top of the module sends through Gmail. That needs a Gmail app password
(Google Account → Security → 2-Step Verification → App passwords) in a file
only root can read, e.g. `/var/lib/secrets/taichiwayfarer/gmail-app-password`.
Gmail allows about 500 emails a day and keeps a copy of each in Sent.

The module's `taichiwayfarer-<name>-subscribers` runs the subscribers command
for an instance, e.g. `sudo taichiwayfarer-www-subscribers import < emails.txt`.

To publish a new version of the site, update the clone the server builds
from and switch. New posts need no rebuild, see the content's README.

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

The code is under the MIT license, see `LICENSE`. The photos in `dist/img/`
and the posts in earlier versions of this repository are all rights reserved;
the posts are now in their own repository. The fonts in `dist/fonts/`
are under the SIL Open Font License, with their license files next to them.
