[Back to the README](../README.md) · [All docs](README.md)

# Development

The server builds and tests in Docker; no local Rust needed.

```bash
# Server: format, lint, tests (fake yt-dlp, fake Twitch and YouTube servers)
docker run --rm -v "$PWD:/src" -w /src/src/api rust:1-trixie \
  sh -c "rustup component add rustfmt clippy && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test"

# Web app: tests and build (Node 24)
cd src/web && pnpm install && pnpm test && pnpm build

# Run the web app against a server on :7878 with hot reload
pnpm dev
```

The code is in `src/api` (server) and `src/web` (React). [Pitfalls](pitfalls.md) lists the problems met so far.
