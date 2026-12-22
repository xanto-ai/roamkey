//! macOS: wallpaper URL from `NSWorkspace` (main thread) and decoding
//! with the system image decoder (blocking pool; handles HEIC).

use std::path::{Path, PathBuf};

use objc2::{MainThreadMarker, rc::autoreleasepool, runtime::AnyObject};
use objc2_app_kit::{NSBitmapFormat, NSBitmapImageRep, NSScreen, NSWorkspace};
use objc2_foundation::{NSData, NSDictionary, NSString, ns_string};

use super::{Decoder, Limits, Located, MAX_TEXT_BYTES, RgbImage, Unavailable, read_limited};

/// URL of the wallpaper on the screen with the menu bar (the first entry
/// of `NSScreen.screens`). AppKit requires the main thread for
/// `NSScreen`; elsewhere this returns `NotMainThread`.
pub(super) fn locate() -> Located {
    let Some(mtm) = MainThreadMarker::new() else {
        log::debug!("wallpaper: lookup skipped, not on the main thread");
        return Located::None(Unavailable::NotMainThread);
    };
    autoreleasepool(|_| {
        let Some(screen) = NSScreen::screens(mtm).firstObject() else {
            return Located::None(Unavailable::LookupFailed);
        };
        let Some(url) = NSWorkspace::sharedWorkspace().desktopImageURLForScreen(&screen) else {
            return Located::None(Unavailable::NotSet);
        };
        match url.to_file_path() {
            Some(path) => Located::File {
                path,
                decoder: Decoder::System,
            },
            None => Located::None(Unavailable::UnsupportedKind),
        }
    })
}

/// A `.madesktop` file is a property list naming a thumbnail image
/// (`thumbnailPath`); return that path. Blocking.
pub(super) fn madesktop_target(path: &Path) -> Option<PathBuf> {
    // Size check first, so a huge file is never handed to Foundation.
    read_limited(path, MAX_TEXT_BYTES).ok()?;
    let path = NSString::from_str(path.to_str()?);
    autoreleasepool(|_| {
        // SAFETY: property-list dictionary keys are always strings and
        // the values are only used after a checked downcast.
        #[allow(deprecated)]
        let dict =
            unsafe { NSDictionary::<NSString, AnyObject>::dictionaryWithContentsOfFile(&path) }?;
        let value = dict.objectForKey(ns_string!("thumbnailPath"))?;
        let value = value.downcast::<NSString>().ok()?;
        let target = PathBuf::from(value.to_string());
        target.is_absolute().then_some(target)
    })
}

/// Decode with `NSBitmapImageRep` (ImageIO underneath: JPEG, PNG, HEIC,
/// TIFF, …) into 8-bit RGB. Integer samples of 8 or 16 bits, grey or
/// RGB, with or without alpha; other layouts are `DecodeFailed`.
/// Blocking.
pub(super) fn decode(bytes: &[u8], limits: &Limits) -> Result<RgbImage, Unavailable> {
    autoreleasepool(|_| {
        let data = NSData::with_bytes(bytes);
        let rep = NSBitmapImageRep::imageRepWithData(&data).ok_or(Unavailable::DecodeFailed)?;
        let (w, h) = (rep.pixelsWide(), rep.pixelsHigh());
        if w <= 0 || h <= 0 {
            return Err(Unavailable::DecodeFailed);
        }
        // Checked before `bitmapData`, which is what forces the decode.
        limits.check(w as u64, h as u64)?;
        let layout = Layout::of(&rep).ok_or(Unavailable::DecodeFailed)?;
        let row_bytes =
            usize::try_from(rep.bytesPerRow()).map_err(|_| Unavailable::DecodeFailed)?;
        let (w, h) = (w as usize, h as usize);
        if row_bytes < w * layout.pixel_bytes {
            return Err(Unavailable::DecodeFailed);
        }
        let ptr = rep.bitmapData();
        if ptr.is_null() {
            return Err(Unavailable::DecodeFailed);
        }
        // SAFETY: a meshed (non-planar) bitmap holds `bytesPerRow` bytes
        // for each of its `pixelsHigh` rows; `rep` outlives the slice.
        let buf = unsafe { std::slice::from_raw_parts(ptr, row_bytes * h) };
        let mut rgb = Vec::with_capacity(w * h * 3);
        for row in buf.chunks_exact(row_bytes) {
            for px in row[..w * layout.pixel_bytes].chunks_exact(layout.pixel_bytes) {
                layout.push_rgb(px, &mut rgb);
            }
        }
        Ok(RgbImage {
            width: w,
            height: h,
            rgb,
        })
    })
}

/// Sample layout of a meshed bitmap.
struct Layout {
    pixel_bytes: usize,
    sample_bytes: usize,
    /// Index of the first colour sample.
    first_color: usize,
    grey: bool,
    big_endian: bool,
}

