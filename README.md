# vcGALLERY

A vibe coded, simple and privacy focused alternative to the Windows Photos App.

Open it, and every photo and video on your PC is in one timeline. No account, no cloud, no web view.

**[Download the installer](https://github.com/rorgoroth/vcgallery/releases/latest)**

vcGALLERY is an independent project. It is not affiliated with or endorsed by Microsoft.

## Why

Windows 11 split the Photos app in two. The old app became a bare viewer, and the new Photos gallery is a web app delivered through OneDrive. vcGALLERY is a native, local gallery for photos and videos together, with no account and no sign-in.

## Features

- **One timeline.** Photos and videos are grouped by month and mixed together. Filter by All, Photos or Videos.
- **Favorites.** Heart any photo or video; the Favorites view collects them in the same timeline.
- **On this day.** Photos taken on today's date in earlier years (whatever the sort order), grouped by year, with a banner on the All view that you can hide until tomorrow.
- **Timeline scrubber.** A strip of years down the right edge of the grid: click or drag it to jump to any month, with the month shown as you drag. It appears when the library is taller than a couple of screens.
- **Folder tree.** Scans your Pictures and Videos folders by default; add any other folder. Every subfolder shows up in the sidebar with its own count.
- **Sorting.** Sort by recently added (the default: when vcGALLERY first found the file), by date taken, by date modified, or by file name (A to Z, grouped by the first letter). Adjustable tile size.
- **Select and delete.** Tick photos with the checkbox in their corner (Shift + click for a range) and press Delete to send them all to the Recycle Bin. Settings > Ask before deleting turns the confirmation off.
- **Two layouts.** Mosaic (the default) keeps each photo's shape and fills rows edge to edge; Grid crops every photo into a square tile. Switch in the gallery toolbar or in Settings.
- **Fast thumbnails.** Thumbnails come from the Windows shell thumbnail cache, the same one File Explorer uses. WebP support is built in; HEIC and RAW work when the matching Windows codecs are installed. iCloud and OneDrive online-only files show a cloud icon and are never downloaded in the background.
- **Viewer.** Click a photo or video and it opens in the same window; the back arrow or Esc returns to the gallery. Keyboard navigation, zoom up to 800% at full resolution, drag to pan with a zoom navigator in the corner, open file location, delete to the Recycle Bin, and rotate and save JPEG and PNG photos.
- **In-app video playback.** Uses Media Foundation with hardware decoding. Seek bar, volume, playback speed, loop, shuffle, zoom and pan, full screen, and controls that hide automatically. Plays what Windows can play — and Settings > Viewer can hand videos to your system's default video player instead.
- **Configurable mouse wheel.** The wheel can either step through items (the default) or zoom the photo in and out — Settings > Viewer > Mouse wheel. Ctrl + wheel does the other action either way.
- **Looks like Windows 11.** Mica backdrop, dark and light themes.
- **Instant start.** A SQLite index means the gallery opens immediately on later launches; a background rescan picks up changes.

- **Standalone.** vcGALLERY is a gallery you open and browse in, not a replacement system image viewer: it does not add itself to "Open with" or Default apps. You can still pass it a file, `vcgallery.exe <photo or video>`, to open it in the viewer with the rest of its folder.

### Keyboard shortcuts

| Where | Key | Action |
|---|---|---|
| Anywhere | Ctrl+1 / 2 / 3 | All, Photos, Videos |
| Anywhere | F5 | Rescan |
| Anywhere | + / - | Larger / smaller tiles |
| Gallery | Arrows, PgUp, PgDn, Home, End | Move selection |
| Gallery | Enter or Space | Open |
| Gallery | Shift + click or Shift + arrows | Select a range |
| Gallery | Ctrl + click | Select / unselect one |
| Gallery | Ctrl+A | Select all |
| Gallery | Delete | Move the selection to the Recycle Bin |
| Gallery | Esc | Clear the selection |
| Gallery | H | Add / remove favorite (selected tile) |
| Viewer | Left / Right (also PgUp, PgDn) | Previous / next item |
| Viewer | Home / End | First / last item |
| Viewer | H | Add / remove favorite (the heart button does the same) |
| Viewer | Mouse wheel | Previous / next item, or zoom in / out when set in Settings > Viewer; Ctrl + wheel does the other action, Shift + wheel pans while zoomed |
| Viewer | F5 | Start a slideshow from this item (the Slideshow button in the gallery header starts one from the first item of the view) |
| Viewer | Ctrl+S | Save a rotation (overwrites the file) |
| Viewer | Delete | Move to Recycle Bin |
| Viewer | Esc or Backspace | Leave zoom or full screen first, then go back to the gallery |
| Slideshow | Space | Pause / resume |
| Slideshow | Left / Right | Previous / next |
| Slideshow | S | Shuffle on / off |
| Slideshow | M | Mute videos |
| Slideshow | Esc | Exit (back to the viewer, or the gallery if it started there) |
| Video | Space, Enter or K | Play / pause |
| Video | J / L | Back / forward 10 s |
| Video | Shift+Left / Shift+Right | Back / forward 5 s |
| Video | Up / Down | Volume up / down |
| Video | M | Mute |
| Video | Shift+> / Shift+< | Faster / slower playback (0.25x to 2x) |
| Video | R | Repeat on / off |
| Video | S | Shuffle on / off (Next and the end of a video pick a random other video) |
| Video | + / - / 0 | Zoom in / out / back to fit (0 jumps to the start when not zoomed); arrows pan while zoomed |
| Video | F | Full screen (Esc leaves it) |
| Video | 0-9 | Jump to 0%-90% |

## Privacy

vcGALLERY has no account, makes no network requests, and sends no telemetry. The index is stored locally in `%LOCALAPPDATA%\vcGALLERY`. Your files are only read, except when you choose Delete, which sends them to the Recycle Bin, or Save, which overwrites a photo with your rotation.

## Install

Download `vcGALLERY-vX.Y.Z-setup.exe` from the [latest release](https://github.com/rorgoroth/vcgallery/releases/latest) and run it. It installs for your account only (no admin prompt), adds vcGALLERY to the Start menu, and can be removed from Settings > Apps. For a silent install use `/VERYSILENT`.

Requires Windows 10 or 11, x64.

- HEVC (H.265) video needs Microsoft's HEVC Video Extension from the Microsoft Store. HEIC photos need the HEIF Image Extensions.
- The installer is not code-signed, so SmartScreen may show a warning. Choose "More info", then "Run anyway".

### Uninstall

Remove it from Windows Settings > Apps. To remove the index and settings too, delete the `%LOCALAPPDATA%\vcGALLERY` folder.

## Build from source

Requirements: stable Rust with the MSVC toolchain, and Visual Studio Build Tools with the "Desktop development with C++" workload.

```
cargo run --release -p vcgallery
```

Tip: if the build fails with path-too-long errors, enable Windows long paths or move the checkout closer to the drive root, and set `CARGO_TARGET_DIR` to a short path such as `C:\t\ig`.

## Project layout

- `crates/core`: media model, folder scan, SQLite index, timeline layout. No Windows APIs; unit-tested.
- `crates/win`: shell thumbnails, WIC decoding, property metadata, Explorer actions, Media Foundation video player.
- `crates/app`: Slint UI and wiring (`crates/app/ui`).

## License

vcGALLERY is released under the [MIT License](LICENSE).

The UI is built with [Slint](https://slint.dev), used under the Slint Royalty-free License 2.0. That license requires one of two attributions: show the `AboutSlint` widget in an About screen reachable from the application, or show the Slint badge on a public web page (preferably where the binaries are downloaded). vcGALLERY does the first: Settings has an About section containing the `AboutSlint` widget.
