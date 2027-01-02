//! Built-in WebP support, so WebP does not depend on the Windows codec
//! ("WebP Image Extensions") being installed.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use anyhow::{ensure, Context, Result};
use chrono::{FixedOffset, Local, NaiveDateTime, TimeZone};
use image_webp::WebPDecoder;

/// The most pixels decoded at once: the largest plain WebP (16384 x 16384),
/// 1 GiB as RGBA. An extended header can claim far more, and a failed
/// allocation ends the program.
const MAX_PIXELS: u64 = 1 << 28;

/// What the library index needs to know, read without decoding any pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Info {
    /// As displayed: EXIF rotation already applied.
    pub width: u32,
    /// As displayed: EXIF rotation already applied.
    pub height: u32,
    /// EXIF date taken, Unix seconds UTC.
    pub taken: Option<i64>,
}

/// A decoded image, still in its stored orientation.
pub struct Decoded {
    pub width: u32,
    pub height: u32,
    /// Straight (not premultiplied) RGBA.
    pub pixels: Vec<u8>,
    /// EXIF orientation, 1..=8 (1 = upright).
    pub orientation: u16,
}

#[derive(Default)]
struct Exif {
    orientation: Option<u16>,
    taken: Option<i64>,
}

pub fn is_webp(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("webp"))
}

fn open(path: &Path) -> Result<WebPDecoder<BufReader<File>>> {
    let file = File::open(path).with_context(|| format!("opening {}", path.display()))?;
    WebPDecoder::new(BufReader::new(file)).with_context(|| format!("reading WebP {}", path.display()))
}

fn read_exif(decoder: &mut WebPDecoder<BufReader<File>>) -> Exif {
    // Broken metadata must not stop the picture from showing.
    decoder.exif_metadata().ok().flatten().map(|data| parse_exif(&data)).unwrap_or_default()
}

pub fn info(path: &Path) -> Result<Info> {
    let mut decoder = open(path)?;
    let exif = read_exif(&mut decoder);
    let (mut width, mut height) = decoder.dimensions();
    if exif.orientation.is_some_and(|o| o >= 5) {
        std::mem::swap(&mut width, &mut height);
    }
    Ok(Info { width, height, taken: exif.taken })
}

/// Decode the whole image. Animated files give their first frame.
pub fn decode(path: &Path) -> Result<Decoded> {
    let mut decoder = open(path)?;
    let orientation = read_exif(&mut decoder).orientation.unwrap_or(1);
    let (width, height) = decoder.dimensions();
    ensure!(u64::from(width) * u64::from(height) <= MAX_PIXELS, "WebP image too large ({width} x {height})");
    let len = decoder.output_buffer_size().context("WebP image too large")?;
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(len).context("not enough memory for this WebP image")?;
    pixels.resize(len, 0);
    decoder.read_image(&mut pixels).with_context(|| format!("decoding WebP {}", path.display()))?;
    if !decoder.has_alpha() {
        pixels = pixels.as_chunks::<3>().0.iter().flat_map(|&[r, g, b]| [r, g, b, 255]).collect();
    }
    Ok(Decoded { width, height, pixels, orientation })
}

/// Orientation and date taken from an EXIF (TIFF structured) block.
fn parse_exif(data: &[u8]) -> Exif {
    let data = data.strip_prefix(b"Exif\0\0").unwrap_or(data);
    let le = match data.get(..2) {
        Some(b"II") => true,
        Some(b"MM") => false,
        _ => return Exif::default(),
    };
    let tiff = Tiff { data, le };

    let mut exif = Exif::default();
    let mut sub_ifd = None;
    for (tag, entry) in tiff.u32(4).map(|o| tiff.entries(o)).unwrap_or_default() {
        match tag {
            0x0112 => exif.orientation = tiff.u16(entry + 8).filter(|o| (1..=8).contains(o)),
            0x8769 => sub_ifd = tiff.u32(entry + 8),
            _ => {}
        }
    }

    let (mut taken, mut offset) = (None, None);
    for (tag, entry) in sub_ifd.map(|o| tiff.entries(o)).unwrap_or_default() {
        match tag {
            0x9003 => taken = tiff.ascii(entry),
            0x9011 => offset = tiff.ascii(entry),
            _ => {}
        }
    }
    exif.taken = taken.and_then(|t| unix_time(t, offset));
    exif
}

struct Tiff<'a> {
    data: &'a [u8],
    le: bool,
}

impl<'a> Tiff<'a> {
    fn bytes<const N: usize>(&self, at: usize) -> Option<[u8; N]> {
        self.data.get(at..at.checked_add(N)?)?.try_into().ok()
    }

    fn u16(&self, at: usize) -> Option<u16> {
        self.bytes(at).map(if self.le { u16::from_le_bytes } else { u16::from_be_bytes })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        self.bytes(at).map(if self.le { u32::from_le_bytes } else { u32::from_be_bytes })
    }

