//! Rotating a photo by quarter turns and producing the new file contents.
//!
//! JPEG: only the EXIF orientation tag changes, so the picture is never
//! re-compressed. PNG: the pixels are rotated and written again (lossless).

use std::path::Path;

use anyhow::{bail, ensure, Context, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    Jpeg,
    Png,
}

fn format_of(path: &Path) -> Option<Format> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "jfif" => Some(Format::Jpeg),
        "png" => Some(Format::Png),
        _ => None,
    }
}

/// Whether a rotation of this file can be saved.
pub fn can_rotate(path: &Path) -> bool {
    format_of(path).is_some()
}

/// The new contents of the file at `path` (currently `data`) turned clockwise
/// by `turns` quarter turns.
pub fn rotate_file(path: &Path, data: &[u8], turns: u8) -> Result<Vec<u8>> {
    match format_of(path) {
        Some(Format::Jpeg) => rotate_jpeg(data, turns),
        Some(Format::Png) => rotate_png(data, turns),
        None => bail!("rotating this file type can't be saved"),
    }
}

/// Turn a `width` x `height` bitmap of `bits` per pixel, rows padded to whole
/// bytes, clockwise by `turns` quarter turns. Returns the pixels and new size.
pub fn rotate_pixels(src: &[u8], width: u32, height: u32, bits: usize, turns: u8) -> (Vec<u8>, u32, u32) {
    let turns = turns % 4;
    let (w, h) = (width as usize, height as usize);
    let (dw, dh) = if turns % 2 == 1 { (h, w) } else { (w, h) };
    let (stride, dstride) = ((w * bits).div_ceil(8), (dw * bits).div_ceil(8));
    let mut out = vec![0u8; dstride * dh];
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = match turns {
                0 => (x, y),
                1 => (h - 1 - y, x),
                2 => (w - 1 - x, h - 1 - y),
                _ => (y, w - 1 - x),
            };
            if bits.is_multiple_of(8) {
                let n = bits / 8;
                let (s, d) = (y * stride + x * n, dy * dstride + dx * n);
                out[d..d + n].copy_from_slice(&src[s..s + n]);
            } else {
                // 1, 2 or 4 bits: packed from the high bit down.
                let shift = |x: usize| 8 - bits - (x * bits) % 8;
                let value = (src[y * stride + x * bits / 8] >> shift(x)) & ((1 << bits) - 1);
                out[dy * dstride + dx * bits / 8] |= value << shift(dx);
            }
        }
    }
    (out, dw as u32, dh as u32)
}

// ---------------------------------------------------------------------------
// JPEG

const ORIENTATION_TAG: u16 = 0x0112;

/// The EXIF orientation that shows the picture one quarter turn clockwise
/// from how orientation `o` shows it.
fn turned_clockwise(o: u16) -> u16 {
    [6, 7, 8, 5, 2, 3, 4, 1][usize::from(o - 1)]
}

fn turned(o: u16, turns: u8) -> u16 {
    (0..turns % 4).fold(o, |o, _| turned_clockwise(o))
}

#[derive(Clone, Copy)]
struct Tiff {
    little: bool,
}

impl Tiff {
    fn u16(self, d: &[u8], at: usize) -> Result<u16> {
        let b: [u8; 2] = d.get(at..at + 2).context("damaged EXIF data")?.try_into()?;
        Ok(if self.little { u16::from_le_bytes(b) } else { u16::from_be_bytes(b) })
    }

