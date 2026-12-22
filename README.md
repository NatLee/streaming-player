<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/NatLee/streaming-player/main/docs/images/hero-dark.png">
    <img src="https://raw.githubusercontent.com/NatLee/streaming-player/main/docs/images/hero-light.png" alt="Streaming Player: Twitch chat, YouTube live chat and any chat bot send song requests to one queue; the queue plays them in an OBS player page and a now-playing overlay">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/NatLee/streaming-player/actions/workflows/ci.yml"><img src="https://github.com/NatLee/streaming-player/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/version-2.0.0-d9a63a" alt="Version 2.0.0">
  <img src="https://img.shields.io/badge/server-Rust%20%2B%20axum-b7410e" alt="Server: Rust and axum">
  <img src="https://img.shields.io/badge/web-React%20%2B%20Tailwind-38bdf8" alt="Web: React and Tailwind">
  <img src="https://img.shields.io/badge/docker-one%20image-2496ed" alt="One Docker image">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-22c55e" alt="License: MIT"></a>
</p>

Streaming Player is a self-hosted song request player for live streams. Viewers type `!sr <link>` in chat, the song joins a queue that follows your rules, and an OBS browser source plays it while a transparent overlay shows what's on.

It reads **Twitch** chat and **YouTube** live chat by itself. Any chat bot that can call a URL (Nightbot, StreamElements, Fossabot, Streamer.bot…) works too. The interface is in Traditional Chinese.

## What it does

- **Requests from anywhere.** Twitch, YouTube and chat bots all use one table of commands, and you can edit every word and reply.
- **A queue with rules.** Length and per-person limits, duplicates, cooldowns, votes to skip or bump, and a block list for people and songs.
- **Made for OBS.** One browser source for the player, one for the overlay. Every open page stays in sync.
- **Control while live.** Pause, skip, seek, reorder or play next, from the dashboard or from chat.
- **Never silent.** When the queue is empty, your starred songs keep the music going.
- **More than YouTube.** Bilibili, SoundCloud, direct MP4/M3U8 links and other sites [yt-dlp](https://github.com/yt-dlp/yt-dlp) knows ([how each one plays](docs/commands.md#where-songs-come-from)).
- **Accounts with permissions.** Admin, moderator and viewer are built in; make your own roles, and API tokens for programs.

[Features and pages](docs/features.md) has the full list.

## Screenshots

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/obs-scene.jpg"><img src="docs/images/gallery/obs-scene.webp" alt="The OBS player page playing Big Buck Bunny, with the transparent now-playing overlay in the corner: title, requester, progress bar, next song, and a pop-up saying Erin requested Sintel" width="100%"></a>
      <br><b>On stream</b><br>The player and the now-playing overlay in OBS
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/admin-dashboard.png"><img src="docs/images/gallery/admin-dashboard.webp" alt="Admin dashboard: the song on air with a draggable progress bar, player controls, the request box, the queue and the activity log" width="100%"></a>
      <br><b>Your dashboard</b><br>What is on air, the queue and every control
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/viewer.png"><img src="docs/images/gallery/viewer.webp" alt="Viewer page: now playing, a box to look up your own requests, and the queue with positions and waiting times" width="100%"></a>
      <br><b>For viewers</b><br>The queue, waiting times and your own requests
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/users.png"><img src="docs/images/gallery/users.webp" alt="Users and permissions page: accounts with role pickers, a form to add an account, and the permission checkboxes of each role" width="100%"></a>
      <br><b>Who may do what</b><br>Accounts, roles and permission points
    </td>
  </tr>
</table>

## Quick start

You need Docker.

```bash
git clone https://github.com/NatLee/streaming-player.git
cd streaming-player
docker compose up -d --build
```

1. Open <http://localhost:7878/>. The first visit creates the admin account.
2. **設定 → OBS**: copy the player link and the overlay link into two OBS **Browser** sources ([OBS setup](docs/obs.md)).
3. **聊天室連線**: connect [Twitch](docs/twitch.md), [YouTube](docs/youtube.md) or a [chat bot](docs/chat-bots.md).
4. Try it from the dashboard's request box, or type `!sr https://youtu.be/…` in chat.

Source sizes, a public address for chat bots and the environment variables are in [setup and configuration](docs/setup.md).

## Documentation

| Document | What's in it |
|---|---|
| [Features and pages](docs/features.md) | The full feature list and what each page is for |
| [Setup and configuration](docs/setup.md) | Installing step by step, environment variables, command line |
| [Commands and song sources](docs/commands.md) | Every chat command, real example replies, what plays from where |
| Connecting | [OBS](docs/obs.md) · [Twitch](docs/twitch.md) · [YouTube](docs/youtube.md) · [Chat bots](docs/chat-bots.md) |
| [Users and permissions](docs/users-and-permissions.md) | Roles, registration, Google sign-in, API tokens |
| [Moving from v1](docs/migration-v1.md) | v2 is not compatible with v1: switching your bot commands and library by hand |
| [How it works](docs/architecture.md) | Command engine, queue, sync, media, WebSocket protocol, diagrams |
| [Development](docs/development.md) | Tests, hot reload, where the code is, and [pitfalls](docs/pitfalls.md) met so far |

The HTTP API is in Swagger UI at `/api/docs/` on your own server.

## Limits and what isn't verified

- The Twitch and YouTube chat connections are tested against fake servers that follow the documented messages. They haven't been run against a real Twitch channel or a real YouTube live stream yet.
- YouTube live chat with an API key is read-only: replies can't be posted there. They show up in the activity log, and accepted requests pop up on the overlay.
- Playing YouTube from yt-dlp's direct link may fail ([why](docs/commands.md#where-songs-come-from)). The embedded player is the supported way.
- Bilibili plays without picture, and many of its videos are geo-restricted.

## License

[MIT](LICENSE) © 2023 Nat Lee
