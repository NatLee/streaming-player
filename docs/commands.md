[Back to the README](../README.md) · [All docs](README.md)

# Commands and song sources

## Chat commands

The defaults, all editable on **聊天指令** (prefix `!`, also editable):

| Command | Who | Does |
|---|---|---|
| `!sr`, `!點歌`, `!songrequest` `<link or words>` | everyone | Request a song |
| `!song`, `!現在` | everyone | What's playing, with the link |
| `!queue`, `!歌單` | everyone | Queue length, next song, viewer page link |
| `!mysongs`, `!我的歌` | everyone | Your waiting songs and their places |
| `!songstats`, `!點歌統計` `[name]` | everyone | Request statistics: total, finished, favourite song |
| `!wrongsong`, `!刪歌` `[id]` | everyone | Remove your own request (moderators: anyone's) |
| `!voteskip`, `!卡歌` | everyone | Vote to skip (3 votes) |
| `!bump`, `!插歌` `<id>` | everyone | Vote to play a song next (2 votes) |
| `!skip`, `!切歌` | moderators | Skip now |
| `!pause` / `!resume` | moderators | Pause or resume every player |
| `!songhelp` | everyone | List the commands this person may use |

## Example

A chat bot request is one URL. With Nightbot, a `!sr` command whose message is `$(urlfetch https://your.host/api/bot/sr?key=KEY&args=$(querystring))` answers like this (real replies from a test run; the texts are v1's and can be changed):

```text
!sr https://www.youtube.com/watch?v=aqz-KE-bpKQ
NatLee 點播了『Big Buck Bunny 60fps 4K - Official Blender Foundation Short Film』，馬上開始播放！ID是『3』

!點歌 https://commons.wikimedia.org/wiki/File:Big_Buck_Bunny_4K.webm
小明 無情點播了『Big Buck Bunny 4K』，播放順位是#3，ID是『4』，還要再等25分23秒！

!voteskip
當前的歌 [Me at the zoo] 已經被 [ Ann , Ben , Cleo ] 投票卡掉！
```

Or call it yourself:

```bash
curl "http://localhost:7878/api/bot/sr?key=KEY&user=Alice&args=https%3A%2F%2Fyoutu.be%2FjNQXAC9IVRw"
```

## Where songs come from

| You type | Looked up with | Plays with |
|---|---|---|
| A YouTube link or id | YouTube Data API if you set a key (gives the length), otherwise YouTube's oEmbed (title only; the player reports the length) | YouTube's IFrame Player API |
| A YouTube video whose uploader disabled embedding | yt-dlp | yt-dlp's link through this server (experimental, see below) |
| Bilibili, SoundCloud, Wikimedia Commons, direct `.mp4`/`.webm`/`.mp3`/`.m3u8`… | yt-dlp | yt-dlp's link: files stream through this server, HLS plays with hls.js |
| Words | yt-dlp YouTube search (first result) | YouTube's IFrame Player API |

Tested by hand in headless Edge: a YouTube embed playing to the end and the queue moving on, a Wikimedia Commons video, SoundCloud (HLS) and Bilibili through yt-dlp. Bilibili and SoundCloud have no separate picture track the browser can use, so they play as audio with the cover art.

**YouTube from its direct link is experimental.** YouTube often refuses links that don't come from its own player, and after a burst of lookups it asks to "confirm you're not a bot" for a while. That's why YouTube metadata comes from oEmbed or the Data API, and yt-dlp is only the fallback for videos that can't be embedded.

yt-dlp ships in the image at a pinned version; **設定 → 系統 → 更新 yt-dlp** updates it when a site changes.
