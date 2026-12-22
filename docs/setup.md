[Back to the README](../README.md) · [All docs](README.md)

# Setup and configuration

## Quick start

You need Docker.

```bash
git clone https://github.com/NatLee/streaming-player.git
cd streaming-player
docker compose up -d --build
```

1. Open <http://localhost:7878/>. The first visit creates the admin account.
2. **設定 → OBS**: copy the player link into an OBS **Browser** source (1920×1080, tick **Control audio via OBS**), and the overlay link into another one (about 640×260). Details: [OBS setup](obs.md).
3. Connect chat on **聊天室連線**:
   - Twitch: create a public app, paste its Client ID, press **登入 Twitch** and type the code at twitch.tv/activate. [Twitch setup](twitch.md)
   - YouTube: paste an API key and the live video's URL. [YouTube setup](youtube.md)
   - A chat bot: paste the ready-made command text shown there. [Chat bots](chat-bots.md)
4. Try it from the dashboard's request box, or type `!sr https://youtu.be/…` in chat.

Chat bots call your server from the internet, so for them set `SP_PUBLIC_URL` to an address they can reach (behind a reverse proxy). Twitch and YouTube connections work from `localhost`.

## Configuration

Everything you change while live (rules, commands, chat) is on the admin page. The container itself takes a few environment variables:

| Variable | Default | Meaning |
|---|---|---|
| `SP_PUBLIC_URL` | `http://localhost:7878` | The address chat bots and OBS use; shown in the ready-made links |
| `SP_BIND` | `0.0.0.0:7878` | Listen address |
| `SP_DATA_DIR` | `/app/data` | SQLite database (back up this volume) |
| `SP_TWITCH_CLIENT_ID` | | Default Twitch app client id (the admin page can set it too) |
| `SP_GOOGLE_CLIENT_ID`, `SP_GOOGLE_CLIENT_SECRET` | | Google sign-in; who may sign in follows the registration setting. Redirect URI `{SP_PUBLIC_URL}/api/auth/google/callback` |
| `SP_JWT_SECRET` | random, kept in the database | Signing key for API access tokens |
| `SP_TRUST_PROXY` | `false` | `true` when a reverse proxy sets `X-Forwarded-For` (for the registration limit) |
| `SP_COOKIE_SECURE` | `false` | `true` behind HTTPS |
| `SP_YTDLP`, `SP_YTDLP_FORMAT`, `SP_YTDLP_TIMEOUT_SECS` | image's yt-dlp, progressive HTTP first, `60` | yt-dlp executable, format selector, time limit |

Command line: `streaming-player reset-password <user> <password>`, `update-ytdlp`, `openapi`.

## Coming from v1

v2 is not compatible with v1: the old `/player/nightbot/…` URLs and the Django database are gone. Replace each Nightbot command with the text the admin page gives you (**聊天室連線**), and rebuild the library or import it as CSV. Steps: [moving from v1](migration-v1.md).
