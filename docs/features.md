[Back to the README](../README.md) · [All docs](README.md)

# Features and pages

## What it does

- **Requests from anywhere.** Twitch chat (EventSub, replies in chat), YouTube live chat (Live Chat API with an API key), and a plain HTTP API for chat bots. All of them go through one table of commands whose words, permissions, cooldowns and reply texts you edit on the admin page.
- **A queue with rules.** Queue size, songs per person, maximum length, duplicates, vote-to-skip and vote-to-bump thresholds, a block list for people and for songs. Moderators can bypass the limits. When the queue is empty, the default playlist (your starred songs) keeps the music going.
- **Made for OBS.** A player page and a transparent "now playing" overlay, each one browser source. Every open player page stays in sync over WebSocket, and only one of them moves the queue on.
- **Control while live.** Play, pause, skip, skip and block, drag the progress bar or jump 5 seconds back and forward, volume, reorder, play next, interrupt, remove, block the requester, all from the dashboard or from chat for moderators.
- **For viewers.** A public queue page (`/queue`) where anyone can look up their own requests, and (if you allow it) sign-up at `/register` to request from the web.
- **Accounts with permissions.** Roles are sets of permission points (control the player, manage the queue, the library, the block list, commands, settings, users). Admin, moderator and viewer are built in; make your own. Programs sign in with access tokens or personal API tokens.
- **Backups.** Settings, commands and the block list export to one JSON file; the song library to CSV or JSON.

## The pages

| Admin dashboard (`/admin`) | Viewer page (`/queue`) |
|---|---|
| <img src="https://raw.githubusercontent.com/NatLee/streaming-player/main/docs/images/admin-dashboard.png" alt="Admin dashboard: the song on air with a draggable progress bar; back 5 s, pause, forward 5 s, skip, skip-and-block, default-playlist and volume controls; the request box; the queue with move, play next, interrupt, favorite, copy, remove and block buttons; the activity log"> | <img src="https://raw.githubusercontent.com/NatLee/streaming-player/main/docs/images/viewer.png" alt="Viewer page: now playing, a box to look up your own requests (Mika's waiting and past songs), and the queue with positions and waiting times"> |

The admin pages also cover the song library (default playlist, block list, songs that went missing, CSV/JSON import and export), request history with per-person statistics, the chat commands, the chat connections, settings and users. The HTTP API is in Swagger UI at `/api/docs/`.
