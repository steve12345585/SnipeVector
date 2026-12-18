# Snipe Vector app icon

**Mark:** the Snipe Vector emblem — a metallic "SV" monogram with the Snipe scope badge.

**Provenance:** the owner's original artwork, supplied as `SNIPEVector-icon.png` (800 px) and
`SNIPEVector-WORD.png`. `snipevector.svg` is the canonical artwork; it currently embeds the raster
original (a true vector trace is pending — see the root `BRANDING-ASSETS-NEEDED.md`). Licence: see
`LICENSE.txt`.

## Files

| File | What | Used by |
|---|---|---|
| `snipevector.svg` | master vector (raster-embedded for now) | source for everything below |
| `snipevector-small.svg` | lighter vector | `hicolor/scalable` |
| `snipevector-1024.png` | full tile, 1024 px | docs, store listings |
| `snipevector-macos-512.png` | tile with Apple margin, 512 px | runtime Dock icon (`apps/snipevector/src/main.rs`) |
| `snipevector.icns` | macOS icon set, 16 to 1024 px | `cargo xtask bundle` (`CFBundleIconFile`) |
| `snipevector.ico` | Windows icon, 16 to 256 px | `apps/snipevector/build.rs` (embedded in the `.exe`) |
| `hicolor/<size>/apps/com.snipebrowser.snipe-vector.png` | Linux theme icons, 16 to 512 px; the 256 one is also the runtime icon on Windows and Linux, the 128 one the brand mark in the app bar and About box (`crates/ui-egui/src/brand.rs`) | `packaging/linux/com.snipebrowser.snipe-vector.desktop` |
| `hicolor/scalable/apps/com.snipebrowser.snipe-vector.svg` | Linux scalable icon | as above |
| `snipevector-nightly.png` | the full tile with a deeper field, 1024 px — **still pre-rename art** | the Nightly feed's art (`packaging/nightly-icons.py`) |
| `snipevector-nightly-1024.png` | nightly `.app` master — **still pre-rename art** | the Nightly `.app` |
| `snipevector-nightly.ico` | Windows icons for the Nightly executable — **still pre-rename art** | `apps/snipevector/build.rs` when built for `nightly-v1` |
| `snipevector-nightly.icns` | macOS icon set for the Nightly `.app` — **still pre-rename art** | `packaging/macos/nightly.sh` |

## How it reaches each OS

- **macOS:** the app sets the Dock / app-switcher icon at runtime (`ViewportBuilder::with_icon`); the
  `.app` from `cargo xtask bundle` carries `snipevector.icns`.
- **Windows:** `build.rs` embeds `snipevector.ico` and VERSIONINFO with `winresource` (taskbar, Start
  menu, Explorer, Alt-Tab); the runtime icon covers the title bar.
- **Linux:** install `packaging/linux/com.snipebrowser.snipe-vector.desktop` to `share/applications/` and
  `hicolor/` to `share/icons/`. The app sets its Wayland app ID / X11 class to
  `com.snipebrowser.snipe-vector`, so the dock matches the window to the launcher.

## Regenerate

Edit or replace `snipevector.svg` (and `snipevector-small.svg`), then run `packaging/icons.sh`
(needs `resvg`; `iconutil` on macOS for the `.icns`). It writes every PNG, the `.ico` (via
`cargo xtask ico`) and the `.icns`.

The Nightly art comes from the committed stable art: `python3 packaging/nightly-icons.py` solves each
pixel's field contribution from a palette, adds a deeper field and leaves the figure alone. The
upstream palette it expects (`#e8573f` field etc.) predates the Snipe artwork — regenerate nightly art
once a Snipe palette is settled.
