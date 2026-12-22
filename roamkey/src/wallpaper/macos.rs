//! macOS: wallpaper URL from `NSWorkspace` (main thread) and decoding
//! with the system image decoder (blocking pool; handles HEIC).

use std::path::{Path, PathBuf};

use objc2::{
    MainThreadMarker,
    rc::{Retained, autoreleasepool},
    runtime::AnyObject,
};
use objc2_app_kit::{NSScreen, NSWorkspace};
use objc2_core_foundation::{
    CFBoolean, CFData, CFDictionary, CFNumber, CFString, CFType, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo, kCGColorSpaceSRGB,
};
use objc2_foundation::{
    NSArray, NSData, NSDictionary, NSPropertyListMutabilityOptions, NSPropertyListSerialization,
    NSString, ns_string,
};
use objc2_image_io::{
    CGImageSource, kCGImagePropertyPixelHeight, kCGImagePropertyPixelWidth,
    kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform,
    kCGImageSourceThumbnailMaxPixelSize,
};

use super::{
    Decoder, Limits, Located, MAX_TEXT_BYTES, PICTURE_MAX_SIDE, RgbImage, Unavailable, guard,
    read_limited,
};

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

/// Whether `path` is the system's stock wallpaper as `NSWorkspace` names
/// it. It gives the same path when it cannot tell what is really shown.
pub(super) fn is_default_desktop(path: &Path) -> bool {
    path.file_stem()
        .is_some_and(|s| s.eq_ignore_ascii_case("DefaultDesktop"))
}

/// What a stock wallpaper path `url` really stands for, going by the
/// user's wallpaper choices (research R16.2): the stock picture itself, or
/// the still picture the system keeps of the aerial (video) chosen.
/// Anything unclear is unavailable rather than a wrong picture. Blocking.
pub(super) fn default_desktop_source(url: PathBuf) -> Result<PathBuf, Unavailable> {
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty());
    let home = PathBuf::from(home.ok_or(Unavailable::Protected)?);
    default_source_in(url, &home, Path::new("/"), guard)
}

/// [`default_desktop_source`] with the home folder, the root of the system
/// folders and the guard every file read goes through.
fn default_source_in(
    url: PathBuf,
    home: &Path,
    root: &Path,
    guard: impl Fn(&Path) -> Result<PathBuf, Unavailable>,
) -> Result<PathBuf, Unavailable> {
    let support = home.join("Library/Application Support/com.apple.wallpaper");
    let index = guard(&support.join("Store/Index.plist"))?;
    let shown = match index.try_exists() {
        // Never touched, so the stock wallpaper is what is shown.
        Ok(false) => Shown::Stock,
        Ok(true) => read_limited(&index, MAX_TEXT_BYTES)
            .ok()
            .and_then(|bytes| desktop_choices(&bytes))
            .map_or(Shown::Unclear, |choices| shown_picture(&choices)),
        Err(_) => Shown::Unclear,
    };
    let id = match shown {
        Shown::Stock => return Ok(url),
        Shown::Unclear => {
            log::debug!("wallpaper: the stock picture is named but may not be shown");
            return Err(Unavailable::UnsupportedKind);
        }
        Shown::Aerial(id) => id,
    };
    [
        // macOS 26.
        support.join(format!("aerials/thumbnails/{id}.png")),
        // macOS 15.
        root.join(format!(
            "Library/Application Support/com.apple.idleassetsd/snapshots/asset-preview-{id}.jpg"
        )),
    ]
    .iter()
    .filter_map(|path| guard(path).ok())
    .find(|path| path.is_file())
    .ok_or(Unavailable::UnsupportedKind)
}

/// One entry of the system's list of chosen wallpapers.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Choice {
    /// The stock wallpaper.
    Default,
    /// An aerial, by its asset number.
    Aerial(String),
    /// A single picture file.
    File,
    Other,
}

/// What the desktops show, as far as the choices tell.
#[derive(Debug, PartialEq, Eq)]
enum Shown {
    Stock,
    Aerial(String),
    Unclear,
}

/// What is shown where the system names the stock picture. Which screen or
/// space a choice belongs to is not looked at, so all have to agree, except
/// that a desktop with a picture file is not the one in question: the
/// system would have named that file.
fn shown_picture(choices: &[Choice]) -> Shown {
    let mut choices = choices.iter().filter(|c| **c != Choice::File);
    let Some(first) = choices.next() else {
        return Shown::Unclear;
    };
    if choices.any(|c| c != first) {
        return Shown::Unclear;
    }
    match first {
        Choice::Default => Shown::Stock,
        Choice::Aerial(id) => Shown::Aerial(id.clone()),
        Choice::File | Choice::Other => Shown::Unclear,
    }
}

