# Amunduh v1 — Specification

Amunduh is a desktop app for downloading single YouTube Videos with yt-dlp. It is written in Rust with the Freya GUI framework and runs on Linux, Windows and macOS.

Terms in **bold** are defined in [`GLOSSARY.md`](../GLOSSARY.md). Decisions with lasting consequences are in [`docs/adr/`](adr/).

## 1. Scope

**In scope:** single Videos, choosing formats, a Filename Template builder, a Queue processed one Download at a time, a Done List with playback, a live speed graph, Settings, Tool detection, SQLite persistence and daily log files.

**Out of scope for v1:** playlists, cookies/login (age-restricted or members-only Videos), subtitles, SponsorBlock, rate limiting, proxies, yt-dlp self-update, transcoding (e.g. to mp3), a container picker (mp4/mkv), editing a queued Download, reordering the Queue, deleting files from disk, parallel Downloads.

## 2. Layout

- A left sidebar with two pages: **Downloads** and **Settings**.
- A footer on every page: "Created by maharianto · 2026".
- The Downloads page, top to bottom:
  1. A Tool banner, shown only when a Tool is missing (§8).
  2. The URL input.
  3. The Video Metadata card.
  4. Per-Download controls: Format Choice, Download Directory and Filename Template.
  5. The **Download now** and **Add to Queue** buttons.
  6. The live speed panel (§6).
  7. Tabs: **Queue** | **Done**.
- Toasts stack in the top-right corner. Info toasts close themselves after about 5 seconds. Error toasts stay until dismissed.
- Theme: System (default), Dark or Light, chosen in Settings. System follows the OS light/dark preference and also changes while the app is running.
- Minimum window size is 960×640. The window size is remembered between launches.

## 3. Entering a Video

- Accepted input:
  - `youtube.com/watch?v=<id>`
  - `youtu.be/<id>`
  - `youtube.com/shorts/<id>`
  - `music.youtube.com/watch?v=<id>`
  - a bare 11-character Video ID
- Any `list=` or other playlist parameter is ignored. Only the Video is used.
- Input that is not accepted shows an inline error under the input. Nothing is fetched.
- A valid input runs `yt-dlp -J` and shows a loading state. The result fills the Video Metadata card: thumbnail, title, channel and duration.
- A fetch failure (private or removed Video, no network, yt-dlp error) shows an inline error under the input, with yt-dlp's message.

## 4. Format Choice

Two dropdowns, **Video** and **Audio**, filled from the Video Metadata:

- **Video:** best video (Generic), none, then each video-only and Combined Format, e.g. `1080p60 · vp9 · 142 MB`.
- **Audio:** best audio (Generic), none, then each audio format, e.g. `opus · 160k · 5 MB`.

Rules:

- Video and Audio cannot both be "none".
- Picking a Combined Format sets Audio to "none".
- Audio only (Video "none") saves the audio stream in its own container, with no conversion.
- If ffmpeg is missing, any choice that needs Merging (a separate video stream plus a separate audio stream) is disabled, with a hint that points to Settings.
- No silent fallback: if a Specific Format is gone when the Download starts, the Download fails with yt-dlp's message.

## 5. Output

- **Download Directory:** a field plus a "Browse…" button that opens the native folder picker. It starts from the Defaults and can be overridden per Download.
- If the Download Directory does not exist when a Download starts, the Download fails with "Download directory not found". The folder is never created silently.
- **Filename Template builder:**
  - A palette of Tokens: title, id, uploader/channel, upload_date, resolution, format_note, fps, vcodec, acodec.
  - Clicking a Token appends it to the template row. "+ Text" adds a Literal.
  - Chips in the template row can be dragged to reorder them, and each has a × to remove it.
  - `.%(ext)s` is always appended and cannot be removed.
  - A live preview uses the fetched Video Metadata, or sample data in Settings.
  - yt-dlp handles cleaning invalid characters out of the filename.
- The same builder is used in Settings for the default Filename Template.

## 6. Running a Download

- Only one Download runs at a time.
- **Download now** adds the Download to the Queue and starts it right away. If another Download is already running, it waits its turn.
- When a Download is created, it gets its own copy of the Format Choice, Download Directory and Filename Template. Later changes to Defaults do not affect it.
- yt-dlp is run with:
  - `--newline --progress-template …`, so progress lines can be read reliably
  - `--print after_move:filepath`, which reports the final output file path
- A Stage starts when yt-dlp prints a `[download] Destination:` line (Downloading Video, then Downloading Audio) or a `[Merger]` line (Merging). A Combined Format has a single download Stage.
- Speed panel:
  - A line graph of speed over time for the whole Download, sampled about once per second. Long runs are thinned out to fewer points.
  - Each Stage is shown as a background band.
  - A readout shows current speed, min, max, avg, ETA, percent and the current Stage.
- When a Download is Done, its **Speed Summary** (min/max/avg speed, total time, final size) is saved. The graph samples are thrown away.
- **Cancel** stops the running Download, which becomes Cancelled.
- If yt-dlp reports the file as already downloaded, the Download counts as Done.
- If the app is closed during a Download, a confirmation asks "A download is in progress. Quit and cancel it?". Confirming stops yt-dlp, and the Download goes back to Queued.
- On Windows, yt-dlp runs without opening a console window.

## 7. Queue and Done List