impl Layout {
    fn of(rep: &NSBitmapImageRep) -> Option<Self> {
        let format = rep.bitmapFormat();
        if rep.isPlanar() || format.contains(NSBitmapFormat::FloatingPointSamples) {
            return None;
        }
        let sample_bits = rep.bitsPerSample();
        let sample_bytes = match sample_bits {
            8 => 1,
            16 => 2,
            _ => return None,
        };
        let samples = usize::try_from(rep.samplesPerPixel()).ok()?;
        let alpha = rep.hasAlpha();
        let colors = samples.checked_sub(usize::from(alpha))?;
        let grey = match colors {
            1 => true,
            3 => false,
            _ => return None,
        };
        let pixel_bits = usize::try_from(rep.bitsPerPixel()).ok()?;
        if pixel_bits % 8 != 0 || pixel_bits < samples * sample_bytes * 8 {
            return None;
        }
        let first_color = if alpha && format.contains(NSBitmapFormat::AlphaFirst) {
            1
        } else {
            0
        };
        // No explicit flag means host byte order.
        let big_endian = format.contains(NSBitmapFormat::SixteenBitBigEndian)
            || (!format.contains(NSBitmapFormat::SixteenBitLittleEndian)
                && cfg!(target_endian = "big"));
        Some(Self {
            pixel_bytes: pixel_bits / 8,
            sample_bytes,
            first_color,
            grey,
            big_endian,
        })
    }

    /// Most significant byte of sample `index`.
    fn sample(&self, px: &[u8], index: usize) -> u8 {
        let at = (self.first_color + index) * self.sample_bytes;
        if self.sample_bytes == 2 && !self.big_endian {
            px[at + 1]
        } else {
            px[at]
        }
    }

    fn push_rgb(&self, px: &[u8], out: &mut Vec<u8>) {
        if self.grey {
            let v = self.sample(px, 0);
            out.extend_from_slice(&[v, v, v]);
        } else {
            out.extend_from_slice(&[self.sample(px, 0), self.sample(px, 1), self.sample(px, 2)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(w: u32, h: u32, format: image::ImageFormat) -> (Vec<u8>, Vec<u8>) {
        let rgb: Vec<u8> = (0..w * h)
            .flat_map(|i| [(i % 251) as u8, (i * 3 % 256) as u8, (255 - i % 256) as u8])
            .collect();
        let img = image::RgbImage::from_raw(w, h, rgb.clone()).unwrap();
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, format).unwrap();
        (out.into_inner(), rgb)
    }

    #[test]
    fn system_decoder_reads_png_exactly() {
        let (png, rgb) = encode(24, 15, image::ImageFormat::Png);
        let img = decode(&png, &Limits::DEFAULT).unwrap();
        assert_eq!((img.width, img.height), (24, 15));
        assert_eq!(img.rgb, rgb);
    }

    #[test]
    fn system_decoder_reads_rgba_and_16_bit_png() {
        let rgba = image::RgbaImage::from_fn(16, 10, |x, y| {
            image::Rgba([x as u8 * 9, y as u8 * 20, 7, 128])
        });
        let mut out = std::io::Cursor::new(Vec::new());
        rgba.write_to(&mut out, image::ImageFormat::Png).unwrap();
        let img = decode(out.get_ref(), &Limits::DEFAULT).unwrap();
        assert_eq!((img.width, img.height), (16, 10));
        assert_eq!(img.rgb.len(), 16 * 10 * 3);

        let wide = image::ImageBuffer::<image::Rgb<u16>, _>::from_fn(16, 10, |x, _| {
            image::Rgb([x as u16 * 4000, 0x1234, 0xff00])
        });
        let mut out = std::io::Cursor::new(Vec::new());
        wide.write_to(&mut out, image::ImageFormat::Png).unwrap();
        let img = decode(out.get_ref(), &Limits::DEFAULT).unwrap();
        assert_eq!(&img.rgb[..3], &[0, 0x12, 0xff]);
        assert_eq!(&img.rgb[3..6], &[(4000u16 >> 8) as u8, 0x12, 0xff]);
    }

    #[test]
    fn system_decoder_refuses_garbage_and_oversize() {
        assert_eq!(
            decode(b"nope", &Limits::DEFAULT).err(),
            Some(Unavailable::DecodeFailed)
        );
        let (png, _) = encode(24, 15, image::ImageFormat::Png);
        let tight = Limits {
            max_pixels: 100,
            ..Limits::DEFAULT
        };
        assert_eq!(decode(&png, &tight).err(), Some(Unavailable::TooLarge));
    }

    #[test]
    fn lookup_off_the_main_thread_is_refused() {
        // Test threads are not the main thread.
        if MainThreadMarker::new().is_none() {
            assert_eq!(locate(), Located::None(Unavailable::NotMainThread));
        }
    }
}
