//! The data source behind the UI: the real library (gallery-core + gallery-win) or
//! the mock one. Everything the UI needs goes through [`Backend`] (owned by the
//! UI thread) or [`Platform`] (a `Copy` token usable from worker threads).

use std::io::Write as _;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Result;
use gallery_core::library::{LibraryConfig, LibraryEvent, LibraryHandle};
use gallery_core::timeline::{Row, Section};
use gallery_core::{Filter, MediaItem, MetadataProvider, NoMetadata, SortKey};
use gallery_win::{Rgba, ThumbnailService};

use crate::mock::{self, MockLibrary, MockThumbs};

/// Receives library events on a background thread.
pub type EventSink = Arc<dyn Fn(LibraryEvent) + Send + Sync>;
/// Receives finished thumbnails on a worker thread.
pub type ThumbSink = Arc<dyn Fn(u64, Result<Rgba>) + Send + Sync>;

/// Setting keys the app persists.
pub mod keys {
    pub const SORT: &str = "sort";
    /// "0": Delete goes straight to the Recycle Bin without asking.
    pub const CONFIRM_DELETE: &str = "confirm_delete";
    pub const TILE_SIZE: &str = "tile_size";
    pub const NAV_COLLAPSED: &str = "nav_collapsed";
    /// Written by `LibraryHandle::set_roots` (newline-separated paths).
    pub const ROOTS: &str = "roots";
    /// The day (YYYY-MM-DD) the user hid the "On this day" banner.
    pub const OTD_DISMISSED: &str = "otd_dismissed";
    /// Slideshow: seconds per photo, and whether the order is shuffled.
    pub const SLIDE_INTERVAL: &str = "slideshow_interval";
    pub const SLIDE_SHUFFLE: &str = "slideshow_shuffle";
    /// The app window: "x,y,width,height,maximized" in physical pixels.
    pub const MAIN_WINDOW: &str = "main_window";
    /// Gallery layout: "grid" (square tiles) or "mosaic" (aspect-ratio rows).
    pub const VIEW_MODE: &str = "view_mode";
    /// The viewer's mouse wheel: "navigate" (previous / next item) or "zoom".
    pub const WHEEL_ACTION: &str = "wheel_action";
}

/// What the app knows before the first event arrives.
pub struct Startup {
    pub settings: HashMap<String, String>,
    pub roots: Vec<PathBuf>,
    /// The library was started without a scan (the app opened a single file);
    /// the app asks for one the first time a library view is shown.
    pub scan_deferred: bool,
}

pub enum Backend {
    Real { library: LibraryHandle, thumbs: ThumbnailService },
    Mock { library: MockLibrary, thumbs: MockThumbs },
}

impl Backend {
    /// Open the real library at `db_path`. Settings (including the saved
    /// folders) are read from the index *before* the library thread starts, so
    /// the first scan already uses the user's folders.
    pub fn real(db_path: PathBuf, scan_on_start: bool, thumb_size: u32, events: EventSink, on_thumb: ThumbSink) -> (Backend, Startup) {
        if let Some(dir) = db_path.parent() {
            if let Err(e) = std::fs::create_dir_all(dir) {
                log::warn!("could not create {}: {e}", dir.display());
            }
        }
        let mut settings = HashMap::new();
        match gallery_core::index::Index::open(&db_path) {
            Ok(index) => {
                for key in
                    [keys::SORT, keys::TILE_SIZE, keys::NAV_COLLAPSED, keys::ROOTS, keys::OTD_DISMISSED, keys::SLIDE_INTERVAL, keys::SLIDE_SHUFFLE, keys::MAIN_WINDOW, keys::VIEW_MODE, keys::WHEEL_ACTION, keys::CONFIRM_DELETE]
                {
                    match index.get_setting(key) {
                        Ok(Some(v)) => {
                            settings.insert(key.to_string(), v);
                        }
                        Ok(None) => {}
                        Err(e) => log::warn!("reading setting {key}: {e}"),
                    }
                }
            }
            Err(e) => log::warn!("could not open index to read settings: {e:#}"),
        }
        let roots = startup_roots(settings.get(keys::ROOTS).map(String::as_str), gallery_win::default_media_folders);
        let config = LibraryConfig { db_path, roots: roots.clone(), scan_on_start };
        let library = gallery_core::library::start(config, Arc::new(gallery_win::ShellMetadata), move |ev| events(ev));
        let thumbs = ThumbnailService::new(thumb_size, move |key, result| on_thumb(key, result));
        (Backend::Real { library, thumbs }, Startup { settings, roots, scan_deferred: !scan_on_start })
    }