**Queue tab:** shows Downloads that are Queued, Downloading, Failed or Cancelled.

- Each row has a checkbox, the thumbnail, the title, the Format Choice summary and its state. Failed rows also show the error message.
- **Download selected** and **Download all** run the chosen Queued Downloads one after another.
- **Stop queue** lets the running Download finish, then starts nothing else.
- **Cancel** stops only the running Download; the next chosen one then starts. Use **Stop queue** to end the run.
- If yt-dlp is no longer set up when the next chosen Download would start, that Download fails with a message pointing to Settings, and nothing else starts.
- Only Queued rows can be ticked, since **Download selected** runs only Queued Downloads.
- Each Failed or Cancelled row has **Retry**. Every row except the one Downloading has **Remove**.
- Failed Downloads are never retried automatically.
- Adding a Download with the same Video and the same Format Choice as one already in the Queue shows a warning and does not add it.

**Done tab:** shows Done Downloads with their title, Speed Summary, file size, when they finished and where the file was saved.

- **Play** opens the file in the OS default player. If the file is gone (a **Missing File**), an error toast appears, the row is marked "File missing", and the app keeps running.
- **Open folder** opens the containing folder.
- **Remove** removes the entry from the list. The file stays on disk.

**After a restart:**

- The Queue and the Done List are restored.
- A Download that was Downloading when the app closed comes back as Queued and does not start on its own. When started again, yt-dlp continues from its `.part` file.

## 8. Settings

**Defaults:**

| Setting | Allowed values | Initial value |
|---|---|---|
| Format Choice | Generic Formats only: best video + best audio, best video only, best audio only | best video + best audio |
| Download Directory | any folder | the OS Downloads folder |
| Filename Template | any template | `title [id]`, i.e. `%(title)s [%(id)s].%(ext)s` |

**Theme:** System / Dark / Light.

**Log level:** info (default) or debug.

**Tools (yt-dlp and ffmpeg):**

- Each Tool shows its Tool Path, its version, and how it was found (Auto-Detect or user-set).
- A user-set Tool Path always wins. Otherwise Auto-Detect searches PATH when the app starts.
- Choosing a binary runs it with its version flag (`--version` for yt-dlp, `-version` for ffmpeg). If that fails, an error is shown and the path is not saved.
- **Re-detect** runs Auto-Detect again without restarting the app.
- If yt-dlp is missing, the Downloads page shows a blocking banner with a link to Settings, and every Download action is disabled.
- If ffmpeg is missing, the Downloads page shows a warning banner and Merging choices are disabled (§4).

Settings save automatically when changed.

## 9. Persistence and logging

- All app data lives in `<home>/.config/amunduh/` on every OS ([ADR-0001](adr/0001-literal-config-dir-on-all-oses.md)).
- `db.sqlite` holds Settings, Downloads (Queue and Done List) and the window size. The schema is managed by migrations.
- A Download stores the Video ID, title, channel, duration, thumbnail URL, Format Choice, Download Directory, Filename Template, Download State, error message, output file path, Speed Summary and timestamps.
- Thumbnails are loaded from the network when shown. If loading fails, a placeholder is shown.
- Logs go to `logs/amunduh.YYYY-MM-DD.log` with daily rotation; files older than 14 days are deleted.
  - What is logged: yt-dlp command lines and stderr, state changes, and errors.
  - What is not logged: individual progress lines.

## 10. Error handling

- No error ever crashes the app. Each error is shown where it happened (inline, on the Queue row, or in a banner), or as an error toast when it has no natural place.
- Every error is also written to the log.
- There are no silent defaults or fallbacks. When something fails, the failure is visible.

## 11. Architecture

- A Cargo workspace with two crates:
  - `crates/amunduh-core`: no GUI dependency. Domain types, URL → Video ID parsing, the yt-dlp adapter (metadata, format list, process runner, progress/Stage parser), the SQLite store, settings, Tool detection and logging setup.
  - `crates/amunduh-app`: the Freya 0.5.x UI only. It is thin and calls into core.
- Test tooling may live in extra crates that the app never depends on, e.g. the fake yt-dlp in `crates/amunduh-fake-ytdlp` ([ADR-0002](adr/0002-fake-yt-dlp-in-its-own-test-only-crate.md)).
- Libraries:
  - `freya` 0.5.x for the UI
  - `tokio` for running yt-dlp and reading its output
  - `rusqlite` (bundled) and `rusqlite_migration` for the database
  - `rfd` for the folder and file pickers
  - `opener` for Play and Open folder
  - `which` for Auto-Detect
  - `tracing` and `tracing-appender` for logging
  - `thiserror` for errors
  - `serde`/`serde_json` for reading `yt-dlp -J`
  - Freya's `plot` feature (plotters) for the graph
  - the `dark-light` crate, only if Freya's `use_preferred_theme` does not update when the OS theme changes
- No code file longer than 300 lines.

## 12. Quality gates

- **Lint:** `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`.
- **Unit tests:** fixtures for URL parsing, `yt-dlp -J` format mapping, progress/Stage parsing, Filename Template rendering and Speed Summary maths.
- **E2E:** headless `freya-testing` UI flows that run against a **fake yt-dlp** script replaying recorded output, so they are deterministic and need no network.
- **Smoke test:** one opt-in test (`cargo test -- --ignored`) that downloads a short public Video from real YouTube.
