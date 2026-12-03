# amunduh-fake-ytdlp

Dev-only fake `yt-dlp` binary for E2E tests. Instead of talking to the network it replays recorded stdout, stderr and an exit code from a scenario directory.

## Building

```sh
cargo build -p amunduh-fake-ytdlp
```

The binary is at `target/debug/fake-yt-dlp` (`fake-yt-dlp.exe` on Windows).

## Scenario layout

Point `FAKE_YTDLP_SCENARIO` at a directory containing one subdirectory per mode: `version/`, `metadata/`, `download/`. Each mode directory holds:

| File | Required | Meaning |
| --- | --- | --- |
| `stdout.txt` | yes | replayed to stdout, line by line (flushed after each line) |
| `stderr.txt` | yes | replayed to stderr in full |
| `exit_code` | yes | integer exit code, surrounding whitespace trimmed |
| `line_delay_ms` | no | integer delay in milliseconds between stdout lines |

A missing/unreadable required file or a bad integer prints an error naming the file path to stderr and exits with code 2. There are no defaults for required files.

## Env vars

- `FAKE_YTDLP_SCENARIO` (optional): path to the scenario directory. If unset, the binary falls back to a sidecar file next to the executable named `<exe file name>.scenario` — e.g. `/tmp/x/yt-dlp.scenario`, or `yt-dlp.exe.scenario` on Windows — and uses its contents (trimmed of surrounding whitespace) as the path. This is how copies renamed to `yt-dlp` / `ffmpeg` find their scenario when spawned without env vars. If neither is available → `fake-yt-dlp: FAKE_YTDLP_SCENARIO is not set and no sidecar <path> exists` on stderr, exit code 2.
- `FAKE_YTDLP_ARGS_LOG` (optional): if set, each invocation appends one line to that file before replaying — its args (excluding argv[0]) as a JSON array followed by `\n`.

## Mode selection from args

1. Any arg `--version` or `-version` (ffmpeg's spelling) → `version`
2. Else any arg `-J` or `--dump-single-json` → `metadata`
3. Else → `download`