    pub fn mock(count: usize, scan_on_start: bool, thumb_size: u32, events: EventSink, on_thumb: ThumbSink) -> (Backend, Startup) {
        let library = MockLibrary::start(count, scan_on_start, events);
        let thumbs = MockThumbs::new(thumb_size, on_thumb);
        (Backend::Mock { library, thumbs }, Startup { settings: HashMap::new(), roots: mock::mock_roots(), scan_deferred: !scan_on_start })
    }

    pub fn platform(&self) -> Platform {
        match self {
            Backend::Real { .. } => Platform::Real,
            Backend::Mock { .. } => Platform::Mock,
        }
    }

    pub fn rescan(&self) {
        match self {
            Backend::Real { library, .. } => library.rescan(),
            Backend::Mock { library, .. } => library.rescan(),
        }
    }

    pub fn set_roots(&self, roots: Vec<PathBuf>) {
        match self {
            Backend::Real { library, .. } => library.set_roots(roots),
            Backend::Mock { library, .. } => library.set_roots(roots),
        }
    }

    pub fn forget_many(&self, paths: Vec<PathBuf>) {
        match self {
            Backend::Real { library, .. } => library.forget_many(paths),
            Backend::Mock { library, .. } => library.forget_many(paths),
        }
    }

    pub fn set_favorite(&self, path: PathBuf, favorite: bool) {
        match self {
            Backend::Real { library, .. } => library.set_favorite(path, favorite),
            Backend::Mock { library, .. } => library.set_favorite(path, favorite),
        }
    }

    #[allow(dead_code)] // settings are read up front; kept for completeness
    pub fn get_setting(&self, key: &str) -> Option<String> {
        match self {
            Backend::Real { library, .. } => library.get_setting(key),
            Backend::Mock { library, .. } => library.get_setting(key),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) {
        match self {
            Backend::Real { library, .. } => library.set_setting(key, value),
            Backend::Mock { library, .. } => library.set_setting(key, value),
        }
    }

    /// Queue a thumbnail; the result arrives through the `ThumbSink`.
    pub fn request_thumbnail(&self, id: i64, path: &Path) {
        match self {
            Backend::Real { thumbs, .. } => thumbs.request(id as u64, path.to_path_buf()),
            Backend::Mock { thumbs, .. } => thumbs.request(id as u64),
        }
    }

    pub fn set_thumbnail_size(&self, size: u32) {
        match self {
            Backend::Real { thumbs, .. } => thumbs.set_size(size),
            Backend::Mock { thumbs, .. } => thumbs.set_size(size),
        }
    }

    pub fn thumbnail_size(&self) -> u32 {
        match self {
            Backend::Real { thumbs, .. } => thumbs.size(),
            Backend::Mock { thumbs, .. } => thumbs.size(),
        }
    }

    pub fn clear_pending_thumbnails(&self) {
        match self {
            Backend::Real { thumbs, .. } => thumbs.clear_pending(),
            Backend::Mock { thumbs, .. } => thumbs.clear_pending(),
        }
    }

    pub fn group_by_month(&self, items: &[MediaItem], key: SortKey, filter: Filter) -> Vec<Section> {
        if key == SortKey::Name {
            // The name sort is a pure computation, shared by both backends.
            return gallery_core::timeline::group_by_name(items, filter);
        }
        match self {
            Backend::Real { .. } => gallery_core::timeline::group_by_month(items, key, filter),
            Backend::Mock { .. } => mock::group_by_month(items, key, filter),
        }
    }

    pub fn layout_rows(&self, sections: &[Section], columns: usize) -> Vec<Row> {
        match self {
            Backend::Real { .. } => gallery_core::timeline::layout_rows(sections, columns),
            Backend::Mock { .. } => mock::layout_rows(sections, columns),
        }
    }
}

/// Blocking platform operations, safe to call from any thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Real,
    Mock,
}

