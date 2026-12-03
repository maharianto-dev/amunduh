# Packaging and app icon

The source artwork lives in `resources/` (gitignored, local only). Exported copies are in `crates/amunduh-app/assets/`.

## Linux

winit ignores the window icon on Wayland. The compositor takes the icon from the `.desktop` file whose name matches the app id `dev.maharianto.Amunduh` (set in `crates/amunduh-app/src/main_window.rs`). Run `packaging/linux/install-desktop-entry.sh`. On X11 the window icon set in code is used.

## Windows

The window and taskbar icon is set in code. `crates/amunduh-app/build.rs` embeds `assets/amunduh.ico` into the .exe via `embed-resource` (`amunduh.rc`). A Windows build fails if the resource compiler is missing.

## macOS

macOS windows have no title-bar icon. The Dock icon comes from the app bundle. Install with `cargo install cargo-bundle`, then on a Mac run `cargo bundle --release -p amunduh-app`. The metadata is `[package.metadata.bundle]` in `crates/amunduh-app/Cargo.toml`.

## Regenerating icons

Commands (ImageMagick 7), from the repo root, with `SRC` the source PNG in `resources/`:

```sh
magick "$SRC" -trim +repage -background none -gravity center -extent "%[fx:max(w,h)*1.04]x%[fx:max(w,h)*1.04]" /tmp/sq.png
for n in 128 256; do magick /tmp/sq.png -filter Lanczos -resize ${n}x${n} -strip PNG32:crates/amunduh-app/assets/logo-$n.png; done
for n in 32 128 256 512 1024; do magick /tmp/sq.png -filter Lanczos -resize ${n}x${n} -strip PNG32:crates/amunduh-app/assets/icons/${n}x${n}.png; done
magick /tmp/sq.png -define icon:auto-resize=256,128,64,48,32,24,16 crates/amunduh-app/assets/amunduh.ico
cp crates/amunduh-app/assets/logo-256.png packaging/linux/icons/hicolor/256x256/apps/dev.maharianto.Amunduh.png
```
