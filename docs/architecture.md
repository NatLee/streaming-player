# How it works

One process (Rust, axum) serves the web app, the API, the WebSocket and the media proxy, and keeps everything in one SQLite file.

```
src/api   Rust server
  commands/  chat commands: parsing, permissions, cooldowns, reply templates
  chat/      Twitch (EventSub + Helix), YouTube live chat, chat-bot API identity
  media/     link parsing, yt-dlp, YouTube Data API, streaming proxy
  queue.rs   queue rules, order, votes, moving to the next song
  live.rs    WebSocket hub, state snapshots, player leader election
  auth.rs    who is calling: session cookie, JWT access token or API token; Can<permission>
  perm.rs    the permission points; roles.rs: roles and the last-manager guard
  tokens.rs  access tokens (JWT), refresh tokens, personal API tokens
src/web   React + Tailwind (admin, OBS player and overlay, viewer page)
```

## One command engine

Every source turns a chat message into `(who, command word, arguments)`:

| Source | Who | Level |
|---|---|---|
| Twitch EventSub | chatter login + display name | badges |
| YouTube live chat | `yt:<channel id>` + display name | owner / moderator / member flags |
| `/api/bot/{command}` | `user=` or the bot's headers | `level=` or Nightbot's header |

`commands::engine` then looks up the command, checks it is enabled, the level, and the per-person cooldown, runs the action, and renders the reply template for the outcome. The default replies keep the wording v1 used; every text can be changed on the admin page. Role names from all platforms go through one alias table (`models::LEVEL_ALIASES`), and bot header formats through one profile table (`chat::bots::HEADER_PROFILES`).

## The queue

`requests` rows have a status: `queued` (with a position), `playing` (at most one, enforced by a unique index), and the end states `played`, `skipped`, `removed`, `failed`. Every change:

1. takes the queue lock, so two requests can't race for the same slot,
2. writes in one `BEGIN IMMEDIATE` transaction,
3. publishes a fresh state snapshot to every WebSocket.

`queue::check` is a pure function with the rules (open, blocked user or song, missing, too long, duplicate, queue full, per-person limit), so it's tested without a database. Requests from the admin page skip the limits but not the block list.

When the queue runs dry, a random favorite (the "default playlist") plays, unless autoplay is off. The song that just ended is picked last.

## Playback and sync

```mermaid
sequenceDiagram
  participant L as Player A (leader)
  participant S as Server
  participant F as Player B (follower)
  S->>L: hello {leader: true}
  S->>F: hello {leader: false}
  S-->>L: state {now: #35;12, clock_started: false}
  S-->>F: state {now: #35;12, clock_started: false}
  L->>S: started {request_id: 12, position_ms: 0}
  S-->>F: state {now: #35;12, elapsed_ms: 0, clock_started: true}
  loop every 5 s
    L->>S: progress {request_id: 12, position_ms}
    S-->>F: state {elapsed_ms}
    Note over F: seek if more than 3 s off
  end
  Note over S: admin seeks (+5 s or the bar): clock moves, seek_seq 0 → 1
  S-->>L: state {elapsed_ms, seek_seq: 1}
  S-->>F: state {elapsed_ms, seek_seq: 1}
  Note over L,F: both jump to elapsed_ms
  L->>S: progress {position_ms, seek_seq: 1}
  L->>S: ended {request_id: 12}
  F--xS: ended (ignored: not the leader)
  S-->>L: state {now: #35;13}
  S-->>F: state {now: #35;13}
```

