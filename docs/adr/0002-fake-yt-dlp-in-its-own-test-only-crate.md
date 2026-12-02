# The fake yt-dlp lives in its own test-only crate

E2E tests run the app against a fake yt-dlp that replays recorded stdout, stderr and exit codes (spec §12), so they are deterministic and need no network. The fake is a Rust binary in its own workspace crate, `crates/amunduh-fake-ytdlp`, next to the two product crates (`amunduh-core`, `amunduh-app`) that spec §11 describes. We chose a Rust binary over a shell script so the same fake runs on Linux, Windows and macOS. We put it in a separate crate so the fake never ships inside the app and test-only dependencies stay out of the product crates.

## Considered Options

- **Shell/Python script:** rejected. It would need a separate Windows variant, plus an interpreter on every machine that runs the tests.
- **Extra `[[bin]]` in `amunduh-app` or `amunduh-core`:** rejected. The fake would be built and installed with the product, and its dependencies would mix with product dependencies.

## Consequences

- Spec §11's "two crates" means the two **product** crates. Test tooling may add more crates without changing that rule.
- The app never depends on this crate, and it is `publish = false`. The shipped app always runs the real yt-dlp found by Auto-Detect or a user-set Tool Path. The real binary is covered by the opt-in smoke test (`cargo test -- --ignored`).
- Tests in other crates cannot use `CARGO_BIN_EXE_fake-yt-dlp`. They must build the fake (`cargo build -p amunduh-fake-ytdlp`) and point the yt-dlp Tool Path at the binary in `target/`.