type Dict = NSDictionary<AnyObject, AnyObject>;

/// The choices for desktops in `Index.plist`, wherever they are nested
/// (all spaces, single spaces, single screens); not those for the screen
/// saver (`Idle`) nor `SystemDefault`. `None` if it is no such list.
fn desktop_choices(plist: &[u8]) -> Option<Vec<Choice>> {
    autoreleasepool(|_| {
        let root = parse_plist(plist)?.downcast::<Dict>().ok()?;
        let mut choices = Vec::new();
        collect_choices(&root, 0, &mut choices);
        Some(choices)
    })
}

fn collect_choices(dict: &Dict, depth: usize, out: &mut Vec<Choice>) {
    // The real nesting is about 6.
    if depth > 16 {
        out.push(Choice::Other);
        return;
    }
    let (keys, values) = dict.to_vecs();
    for (key, value) in keys.iter().zip(values) {
        let key = key.downcast_ref::<NSString>().map(ToString::to_string);
        match key.as_deref() {
            Some("Idle" | "SystemDefault") => {}
            Some("Choices") => match value.downcast_ref::<NSArray>() {
                Some(list) => out.extend(list.iter().map(|entry| choice(&entry))),
                None => out.push(Choice::Other),
            },
            _ => {
                if let Some(inner) = value.downcast_ref::<Dict>() {
                    collect_choices(inner, depth + 1, out);
                }
            }
        }
    }
}

fn choice(entry: &AnyObject) -> Choice {
    let Some(entry) = entry.downcast_ref::<Dict>() else {
        return Choice::Other;
    };
    match text(entry, "Provider").as_deref() {
        Some("default") => Choice::Default,
        Some("com.apple.wallpaper.choice.aerials") => configuration(entry)
            .and_then(|config| text(&config, "assetID"))
            .filter(|id| is_asset_id(id))
            .map_or(Choice::Other, Choice::Aerial),
        Some("com.apple.wallpaper.choice.image") if is_one_file(entry) => Choice::File,
        _ => Choice::Other,
    }
}

fn configuration(entry: &Dict) -> Option<Retained<Dict>> {
    let config = entry.objectForKey(&NSString::from_str("Configuration"))?;
    let config = config.downcast::<NSData>().ok()?;
    parse_plist(&config.to_vec())?.downcast::<Dict>().ok()
}

/// Whether a choice of the picture kind is a single file. That kind also
/// covers folders and shuffled photos, for which the system may name no
/// file and fall back to the stock picture.
fn is_one_file(entry: &Dict) -> bool {
    let Some(config) = configuration(entry) else {
        return false;
    };
    let value = |dict: &Dict, key: &str| dict.objectForKey(&NSString::from_str(key));
    let url = if value(&config, "type").is_some() {
        if text(&config, "type").as_deref() != Some("imageFile") {
            return false;
        }
        value(&config, "url")
    } else if value(&config, "backgroundColor").is_some() {
        // The older form lists the file next to the configuration.
        value(entry, "Files")
            .and_then(|files| files.downcast::<NSArray>().ok())
            .and_then(|files| files.firstObject())
    } else {
        None
    };
    url.and_then(|url| text(url.downcast_ref::<Dict>()?, "relative"))
        .is_some_and(|url| url.starts_with("file://") && !url.ends_with('/'))
}

/// It becomes part of a file name.
fn is_asset_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn text(dict: &Dict, key: &str) -> Option<String> {
    let value = dict.objectForKey(&NSString::from_str(key))?;
    Some(value.downcast_ref::<NSString>()?.to_string())
}

/// Parse a property list in any of its formats. The caller limits the size.
fn parse_plist(bytes: &[u8]) -> Option<Retained<AnyObject>> {
    let data = NSData::with_bytes(bytes);
    // SAFETY: a null format pointer is allowed, no format is reported then.
    unsafe {
        NSPropertyListSerialization::propertyListWithData_options_format_error(
            &data,
            NSPropertyListMutabilityOptions::Immutable,
            std::ptr::null_mut(),
        )
    }
    .ok()
}

/// Decode with ImageIO (JPEG, PNG, HEIC, TIFF, …), scaled down to
/// [`PICTURE_MAX_SIDE`], turned upright and converted to sRGB (most Mac
/// wallpapers are Display P3). Transparent parts come out black. Blocking.
pub(super) fn decode(bytes: &[u8], limits: &Limits) -> Result<RgbImage, Unavailable> {
    autoreleasepool(|_| reduced(bytes, limits))
}