    /// `(tag, offset of the 12 byte entry)` for each entry of the IFD at `at`.
    fn entries(&self, at: u32) -> Vec<(u16, usize)> {
        let at = at as usize;
        let count = self.u16(at).unwrap_or(0) as usize;
        (0..count)
            .map_while(|i| {
                let entry = at.checked_add(2 + i * 12)?;
                Some((self.u16(entry)?, entry))
            })
            .collect()
    }

    /// Text value of an entry too long to be stored inline (dates, offsets).
    fn ascii(&self, entry: usize) -> Option<&'a str> {
        let len = self.u32(entry + 4)? as usize;
        let at = self.u32(entry + 8)? as usize;
        let raw = self.data.get(at..at.checked_add(len)?)?;
        std::str::from_utf8(raw).ok().map(|s| s.trim_end_matches('\0').trim())
    }
}

/// `YYYY:MM:DD HH:MM:SS`, in the camera's UTC offset if it recorded one,
/// otherwise local time (as Windows reads it).
fn unix_time(taken: &str, offset: Option<&str>) -> Option<i64> {
    let naive = NaiveDateTime::parse_from_str(taken, "%Y:%m:%d %H:%M:%S").ok()?;
    let time = match offset.and_then(|o| o.parse::<FixedOffset>().ok()) {
        Some(zone) => zone.from_local_datetime(&naive).earliest()?.timestamp(),
        None => Local.from_local_datetime(&naive).earliest()?.timestamp(),
    };
    Some(time)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image_webp::{ColorType, WebPEncoder};

    /// EXIF with an orientation, a date taken and a UTC offset.
    fn exif(orientation: u16, le: bool) -> Vec<u8> {
        let u16b = |v: u16| if le { v.to_le_bytes() } else { v.to_be_bytes() };
        let u32b = |v: u32| if le { v.to_le_bytes() } else { v.to_be_bytes() };
        let mut d = Vec::new();
        let entry = |d: &mut Vec<u8>, tag: u16, kind: u16, count: u32, value: [u8; 4]| {
            d.extend(u16b(tag));
            d.extend(u16b(kind));
            d.extend(u32b(count));
            d.extend(value);
        };
        d.extend(if le { b"II" } else { b"MM" });
        d.extend(u16b(42));
        d.extend(u32b(8));
        // IFD0 at 8: two entries, ends at 38.
        d.extend(u16b(2));
        let o = u16b(orientation);
        entry(&mut d, 0x0112, 3, 1, [o[0], o[1], 0, 0]);
        entry(&mut d, 0x8769, 4, 1, u32b(38));
        d.extend(u32b(0));
        // Exif IFD at 38: two entries, ends at 68.
        d.extend(u16b(2));
        entry(&mut d, 0x9003, 2, 20, u32b(68));
        entry(&mut d, 0x9011, 2, 7, u32b(88));
        d.extend(u32b(0));
        d.extend(b"2024:06:15 12:30:00\0");
        d.extend(b"+01:00\0");
        d
    }

    const TAKEN: i64 = 1_718_451_000; // 2024-06-15 11:30:00 UTC

    fn write(dir: &Path, name: &str, color: ColorType, data: &[u8], exif: Option<Vec<u8>>) -> std::path::PathBuf {
        let mut out = Vec::new();
        let mut encoder = WebPEncoder::new(&mut out);
        if let Some(exif) = exif {
            encoder.set_exif_metadata(exif);
        }
        encoder.encode(data, 3, 2, color).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, out).unwrap();
        path
    }

    #[test]
    fn decodes_with_and_without_alpha() {
        let dir = tempfile::tempdir().unwrap();
        let rgb: Vec<u8> = (0..18).collect();
        let d = decode(&write(dir.path(), "a.webp", ColorType::Rgb8, &rgb, None)).unwrap();
        assert_eq!((d.width, d.height, d.orientation), (3, 2, 1));
        assert_eq!(d.pixels.len(), 24);
        assert_eq!(&d.pixels[..8], &[0, 1, 2, 255, 3, 4, 5, 255]);

        let rgba: Vec<u8> = (100..124).collect();
        let d = decode(&write(dir.path(), "b.webp", ColorType::Rgba8, &rgba, None)).unwrap();
        assert_eq!(d.pixels, rgba);
    }

    #[test]
    fn info_applies_orientation_and_reads_date_taken() {
        let dir = tempfile::tempdir().unwrap();
        let rgb = [0u8; 18];
        for le in [true, false] {
            let p = write(dir.path(), "r.webp", ColorType::Rgb8, &rgb, Some(exif(6, le)));
            assert_eq!(info(&p).unwrap(), Info { width: 2, height: 3, taken: Some(TAKEN) });
            assert_eq!(decode(&p).unwrap().orientation, 6);
        }
        let p = write(dir.path(), "n.webp", ColorType::Rgb8, &rgb, None);
        assert_eq!(info(&p).unwrap(), Info { width: 3, height: 2, taken: None });
    }

    #[test]
    fn damaged_exif_and_files_do_not_panic() {
        let full = exif(6, true);
        for n in 0..full.len() {
            parse_exif(&full[..n]);
        }
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.webp");
        std::fs::write(&p, b"not a webp").unwrap();
        assert!(info(&p).is_err());
        assert!(decode(&p).is_err());
    }
}
