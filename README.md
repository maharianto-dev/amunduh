<p align="center">
  <img src="crates/amunduh-app/assets/logo-256.png" alt="Amunduh logo" width="160">
</p>

<h1 align="center">Amunduh</h1>

<p align="center">
  A desktop app for downloading single YouTube videos with <a href="https://github.com/yt-dlp/yt-dlp">yt-dlp</a>.<br>
  Choose the format and filename for each video, watch the download live, and keep a list of everything you've downloaded.
</p>

---

Amunduh is a GUI for yt-dlp. Paste a link, pick a format, and download. It runs on Linux, Windows and macOS. It is written in Rust with the [Freya](https://freyaui.dev) GUI framework.

- **One video at a time.** It takes a YouTube link (watch, `youtu.be`, Shorts, YouTube Music) or a bare 11-character video ID. Playlist parameters are ignored.
- **Format picker.** Pick *best video*, *best audio* or *best combined*, or a specific stream such as `1080p · vp9 · 31 MB`. Video and audio streams are merged with ffmpeg.
- **Filename builder.** Build the filename from tokens (title, id, channel, upload date, resolution, …) and your own text, with a live preview.
- **Queue.** Add videos now and download them later, one after another. You can retry, cancel or stop the queue.
- **Live speed graph.** See the current, min, max and average speed, the ETA, and which stage is running (video, audio, merging).
- **Done list.** Play a finished download or open its folder. The list remembers each download's speed summary.
- **Settings.** Set your defaults (format, folder, filename), the theme (System / Dark / Light), the log level, and where yt-dlp and ffmpeg are installed.

## Screenshots

> The demo video is the one you think it is. You know the rules, and so do I.

### Paste a link, fetch the video

![Downloads page with the video's thumbnail, title, channel and duration loaded](docs/screenshots/downloads-fetched.png)

### Pick a format

![Video format dropdown listing best video, best combined, none and specific streams such as 1080p vp9](docs/screenshots/format-picker.png)

### Watch it download

![A running download with stage, progress, speed, min, max, avg and ETA above a live speed graph](docs/screenshots/downloading.png)

### Find it again later

![Done tab listing the finished download with its speed summary and Play, Open folder and Remove buttons](docs/screenshots/done-list.png)

### Settings

![Settings page with default format, download directory, filename template, theme and log level](docs/screenshots/settings.png)

## Requirements

| Tool | Needed for | Notes |
|---|---|---|
| [yt-dlp](https://github.com/yt-dlp/yt-dlp#installation) | every download | Must be on your `PATH`, or set its location in **Settings → Tools**. |
| [ffmpeg](https://ffmpeg.org/download.html) | merging separate video + audio streams | Optional. Without it, only formats that need no merging can be chosen. |
| [Rust](https://rustup.rs) 1.89+ | building from source | |

Amunduh finds both tools on your `PATH` when it starts. If you install one while the app is running, press **Re-detect** in Settings.

## Getting started

```sh
git clone https://github.com/maharianto-dev/amunduh.git
cd amunduh
cargo run --release -p amunduh-app
```

## Usage

1. **Paste a link** into the *Video* field and press **Fetch**. The thumbnail, title, channel and duration appear.
2. **Choose a format.** Leave *Best video* + *Best audio* for the highest quality, or open a dropdown to pick a specific stream. Set *Video* to *None* to save only the audio. It keeps its original container and is not converted.
3. **Adjust the filename** if you want. Click a token to add it, use **+ Text** for your own text, drag chips to reorder them, and press **×** to remove one. The extension is always added.
4. Press **Download now** to start right away, or **Add to Queue** to download later.
5. **Queue tab:** tick videos and press **Download selected**, or **Download all**. **Stop queue** lets the current download finish and then starts nothing else. Failed or cancelled downloads have **Retry**.
6. **Done tab:** **Play** opens the file in your default player and **Open folder** shows it in your file manager. **Remove** only takes it off the list; the file stays on disk.

Changes in **Settings** save automatically. They become the defaults for new downloads; a download you already added keeps its own format, folder and filename.

If you close the app while a download is running, it asks first. The download goes back to the queue, and when you start it again it resumes from where it stopped.

### Where your data lives

Everything is in `~/.config/amunduh/` on **every** OS, including Windows (`C:\Users\<you>\.config\amunduh\`). See [ADR-0001](docs/adr/0001-literal-config-dir-on-all-oses.md).

- `db.sqlite`: settings, the queue, the done list and the window size
- `logs/amunduh.YYYY-MM-DD.log`: daily logs, kept for 14 days. Set the log level to **Debug** in Settings for more detail.

### Not supported (yet)

Playlists, cookies/login (age-restricted or members-only videos), subtitles, SponsorBlock, rate limits, proxies, converting to other formats (e.g. mp3), and parallel downloads.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test                                # unit + headless E2E tests (no network)
```

The E2E tests drive the real UI headlessly with `freya-testing` against a [fake yt-dlp](crates/amunduh-fake-ytdlp/README.md) that replays recorded output, so they need no network.

The README screenshots are generated, not hand-made:

```sh
cargo test -p amunduh-app --test screenshots -- --ignored
```

This renders the app with recorded metadata into `docs/screenshots/`. It needs network access to load the thumbnail.

More docs:

- [`docs/spec.md`](docs/spec.md): the full v1 specification
- [`GLOSSARY.md`](GLOSSARY.md): the domain terms (Download, Queue, Format Choice, …)
- [`docs/adr/`](docs/adr/): architecture decisions

## AI disclaimer

Amunduh was built with the help of AI coding assistants. A human reviewed, tested and verified every change before it was merged, and is responsible for the result. If something looks wrong, please [open an issue](https://github.com/maharianto-dev/amunduh/issues).

## License

MIT, as declared in [`Cargo.toml`](Cargo.toml).

Amunduh is not affiliated with YouTube, Google or the yt-dlp project. Download only content you have the right to download.