    fn u32(self, d: &[u8], at: usize) -> Result<u32> {
        let b: [u8; 4] = d.get(at..at + 4).context("damaged EXIF data")?.try_into()?;
        Ok(if self.little { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) })
    }

    fn put_u16(self, v: u16) -> [u8; 2] {
        if self.little { v.to_le_bytes() } else { v.to_be_bytes() }
    }

    fn put_u32(self, v: u32) -> [u8; 4] {
        if self.little { v.to_le_bytes() } else { v.to_be_bytes() }
    }

    /// The 12-byte IFD entry holding the orientation.
    fn orientation_entry(self, value: u16) -> [u8; 12] {
        let mut e = [0u8; 12];
        e[..2].copy_from_slice(&self.put_u16(ORIENTATION_TAG));
        e[2..4].copy_from_slice(&self.put_u16(3)); // SHORT
        e[4..8].copy_from_slice(&self.put_u32(1));
        e[8..10].copy_from_slice(&self.put_u16(value));
        e
    }
}

/// Rotate the orientation stored in a TIFF block (the body of an EXIF segment).
fn turn_tiff(tiff: &mut Vec<u8>, turns: u8) -> Result<()> {
    let order = match tiff.get(..2) {
        Some(b"II") => Tiff { little: true },
        Some(b"MM") => Tiff { little: false },
        _ => bail!("damaged EXIF data"),
    };
    let ifd = order.u32(tiff, 4)? as usize;
    let count = usize::from(order.u16(tiff, ifd)?);
    let end = ifd + 2 + count * 12;
    let next = order.u32(tiff, end)?;
    for i in 0..count {
        let at = ifd + 2 + i * 12;
        if order.u16(tiff, at)? == ORIENTATION_TAG {
            let old = order.u16(tiff, at + 8)?;
            let old = if (1..=8).contains(&old) { old } else { 1 };
            tiff[at..at + 12].copy_from_slice(&order.orientation_entry(turned(old, turns)));
            return Ok(());
        }
    }
    // No tag yet: write a copy of the directory, with it added, at the end.
    // Everything else is addressed from the start of the block, so stays valid.
    let mut entries: Vec<[u8; 12]> = Vec::with_capacity(count + 1);
    for i in 0..count {
        entries.push(tiff[ifd + 2 + i * 12..ifd + 14 + i * 12].try_into()?);
    }
    let at = entries.iter().position(|e| order.u16(e, 0).is_ok_and(|t| t > ORIENTATION_TAG)).unwrap_or(count);
    entries.insert(at, order.orientation_entry(turned(1, turns)));
    if tiff.len() % 2 == 1 {
        tiff.push(0);
    }
    let new_ifd = u32::try_from(tiff.len())?;
    tiff.extend_from_slice(&order.put_u16(u16::try_from(entries.len())?));
    tiff.extend(entries.concat());
    tiff.extend_from_slice(&order.put_u32(next));
    tiff[4..8].copy_from_slice(&order.put_u32(new_ifd));
    Ok(())
}

fn exif_segment(tiff: &[u8]) -> Result<Vec<u8>> {
    let length = u16::try_from(tiff.len() + 8).ok().context("no room left in the photo's EXIF data")?;
    let mut segment = vec![0xFF, 0xE1];
    segment.extend_from_slice(&length.to_be_bytes());
    segment.extend_from_slice(b"Exif\0\0");
    segment.extend_from_slice(tiff);
    Ok(segment)
}

