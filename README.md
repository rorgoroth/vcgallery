# vcGALLERY

A vibe coded, simple and privacy focused alternative to the Windows Photos App.

A native, local gallery for your photos and videos. No account, no cloud, no web view.

**[Download the installer](https://github.com/rorgoroth/vcgallery/releases/latest)**

## Features

- One timeline for photos and videos, with Favorites, On this day and a folder tree.
- Sort by recently added (default), date taken, date modified or name. Mosaic or grid layout.
- Select several items and delete them together. Confirmation can be turned off in Settings.
- Viewer with zoom, slideshow, and rotate and save for JPEG and PNG.
- Built-in video playback and WebP support. HEIC, RAW and HEVC need the matching Windows codecs.
- Scans your Pictures and Videos folders; add any others. Online-only OneDrive and iCloud files are never downloaded in the background.

It does not register itself as an image viewer unless you tick that option in the installer. To open a single file, run `vcgallery.exe <file>`.

## Install

Run `vcGALLERY-vX.Y.Z-setup.exe` from the latest release. It needs Windows 10 or 11 (x64) and no admin rights. Use `/VERYSILENT` for a silent install.

The installer is not code-signed, so if SmartScreen warns you, choose "More info", then "Run anyway".

To uninstall, use Settings > Apps. Delete `%LOCALAPPDATA%\vcGALLERY` to remove the index and settings too.

## Keyboard shortcuts

| Key | Action |
|---|---|
| Ctrl+1 / 2 / 3 | All, Photos, Videos |
| Arrows, Enter | Move, open |
| Shift+click or Shift+arrows | Select a range |
| Ctrl+click, Ctrl+A | Select one, select all |
| Delete | Move to Recycle Bin |
| Esc | Back, or clear the selection |
| H | Favorite |
| F5 | Rescan (gallery), slideshow (viewer) |
| + / - | Larger / smaller tiles |
| Ctrl+S | Save a rotation |
| Space, J / L, M, F | Video: play/pause, skip 10 s, mute, full screen |

## Privacy

No network requests and no telemetry. The index stays in `%LOCALAPPDATA%\vcGALLERY`. Your files are only changed when you delete (to the Recycle Bin) or save a rotation.

## Build from source

Needs stable Rust (MSVC) and Visual Studio Build Tools with "Desktop development with C++".

```
cargo run --release -p vcgallery
```

If the build fails with path-too-long errors, set `CARGO_TARGET_DIR` to a short path.

The code is split into `crates/core` (platform-independent logic), `crates/win` (Windows APIs) and `crates/app` (Slint UI).

## License

[MIT](LICENSE). Not affiliated with or endorsed by Microsoft.

The UI is built with [Slint](https://slint.dev) under the Slint Royalty-free License 2.0; the required `AboutSlint` attribution is in Settings > About.