impl Platform {
    /// Full-quality image for the viewer, fitted to `max_w` x `max_h`.
    pub fn decode(self, id: i64, path: &Path, max_w: u32, max_h: u32) -> Result<Rgba> {
        match self {
            Platform::Real => gallery_win::decode_image(path, max_w, max_h),
            Platform::Mock => mock::decode(id, max_w, max_h),
        }
    }

    /// Whether reading the file would make OneDrive, iCloud, ... download it.
    pub fn is_cloud_only(self, path: &Path) -> bool {
        match self {
            Platform::Real => gallery_win::is_cloud_placeholder(path),
            Platform::Mock => false,
        }
    }

    /// A large frame of a video for the viewer.
    pub fn video_frame(self, id: i64, path: &Path, size: u32) -> Result<Rgba> {
        match self {
            Platform::Real => gallery_win::shell_thumbnail(path, size),
            Platform::Mock => mock::decode(id, size, size),
        }
    }

    /// Keep the screen on while a slideshow runs (UI thread only).
    pub fn keep_awake(self, on: bool) {
        match self {
            Platform::Real => gallery_win::keep_display_awake(on),
            Platform::Mock => log::debug!("mock: keep awake {on}"),
        }
    }

    pub fn open_with_default(self, path: &Path) -> Result<()> {
        match self {
            Platform::Real => gallery_win::open_with_default(path),
            Platform::Mock => mock::log_action("open", path),
        }
    }

    /// Rotate a photo on disk. Returns its new size and modified time (`None`
    /// in mock mode, where there is no file).
    pub fn save_rotation(self, path: &Path, turns: u8) -> Result<Option<(u64, i64)>> {
        match self {
            Platform::Real => save_rotation(path, turns).map(Some),
            Platform::Mock => mock::log_action("save rotation", path).map(|()| None),
        }
    }

    /// Reads photo / video metadata (date taken, size, duration).
    pub fn metadata_provider(self) -> Arc<dyn MetadataProvider> {
        match self {
            Platform::Real => Arc::new(gallery_win::ShellMetadata),
            Platform::Mock => Arc::new(NoMetadata),
        }
    }

    pub fn reveal(self, path: &Path) -> Result<()> {
        match self {
            Platform::Real => gallery_win::reveal_in_explorer(path),
            Platform::Mock => mock::log_action("reveal", path),
        }
    }

    pub fn recycle(self, path: &Path) -> Result<()> {
        match self {
            Platform::Real => gallery_win::move_to_recycle_bin(path),
            Platform::Mock => mock::log_action("recycle", path),
        }
    }

    pub fn pick_folder(self, owner: isize, existing: &[PathBuf]) -> Option<PathBuf> {
        match self {
            Platform::Real => gallery_win::pick_folder(owner),
            Platform::Mock => mock::pick_folder(existing),
        }
    }
}