fn reduced(bytes: &[u8], limits: &Limits) -> Result<RgbImage, Unavailable> {
    const FAILED: Unavailable = Unavailable::DecodeFailed;
    let data = CFData::from_bytes(bytes);
    // SAFETY: no options are passed.
    let source = unsafe { CGImageSource::with_data(&data, None) }.ok_or(FAILED)?;
    // A dynamic wallpaper holds several pictures.
    // SAFETY: plain query of a valid source.
    let index = unsafe { source.primary_image_index() };
    // Only reads the header, so an oversized picture is never decoded.
    // SAFETY: no options are passed.
    let properties = unsafe { source.properties_at_index(index, None) }.ok_or(FAILED)?;
    // SAFETY: image properties are a dictionary with string keys; the
    // values are only used after a checked downcast.
    let properties = unsafe { properties.cast_unchecked::<CFString, CFType>() };
    let size = |key: &CFString| {
        let value = properties.get(key)?;
        u64::try_from(value.downcast_ref::<CFNumber>()?.as_i64()?).ok()
    };
    // SAFETY: constants exported by ImageIO.
    let keys = unsafe { (kCGImagePropertyPixelWidth, kCGImagePropertyPixelHeight) };
    let (w, h) = (size(keys.0).ok_or(FAILED)?, size(keys.1).ok_or(FAILED)?);
    limits.check(w, h)?;

    // Asked for more than its size, the system may enlarge a small picture.
    let side = CFNumber::new_i64(w.max(h).min(u64::from(PICTURE_MAX_SIDE)) as i64);
    let yes = CFBoolean::new(true);
    // SAFETY: constants exported by ImageIO.
    let keys = unsafe {
        [
            kCGImageSourceCreateThumbnailFromImageAlways,
            kCGImageSourceCreateThumbnailWithTransform,
            kCGImageSourceThumbnailMaxPixelSize,
        ]
    };
    let options = CFDictionary::<CFString, CFType>::from_slices(&keys, &[yes, yes, &side]);
    // SAFETY: the options have the types ImageIO documents for these keys.
    let image =
        unsafe { source.thumbnail_at_index(index, Some(options.as_opaque())) }.ok_or(FAILED)?;
    let (w, h) = (CGImage::width(Some(&image)), CGImage::height(Some(&image)));
    if w == 0 || h == 0 || w.max(h) > PICTURE_MAX_SIDE as usize {
        return Err(FAILED);
    }

    // SAFETY: constant exported by CoreGraphics.
    let srgb = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB })).ok_or(FAILED)?;
    let mut rgbx = vec![0u8; w * h * 4];
    // SAFETY: `rgbx` has `h` rows of `w * 4` bytes; the context is dropped
    // before `rgbx` is read again.
    let context = unsafe {
        CGBitmapContextCreate(
            rgbx.as_mut_ptr().cast(),
            w,
            h,
            8,
            w * 4,
            Some(&srgb),
            CGImageAlphaInfo::NoneSkipLast.0,
        )
    }
    .ok_or(FAILED)?;
    let all = CGRect::new(CGPoint::ZERO, CGSize::new(w as f64, h as f64));
    CGContext::draw_image(Some(&context), all, Some(&image));
    drop(context);
    Ok(RgbImage {
        width: w,
        height: h,
        rgb: rgbx
            .chunks_exact(4)
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{halves, sideways_jpeg};
    use super::*;

    const P3_AS_SRGB: [u8; 3] = [215, 93, 31];

    fn close(got: &[u8], expected: [u8; 3], by: u8) {
        let near = got.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= by);
        assert!(near, "{got:?} instead of {expected:?}");
    }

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
        // Rounded to the nearest 8-bit value, not cut off.
        close(&img.rgb[..3], [0, 0x12, 0xfe], 1);
        close(&img.rgb[3..6], [16, 0x12, 0xfe], 1);
    }

    #[test]
    fn system_decoder_reads_16_bit_grey() {
        let grey = image::ImageBuffer::<image::Luma<u16>, _>::from_fn(16, 10, |x, _| {
            image::Luma([x as u16 * 4369])
        });
        let mut out = std::io::Cursor::new(Vec::new());
        grey.write_to(&mut out, image::ImageFormat::Png).unwrap();
        let img = decode(out.get_ref(), &Limits::DEFAULT).unwrap();
        close(&img.rgb[..3], [0; 3], 1);
        close(&img.rgb[45..48], [255; 3], 1);
        assert!(img.rgb.chunks(3).all(|p| p[0] == p[1] && p[1] == p[2]));
        assert!(img.rgb[..48].windows(4).all(|w| w[3] >= w[0]));
    }

    #[test]
    fn transparent_parts_are_blended_with_black() {
        let half = image::RgbaImage::from_pixel(16, 10, image::Rgba([200, 100, 0, 128]));
        let mut out = std::io::Cursor::new(Vec::new());
        half.write_to(&mut out, image::ImageFormat::Png).unwrap();
        let img = decode(out.get_ref(), &Limits::DEFAULT).unwrap();
        close(&img.rgb[..3], [100, 50, 0], 2);
    }

    #[test]
    fn large_pictures_are_reduced_and_small_ones_not_enlarged() {
        for ((w, h), expected) in [
            ((1920, 1080), (640, 360)),
            ((700, 1400), (320, 640)),
            ((640, 400), (640, 400)),
            ((100, 60), (100, 60)),
        ] {
            let (png, _) = encode(w, h, image::ImageFormat::Png);
            let img = decode(&png, &Limits::DEFAULT).unwrap();
            assert_eq!((img.width, img.height), expected, "{w}x{h}");
            assert_eq!(img.rgb.len(), expected.0 * expected.1 * 3);
        }
    }

    #[test]
    fn photos_with_a_rotation_note_are_turned_upright() {
        for (orientation, top_is_red) in [(6, true), (8, false)] {
            for (w, h) in [(1600, 800), (64, 32)] {
                let jpeg = sideways_jpeg(w, h, orientation);
                let img = decode(&jpeg, &Limits::DEFAULT).unwrap();
                assert_eq!(img.height, 2 * img.width, "{w}x{h}");
                let [top, bottom] = halves(&img);
                let (red, blue) = if top_is_red {
                    (top, bottom)
                } else {
                    (bottom, top)
                };
                assert!(red[0] > 200 && red[2] < 50, "{orientation}: {red:?}");
                assert!(blue[2] > 200 && blue[0] < 50, "{orientation}: {blue:?}");
            }
        }
    }

    #[test]
    fn wide_gamut_colours_are_converted_to_srgb() {
        use image::ImageEncoder;
        let profile = std::fs::read("/System/Library/ColorSync/Profiles/Display P3.icc").unwrap();
        let mut png = Vec::new();
        let mut encoder = image::codecs::png::PngEncoder::new(&mut png);
        encoder.set_icc_profile(profile).unwrap();
        encoder
            .write_image(
                &[200, 100, 50].repeat(32 * 20),
                32,
                20,
                image::ExtendedColorType::Rgb8,
            )
            .unwrap();
        let img = decode(&png, &Limits::DEFAULT).unwrap();
        // Display P3 (200, 100, 50) computed by hand; as stored it would
        // look washed out.
        close(&img.rgb[..3], P3_AS_SRGB, 2);
    }

    /// The stock wallpaper: an HEIC, reached through a link.
    #[test]
    fn the_stock_wallpaper_of_this_mac_decodes() {
        let path = Path::new("/System/Library/CoreServices/DefaultDesktop.heic");
        if !path.exists() {
            return;
        }
        let bytes = read_limited(path, super::super::MAX_FILE_BYTES).unwrap();
        let wallpaper = super::super::decode(&bytes, Decoder::System).unwrap();
        let jpeg = wallpaper.picture.jpeg();
        let back = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg).unwrap();
        assert_eq!(back.width().max(back.height()), PICTURE_MAX_SIDE);
    }

    // --- stock or aerial (R16.2) ----------------------------------------

    const AERIAL: &str = "4C108785-A7BA-422E-9C79-B0129F1D5550";

    fn plist(body: &str) -> String {
        format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\">{body}</plist>")
    }

    /// A list entry as `Index.plist` has it: `kind` is `Desktop`, `Idle` or
    /// `Linked` (both).
    fn entry(kind: &str, choice: &str) -> String {
        format!(
            "<key>{kind}</key><dict><key>Content</key><dict><key>Choices</key>\
             <array>{choice}</array><key>Shuffle</key><string>$null</string></dict></dict>"
        )
    }

    fn stock() -> String {
        "<dict><key>Configuration</key><data></data><key>Files</key><array/>\
         <key>Provider</key><string>default</string></dict>"
            .to_owned()
    }

    fn aerial(id: &str) -> String {
        chosen(
            "com.apple.wallpaper.choice.aerials",
            &format!("<key>assetID</key><string>{id}</string>"),
            "",
        )
    }

    const PHOTO: &str =
        "<dict><key>relative</key><string>file:///Users/me/Pictures/a%20b.jpg</string></dict>";
    const FOLDER: &str =
        "<dict><key>relative</key><string>file:///Users/me/Pictures/</string></dict>";

    /// A choice of the picture kind as macOS 26 writes it.
    fn image(kind: &str, url: &str) -> String {
        chosen(
            "com.apple.wallpaper.choice.image",
            &format!("<key>type</key><string>{kind}</string><key>url</key>{url}"),
            "",
        )
    }

    /// The same as earlier systems wrote it.
    fn older_image(files: &str) -> String {
        chosen(
            "com.apple.wallpaper.choice.image",
            "<key>backgroundColor</key><dict/><key>placement</key><integer>1</integer>",
            files,
        )
    }

    fn chosen(provider: &str, config: &str, files: &str) -> String {
        let config = plist(&format!("<dict>{config}</dict>"));
        // `<data>` holds base64; the serializer does the encoding.
        let data = NSData::with_bytes(config.as_bytes());
        // SAFETY: an NSData is a valid property list.
        let wrapped = unsafe {
            NSPropertyListSerialization::dataWithPropertyList_format_options_error(
                &data,
                objc2_foundation::NSPropertyListFormat::XMLFormat_v1_0,
                0,
            )
        }
        .unwrap()
        .to_vec();
        let wrapped = String::from_utf8(wrapped).unwrap();
        let start = wrapped.find("<data>").unwrap();
        let end = wrapped.find("</data>").unwrap() + "</data>".len();
        format!(
            "<dict><key>Configuration</key>{}<key>Files</key><array>{files}</array>\
             <key>Provider</key><string>{provider}</string></dict>",
            &wrapped[start..end]
        )
    }

    /// `Index.plist` with one choice for all spaces and one per screen.
    fn index(all: &str, screens: &[String]) -> Vec<u8> {
        let screens: String = screens
            .iter()
            .enumerate()
            .map(|(n, s)| format!("<key>screen-{n}</key><dict>{s}</dict>"))
            .collect();
        plist(&format!(
            "<dict><key>AllSpacesAndDisplays</key><dict>{all}<key>Type</key>\
             <string>individual</string></dict><key>Displays</key><dict>{screens}</dict>\
             <key>Spaces</key><dict/><key>SystemDefault</key><dict>{}</dict></dict>",
            entry("Linked", &aerial("SYSTEM-DEFAULT"))
        ))
        .into_bytes()
    }

    fn shown(plist: &[u8]) -> Option<Shown> {
        desktop_choices(plist).map(|c| shown_picture(&c))
    }

    #[test]
    fn desktops_with_a_picture_file_do_not_count() {
        let decided = |choices: &[&String]| {
            let screens: Vec<_> = choices.iter().map(|c| entry("Desktop", c)).collect();
            shown(&index("", &screens)).unwrap()
        };
        let aerial_shown = || Shown::Aerial(AERIAL.to_owned());
        let (stock, video) = (stock(), aerial(AERIAL));
        for photo in [image("imageFile", PHOTO), older_image(PHOTO)] {
            assert_eq!(decided(&[&stock, &photo]), Shown::Stock);
            assert_eq!(decided(&[&photo, &stock, &photo]), Shown::Stock);
            assert_eq!(decided(&[&video, &photo]), aerial_shown());
            assert_eq!(decided(&[&photo]), Shown::Unclear);
            assert_eq!(decided(&[&stock, &photo, &video]), Shown::Unclear);
        }
        assert_eq!(decided(&[&stock, &video]), Shown::Unclear);

        // The system may name the stock picture for all of these.
        let colour = chosen("com.apple.wallpaper.choice.color", "", "");
        let shuffled = chosen(
            "com.apple.wallpaper.choice.image",
            "<key>type</key><string>userAddedPhotoShuffle</string>",
            "",
        );
        for other in [
            colour,
            shuffled,
            image("imageFolder", FOLDER),
            image("imageFolder", PHOTO),
            image("systemDesktopPicture", PHOTO),
            image("imageFile", FOLDER),
            image("imageFile", "<string>no address</string>"),
            older_image(FOLDER),
            older_image(""),
            chosen("com.apple.wallpaper.choice.image", "", PHOTO),
            stock.replace("default", "com.apple.wallpaper.choice.image"),
        ] {
            assert_eq!(decided(&[&stock, &other]), Shown::Unclear, "{other}");
            assert_eq!(decided(&[&video, &other]), Shown::Unclear, "{other}");
        }
    }

    #[test]
    fn choices_of_the_desktops_decide_what_the_stock_path_means() {
        // The screen saver and the system default do not count.
        let all = entry("Desktop", &stock()) + &entry("Idle", &aerial(AERIAL));
        let screens = [entry("Linked", &stock())];
        assert_eq!(shown(&index(&all, &screens)), Some(Shown::Stock));
        assert_eq!(
            shown(&index(&entry("Linked", &stock()), &[])),
            Some(Shown::Stock)
        );

        let video = entry("Linked", &aerial(AERIAL));
        assert_eq!(
            shown(&index(&video, std::slice::from_ref(&video))),
            Some(Shown::Aerial(AERIAL.to_owned()))
        );
        // Screens that differ, in either way.
        let other = [entry("Desktop", &aerial("OTHER-1"))];
        assert_eq!(shown(&index(&video, &other)), Some(Shown::Unclear));
        assert_eq!(
            shown(&index(&video, &[entry("Desktop", &stock())])),
            Some(Shown::Unclear)
        );
        // Another kind of wallpaper, no choice at all, an unusable number.
        let photo = stock().replace("default", "com.apple.wallpaper.choice.image");
        for choice in [
            entry("Linked", &photo),
            String::new(),
            entry("Linked", &aerial("../../secret")),
            entry("Linked", &aerial("")),
            entry(
                "Linked",
                &stock().replace("default", "com.apple.wallpaper.choice.aerials"),
            ),
        ] {
            assert_eq!(
                shown(&index(&choice, &[])),
                Some(Shown::Unclear),
                "{choice}"
            );
        }
        // Damaged, or not such a list.
        let good = index(&video, &[]);
        assert_eq!(shown(&good[..good.len() / 2]), None);
        assert_eq!(shown(b"garbage"), None);
        assert_eq!(shown(plist("<array/>").as_bytes()), None);
    }

    #[test]
    fn stock_path_leads_to_the_stock_picture_the_aerial_still_or_nothing() {
        let dir = std::env::temp_dir().join(format!("rk-aerial-{}", std::process::id()));
        let (home, root) = (dir.join("home"), dir.join("root"));
        let support = home.join("Library/Application Support/com.apple.wallpaper");
        std::fs::create_dir_all(support.join("Store")).unwrap();
        let url = PathBuf::from("/System/Library/CoreServices/DefaultDesktop.heic");
        assert!(is_default_desktop(&url));
        assert!(!is_default_desktop(Path::new("/a/Lake.heic")));
        let guard = |path: &Path| Ok(path.to_path_buf());
        let source = || default_source_in(url.clone(), &home, &root, guard);
        let none = Err(Unavailable::UnsupportedKind);
        let store = |bytes: &[u8]| std::fs::write(support.join("Store/Index.plist"), bytes);

        // Never chosen anything.
        assert_eq!(source(), Ok(url.clone()));
        store(&index(&entry("Linked", &stock()), &[])).unwrap();
        assert_eq!(source(), Ok(url.clone()));
        store(b"garbage").unwrap();
        assert_eq!(source(), none);
        store(&vec![b' '; MAX_TEXT_BYTES as usize + 1]).unwrap();
        assert_eq!(source(), none);

        // An aerial without a still, with the older and with the newer one.
        store(&index(&entry("Linked", &aerial(AERIAL)), &[])).unwrap();
        assert_eq!(source(), none);
        let old = root.join("Library/Application Support/com.apple.idleassetsd/snapshots");
        std::fs::create_dir_all(&old).unwrap();
        let old = old.join(format!("asset-preview-{AERIAL}.jpg"));
        std::fs::write(&old, b"x").unwrap();
        assert_eq!(source(), Ok(old));
        let new = support.join("aerials/thumbnails");
        std::fs::create_dir_all(&new).unwrap();
        let new = new.join(format!("{AERIAL}.png"));
        std::fs::write(&new, b"x").unwrap();
        assert_eq!(source(), Ok(new));

        // Nothing is read past the guard.
        let refuse = |_: &Path| Err(Unavailable::Protected);
        assert_eq!(
            default_source_in(url.clone(), &home, &root, refuse),
            Err(Unavailable::Protected)
        );
        let _ = std::fs::remove_dir_all(dir);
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