fn rotate_jpeg(data: &[u8], turns: u8) -> Result<Vec<u8>> {
    ensure!(data.starts_with(&[0xFF, 0xD8]), "not a JPEG file");
    let mut at = 2;
    // Where a new EXIF segment would go: after the start marker and any JFIF header.
    let mut insert_at = 2;
    // Stop at anything unexpected rather than save a guess over the photo.
    loop {
        ensure!(data.get(at) == Some(&0xFF), "damaged JPEG file");
        while data.get(at + 1) == Some(&0xFF) {
            at += 1; // fill bytes
        }
        let marker = *data.get(at + 1).context("damaged JPEG file")?;
        match marker {
            0xDA | 0xD9 => break, // picture data, or the end
            0x01 | 0xD0..=0xD8 => {
                at += 2; // markers with no length
                continue;
            }
            _ => {}
        }
        let &[hi, lo] = data.get(at + 2..at + 4).context("damaged JPEG file")? else { bail!("damaged JPEG file") };
        let end = at + 2 + usize::from(u16::from_be_bytes([hi, lo]));
        let body = data.get(at + 4..end).context("damaged JPEG file")?;
        if marker == 0xE0 && at == 2 {
            insert_at = end;
        }
        if marker == 0xE1 && body.starts_with(b"Exif\0\0") {
            let mut tiff = body[6..].to_vec();
            turn_tiff(&mut tiff, turns)?;
            return Ok([&data[..at], &exif_segment(&tiff)?, &data[end..]].concat());
        }
        at = end;
    }
    // No EXIF at all: add a minimal block holding only the orientation.
    let mut tiff = b"II*\0\x08\0\0\0\0\0\0\0\0\0".to_vec();
    turn_tiff(&mut tiff, turns)?;
    Ok([&data[..insert_at], &exif_segment(&tiff)?, &data[insert_at..]].concat())
}

// ---------------------------------------------------------------------------
// PNG