/// Write the rotated picture beside the original, then swap it in, so a
/// failure part-way never leaves a damaged photo behind.
fn save_rotation(path: &Path, turns: u8) -> Result<(u64, i64)> {
    let data = std::fs::read(path)?;
    let rotated = gallery_core::rotate::rotate_file(path, &data, turns)?;
    let (temp, mut file) = create_temp(path)?;
    // On disk before the original goes, so a power cut can't leave it empty.
    let written = file.write_all(&rotated).and_then(|()| file.sync_all());
    drop(file);
    if let Err(e) = written {
        let _ = std::fs::remove_file(&temp);
        return Err(e.into());
    }
    if let Err(e) = gallery_win::replace_file(path, &temp) {
        recover_replace(path, &temp, e)?;
    }
    let meta = std::fs::metadata(path)?;
    let modified = meta.modified()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    Ok((meta.len(), modified))
}

/// A new file beside `path`. An existing one is never reused: it may be the
/// only copy left by an earlier failed save.
fn create_temp(path: &Path) -> Result<(PathBuf, std::fs::File)> {
    let mut n = 0;
    loop {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(if n == 0 { ".vcg-tmp".to_string() } else { format!(".{n}.vcg-tmp") });
        let temp = path.with_file_name(name);
        match std::fs::File::create_new(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 100 => n += 1,
            Err(e) => return Err(e.into()),
        }
    }
}

/// Swapping `temp` in failed. Windows can fail with the original already
/// gone, so `temp` is only deleted while the original is still there.
fn recover_replace(path: &Path, temp: &Path, error: anyhow::Error) -> Result<()> {
    let kept = || format!("the rotated copy is kept as {}", temp.display());
    match path.try_exists() {
        Ok(true) => {
            let _ = std::fs::remove_file(temp);
            Err(error)
        }
        Ok(false) if std::fs::rename(temp, path).is_ok() => Ok(()),
        _ => Err(error.context(kept())),
    }
}

/// The folders to scan at launch. The defaults apply only while no list has
/// been saved: an empty saved list means the user removed every folder.
fn startup_roots(saved: Option<&str>, defaults: impl FnOnce() -> Vec<PathBuf>) -> Vec<PathBuf> {
    saved.map_or_else(defaults, parse_roots)
}

/// Roots are stored one path per line.
pub fn parse_roots(s: &str) -> Vec<PathBuf> {
    s.lines().map(str::trim).filter(|l| !l.is_empty()).map(PathBuf::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_swap_never_loses_both_copies() {
        let dir = std::env::temp_dir().join(format!("vcgallery-swap-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let photo = dir.join("photo.jpg");
        std::fs::write(&photo, "old").unwrap();

        let (temp, _) = create_temp(&photo).unwrap();
        let (second, _) = create_temp(&photo).unwrap();
        assert_ne!(temp, second);
        std::fs::write(&temp, "new").unwrap();

        // Original still there: the copy goes, the error stays.
        assert!(recover_replace(&photo, &second, anyhow::anyhow!("no")).is_err());
        assert!(!second.exists());
        // Original gone: the copy takes its place.
        std::fs::remove_file(&photo).unwrap();
        recover_replace(&photo, &temp, anyhow::anyhow!("no")).unwrap();
        assert_eq!(std::fs::read_to_string(&photo).unwrap(), "new");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn saving_a_rotation_overwrites_the_photo() {
        let dir = std::env::temp_dir().join(format!("vcgallery-rotate-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let photo = dir.join("photo.jpg");
        std::fs::write(&photo, [0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0xFF, 0xD9]).unwrap();
        let (size, _) = save_rotation(&photo, 1).unwrap();
        assert_eq!(size, std::fs::read(&photo).unwrap().len() as u64);
        assert!(size > 8, "an orientation tag was added");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no temporary file is left");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn default_folders_only_until_a_list_is_saved() {
        let defaults = || vec![PathBuf::from("pictures")];
        assert_eq!(startup_roots(None, defaults), defaults());
        assert_eq!(startup_roots(Some(""), defaults), Vec::<PathBuf>::new());
        assert_eq!(startup_roots(Some("photos"), defaults), vec![PathBuf::from("photos")]);
    }
}