- The oldest connected player page leads. Only its reports move the queue, and every report names the request, so a late or repeated `ended` changes nothing.
- The server's clock (`player.rs`) stores where the leader was and when, so a page that joins mid-song starts at the right spot.
- Pause, resume, skip and volume change the shared state, and every page follows.
- A seek (`POST /api/player/seek`, a position or an offset) moves the server's clock and raises `seek_seq`. Every player page, the leader too, jumps when `seek_seq` changes, and sends the number it has applied with its reports. The server drops reports with an older number, so a progress report written just before the jump can't pull the clock back.
- An error report (or an embed error with the fallback off) counts a failure for the song. After `missing_after_failures` failures in a row, the song is marked missing (v1 issue #2).
- Songs whose length the site didn't tell are measured by the player; if they turn out longer than the limit, they are skipped.

## Media

| Link | Metadata | Playback |
|---|---|---|
| YouTube | Data API (with a key, 1 unit) → yt-dlp → oEmbed (title only) | YouTube IFrame Player API; yt-dlp link when embedding fails or in stream mode |
| Other sites, direct files | yt-dlp | yt-dlp link: files stream through `/api/media/{id}/stream` (Range supported, the site's headers added), HLS goes to hls.js |
| Words | yt-dlp `ytsearch1:` | as YouTube |

yt-dlp runs as a child process with `--` before the URL, so chat input can never become an option. Links into private networks are refused before yt-dlp sees them. Direct links are cached for 20 minutes and fetched again once if the site answers 403/404/410.

The Docker image pins yt-dlp by version and SHA-256 and ships Deno, which yt-dlp needs for YouTube since 2025.11. The admin page can run `yt-dlp --update-to stable`; the update lasts until the container is recreated.

## WebSocket protocol (`/api/ws?role=…&key=…`)

Roles: `player` and `overlay` (OBS key or session), `admin` (session), `viewer` (public page on, or session).

Server → page:

- `{"type":"hello","conn":3,"leader":true}`
- `{"type":"state", now, queue, player, requests_open, playback, players_connected, server_time_ms}` — the same shape as `GET /api/queue`
- `{"type":"notice","kind":"request","text":"Alice 點了『…』"}` — for overlay pop-ups
- `{"type":"leader","leader":true}` — sent to player pages when the leader changes

Player → server (leader only): `started`, `progress` (`position_ms`), `ended`, `error` (`reason`), `duration` (`secs`), each with `request_id`.

## Accounts and permissions

- One extractor (`auth::CurrentUser`) reads the session cookie, or `Authorization: Bearer` with a JWT access token or a `spat_` API token. `Can<need::X>` adds one permission point; a handler that needs more checks `user.require(...)` for the extra part (e.g. removing *and blocking* needs `blocklist.manage` too).
- Permissions come from the role at every request, so a role change takes effect on the next click. Access tokens carry the user's token version; disabling or a new password bumps it (and deletes sessions and refresh tokens), so old tokens fail at once.
- API tokens are limited to the permissions picked when they were made, and never exceed the owner's current ones.
- `roles::ensure_manager_left` runs inside every user and role change and rolls it back if no enabled account could manage users afterwards.
- Settings sections map to permissions in one table (`settings::SECTION_PERMS`); WebSocket messages too (`MESSAGE_PERMS` in `routes/live.rs`).
- `tests/accounts.rs` walks every operation in the OpenAPI document with an account that has no permissions and expects 403.

## Security notes

- Web users: argon2 password hashes, HttpOnly SameSite=Lax session cookies (only their hash is stored), 5 failed sign-ins lock a name for 15 minutes.
- OBS pages and chat bots use random keys in the URL, because OBS browser sources and bots can't send cookies. Both can be regenerated.
- `Referrer-Policy: strict-origin-when-cross-origin`: the YouTube player refuses to run without a Referer (error 153).

## How it fits together

```mermaid
flowchart LR
  subgraph chat [Chat]
    TW["Twitch chat<br/>EventSub + Helix"]
    YT["YouTube live chat<br/>Live Chat API"]
    BOT["Chat bots<br/>Nightbot · StreamElements<br/>Fossabot · Streamer.bot"]
  end
  subgraph server [streaming-player]
    CMD["Command engine<br/>words · levels · cooldowns · replies"]
    Q["Queue<br/>rules · votes · default playlist"]
    MEDIA["Media<br/>YouTube oEmbed / Data API<br/>yt-dlp + streaming proxy"]
    WS(("WebSocket"))
    DB[("SQLite")]
  end
  subgraph pages [Pages]
    P["OBS player<br/>/obs/player"]
    O["Overlay<br/>/obs/overlay"]
    A["Admin<br/>/admin"]
    VW["Viewers<br/>/queue"]
  end
  TW --> CMD
  YT --> CMD
  BOT -->|"/api/bot/{command}"| CMD
  CMD --> Q
  Q <--> MEDIA
  Q --- DB
  Q --> WS
  WS --> P & O & A & VW
  P -->|"started / ended"| WS
  A -->|"skip, pause, reorder…"| Q
```

What happens when someone types `!sr`:

```mermaid
sequenceDiagram
  actor Viewer
  participant Chat as Twitch / YouTube / chat bot
  participant S as streaming-player
  participant Site as YouTube oEmbed / yt-dlp
  participant OBS as OBS player page (leader)
  participant Ov as Overlay
  Viewer->>Chat: !sr https://youtu.be/…
  Chat->>S: command "sr", args, who, level
  S->>S: permission and cooldown
  S->>Site: title and length (skipped if the song is known)
  S->>S: queue rules: open, blocked, too long, duplicate, limits
  S-->>Chat: 「播放順位是#35;3，還要再等4分30秒」
  S-->>OBS: state (queue changed)
  S-->>Ov: notice「Viewer 點了『…』」
  Note over OBS: when the song before it ends
  OBS->>S: ended {request_id}
  S-->>OBS: state: the request is on air
  OBS->>S: started {request_id, position}
```

The playback sync, the media paths and the WebSocket messages have their own sections on this page.
