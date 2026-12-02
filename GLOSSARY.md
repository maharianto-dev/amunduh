# Amunduh

A desktop app for downloading single YouTube videos with yt-dlp, choosing formats and filenames per video, and keeping track of what was downloaded.

## Downloads

**Download**:
One unit of work: a single video together with its Format Choice, Download Directory and Filename Template.
_Avoid_: Job, task, item, entry

**Download State**:
Where a Download is in its lifecycle: Queued, Downloading, Done, Failed or Cancelled.
_Avoid_: Status

**Queue**:
The Downloads that are Queued, Downloading, Failed or Cancelled. Only one Download is Downloading at a time.
_Avoid_: Pending list, backlog

**Done List**:
The Downloads that finished successfully, kept so the user can play or locate the file.
_Avoid_: History, completed list, library

**Missing File**:
A Done Download whose output file no longer exists on disk.
_Avoid_: Broken download, deleted download

**Stage**:
One phase of a running Download: Downloading Video, Downloading Audio, or Merging.
_Avoid_: Step, phase, remuxing

**Speed Summary**:
The minimum, maximum and average download speed, total time and final size, recorded for a Download once it is Done.
_Avoid_: Stats, metrics

## Video and formats

**Video**:
A single YouTube video, identified by its 11-character video ID. Playlists are not Videos.
_Avoid_: Clip, media, URL

**Video Metadata**:
The title, channel, duration, thumbnail and available formats of a Video, as reported by yt-dlp.
_Avoid_: Info, details

**Format Choice**:
The pair of video selection and audio selection for a Download, where each side is a Generic Format, a Specific Format, or None, and at least one side is not None.
_Avoid_: Quality, preset

**Generic Format**:
A yt-dlp selector that resolves per Video: "best video" (`bv`), "best audio" (`ba`), or "best combined" (`b`, the best single file that already has video and audio, so it needs no Merging).
_Avoid_: Auto format, preset

**Specific Format**:
One concrete format offered by a particular Video, identified by its yt-dlp format ID.
_Avoid_: Stream, track

**Combined Format**:
A Specific Format that carries both video and audio, so no audio selection is needed.
_Avoid_: Progressive, muxed

**Merging**:
Joining a separate video stream and a separate audio stream into one file, done by ffmpeg. A Format Choice with both sides set needs Merging.
_Avoid_: Muxing, combining

## Output

**Download Directory**:
The folder where a Download's output file is written.
_Avoid_: Output folder, save path, target dir

**Filename Template**:
An ordered sequence of Tokens and Literals that yt-dlp expands into the output filename; the file extension is always appended.
_Avoid_: Filename format, output template, pattern

**Token**:
A placeholder in a Filename Template that yt-dlp fills from Video Metadata, such as title or upload date.
_Avoid_: Field, variable, tag

**Literal**:
Fixed user-typed text in a Filename Template, such as a separator.
_Avoid_: Separator, static text

## Settings

**Defaults**:
The Format Choice (Generic Formats only), Download Directory and Filename Template applied to a new Download unless the user overrides them for that Download.
_Avoid_: Preferences, global settings

**Override**:
A per-Download value that replaces one of the Defaults.
_Avoid_: Custom setting

**Tool**:
An external program the app depends on: yt-dlp (required for all Downloads) or ffmpeg (required for Merging).
_Avoid_: Dependency, binary

**Tool Path**:
The location of a Tool, either set by the user or found by Auto-Detect; a user-set path always wins.
_Avoid_: Binary path, executable

**Auto-Detect**:
The startup search of the system PATH for a Tool that has no user-set Tool Path.
_Avoid_: Discovery, lookup