fn rotate_png(data: &[u8], turns: u8) -> Result<Vec<u8>> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(data)).read_info()?;
    ensure!(reader.info().animation_control.is_none(), "animated PNGs can't be rotated");
    let size = reader.output_buffer_size().context("picture is too large")?;
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(size).context("picture is too large")?;
    pixels.resize(size, 0);
    reader.next_frame(&mut pixels)?;
    reader.finish()?; // picks up text stored after the picture

    let mut info = reader.info().clone();
    let bits = info.bits_per_pixel();
    let (pixels, width, height) = rotate_pixels(&pixels, info.width, info.height, bits, turns);
    (info.width, info.height) = (width, height);
    info.interlaced = false;
    if turns % 2 == 1 {
        if let Some(d) = info.pixel_dims.as_mut() {
            std::mem::swap(&mut d.xppu, &mut d.yppu);
        }
    }
    let mut out = Vec::new();
    let mut writer = png::Encoder::with_info(&mut out, info)?.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where stored pixel (x, y) is shown under EXIF orientation `o`.
    fn shown(o: u16, x: usize, y: usize, w: usize, h: usize) -> (usize, usize) {
        match o {
            1 => (x, y),
            2 => (w - 1 - x, y),
            3 => (w - 1 - x, h - 1 - y),
            4 => (x, h - 1 - y),
            5 => (y, x),
            6 => (h - 1 - y, x),
            7 => (h - 1 - y, w - 1 - x),
            _ => (y, w - 1 - x),
        }
    }

    #[test]
    fn turning_an_orientation_turns_what_is_shown() {
        let (w, h) = (3, 2);
        for o in 1..=8u16 {
            let shown_height = if o >= 5 { w } else { h };
            for (x, y) in (0..w).flat_map(|x| (0..h).map(move |y| (x, y))) {
                let (sx, sy) = shown(o, x, y, w, h);
                assert_eq!(shown(turned_clockwise(o), x, y, w, h), (shown_height - 1 - sy, sx), "orientation {o}");
            }
        }
    }

    #[test]
    fn pixels_turn_clockwise_at_any_depth() {
        // 1 2 3      4 1
        // 4 5 6  ->  5 2
        //            6 3
        let (out, w, h) = rotate_pixels(&[1, 2, 3, 4, 5, 6], 3, 2, 8, 1);
        assert_eq!((out, w, h), (vec![4, 1, 5, 2, 6, 3], 2, 3));
        let (out, ..) = rotate_pixels(&[0x12, 0x30, 0x45, 0x60], 3, 2, 4, 1);
        assert_eq!(out, vec![0x41, 0x52, 0x63]);
        let original = [0b1010_0000, 0b0110_0000];
        let mut turned = (original.to_vec(), 3, 2);
        for _ in 0..4 {
            turned = rotate_pixels(&turned.0, turned.1, turned.2, 1, 1);
        }
        assert_eq!(turned.0, original);
    }

    fn orientation_of(jpeg: &[u8]) -> u16 {
        let tiff_at = jpeg.windows(6).position(|w| w == b"Exif\0\0").unwrap() + 6;
        let tiff = &jpeg[tiff_at..];
        let order = Tiff { little: tiff.starts_with(b"II") };
        let ifd = order.u32(tiff, 4).unwrap() as usize;
        (0..usize::from(order.u16(tiff, ifd).unwrap()))
            .map(|i| ifd + 2 + i * 12)
            .find(|&at| order.u16(tiff, at).unwrap() == ORIENTATION_TAG)
            .map(|at| order.u16(tiff, at + 8).unwrap())
            .unwrap()
    }

    const SCAN: &[u8] = &[0xFF, 0xDA, 0x00, 0x02, 0x11, 0x22, 0xFF, 0xD9];

    #[test]
    fn jpeg_without_exif_gains_an_orientation() {
        let jpeg = [&[0xFF, 0xD8][..], SCAN].concat();
        let once = rotate_jpeg(&jpeg, 1).unwrap();
        assert_eq!(orientation_of(&once), 6);
        assert!(once.ends_with(SCAN));
        let twice = rotate_jpeg(&once, 1).unwrap();
        assert_eq!(orientation_of(&twice), 3);
        assert_eq!(twice.len(), once.len(), "the tag is updated in place");
    }

    #[test]
    fn jpeg_exif_without_the_tag_keeps_its_other_entries() {
        // Big-endian block with one entry (tag 0x0131, "ab").
        let mut tiff = b"MM\0*\0\0\0\x08\0\x01".to_vec();
        tiff.extend_from_slice(b"\x01\x31\0\x02\0\0\0\x03ab\0\0\0\0\0\0");
        let jpeg = [&[0xFF, 0xD8][..], &exif_segment(&tiff).unwrap(), SCAN].concat();
        let out = rotate_jpeg(&jpeg, 3).unwrap();
        assert_eq!(orientation_of(&out), 8);
        assert!(out.windows(12).any(|w| w == b"\x01\x31\0\x02\0\0\0\x03ab\0\0"));
        assert!(out.ends_with(SCAN));
    }

    #[test]
    fn jpeg_fill_bytes_are_skipped_and_damage_is_refused() {
        let once = rotate_jpeg(&[&[0xFF, 0xD8][..], SCAN].concat(), 1).unwrap();
        let mut padded = once.clone();
        padded.insert(2, 0xFF);
        let twice = rotate_jpeg(&padded, 1).unwrap();
        assert_eq!((orientation_of(&twice), twice.len()), (3, padded.len()), "the existing tag is found");
        for damaged in [&once[..2], &once[..10], &[0xFF, 0xD8, 0x00, 0x11][..]] {
            assert!(rotate_jpeg(damaged, 1).is_err());
        }
    }

    #[test]
    fn png_rotates_pixels_and_keeps_extras() {
        let mut data = Vec::new();
        let mut enc = png::Encoder::new(&mut data, 3, 2);
        enc.set_color(png::ColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        enc.add_text_chunk("Title".into(), "holiday".into()).unwrap();
        let mut writer = enc.write_header().unwrap();
        writer.write_image_data(&[1, 2, 3, 4, 5, 6]).unwrap();
        writer.finish().unwrap();

        let out = rotate_file(Path::new("a.PNG"), &data, 1).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(out)).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut pixels).unwrap();
        assert_eq!((reader.info().width, reader.info().height), (2, 3));
        assert_eq!(pixels, vec![4, 1, 5, 2, 6, 3]);
        assert_eq!(reader.info().uncompressed_latin1_text[0].text, "holiday");
    }

    #[test]
    fn other_types_are_refused() {
        assert!(!can_rotate(Path::new("a.heic")));
        assert!(rotate_file(Path::new("a.gif"), b"GIF89a", 1).is_err());
    }
}
