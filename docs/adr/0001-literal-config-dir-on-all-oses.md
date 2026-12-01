# App data lives in `~/.config/amunduh` on every OS

The SQLite database (`db.sqlite`) and the `logs/` folder live in `<home>/.config/amunduh/` on Linux, macOS and Windows alike, instead of each OS's native location (`%APPDATA%` on Windows, `~/Library/Application Support` on macOS). We chose one predictable path that users can find and back up the same way on every machine, over following platform conventions.

## Consequences

- Do not "fix" this by switching to a platform-dirs crate: moving existing users' data would need a migration.
- On Windows the folder is `C:\Users\<user>\.config\amunduh\`, which is unusual there but intended.
