set dotenv-load

# The posts, see the README
content := env("CONTENT_DIR", "../wayfarer-content")

[parallel]
watch: dev tailwind

# Restart on code, post, static file and .env changes. Gitignored files are
# watched too, so a rebuilt dist/styles.css gets a new asset hash.
dev:
    DEV= watchexec --restart --no-vcs-ignore --no-project-ignore \
        --watch src --watch {{ content }} --watch dist --watch Cargo.toml \
        {{ if path_exists(".env") == "true" { "--watch .env" } else { "" } }} -- cargo run

tailwind:
    tailwindcss -i ./input.css -o ./dist/styles.css --watch

# Check Cargo.lock against the RustSec advisory database
audit:
    cargo audit
