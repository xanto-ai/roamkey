//! macOS: wallpaper URL from `NSWorkspace` (main thread) and decoding
//! with the system image decoder (blocking pool; handles HEIC).

use std::path::{Path, PathBuf};

use objc2::{
    AnyThread, MainThreadMarker,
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
    NSArray, NSData, NSDataBase64DecodingOptions, NSDictionary, NSNumber,
    NSPropertyListMutabilityOptions, NSPropertyListSerialization, NSString, NSURL, NSUserDefaults,
    ns_string,
};
use objc2_image_io::{
    CGImageSource, kCGImagePropertyPixelHeight, kCGImagePropertyPixelWidth,
    kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform,
    kCGImageSourceThumbnailMaxPixelSize,
};

use super::{
    Appearance, Decoder, Limits, Located, MAX_TEXT_BYTES, PICTURE_MAX_SIDE, RgbImage, Unavailable,
    guard, has_extension, read_limited,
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

/// Which version of the wallpaper `path` (as [`locate`] names it) is on the
/// desktop: the one the user fixed, else the one that goes with the system
/// setting, for which `forced` is a stand-in (L12). Blocking.
pub(super) fn appearance_of(path: &Path, forced: Option<Appearance>) -> Appearance {
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty());
    let home = home.as_deref().map(Path::new);
    appearance_in(path, forced, home, guard, system_appearance)
}

/// [`appearance_of`] with the home folder, the guard every file read goes
/// through and the system setting.
fn appearance_in(
    path: &Path,
    forced: Option<Appearance>,
    home: Option<&Path>,
    guard: impl Fn(&Path) -> Result<PathBuf, Unavailable>,
    system: impl FnOnce() -> Appearance,
) -> Appearance {
    home.and_then(|home| guard(&home.join(INDEX)).ok())
        .and_then(|index| read_limited(&index, MAX_TEXT_BYTES).ok())
        .and_then(|index| fixed_in(&index, path))
        .or(forced)
        .unwrap_or_else(system)
}

fn system_appearance() -> Appearance {
    autoreleasepool(|_| {
        let defaults = NSUserDefaults::standardUserDefaults();
        appearance_setting(|key| {
            let value = defaults.stringForKey(&NSString::from_str(key))?;
            Some(value.to_string())
        })
    })
}

/// The system setting, given how to read one of the user's preferences.
fn appearance_setting(read: impl Fn(&str) -> Option<String>) -> Appearance {
    // There is no value while it is light.
    match read("AppleInterfaceStyle") {
        Some(style) if style.eq_ignore_ascii_case("dark") => Appearance::Dark,
        _ => Appearance::Light,
    }
}

/// The file to read for the `.madesktop` file `path`. Next to the thumbnail
/// it names, which is a blend of both, there may be one for light and one
/// for dark. Each of them goes through `guard`. Blocking.
pub(super) fn madesktop_source(
    path: &Path,
    appearance: Option<Appearance>,
    guard: impl Fn(&Path) -> Result<PathBuf, Unavailable>,
) -> Result<PathBuf, Unavailable> {
    let target = madesktop_target(path).ok_or(Unavailable::Unreadable)?;
    appearance
        .and_then(|appearance| {
            let suffix = match appearance {
                Appearance::Light => "Light",
                Appearance::Dark => "Dark",
            };
            let (stem, ext) = (target.file_stem()?.to_str()?, target.extension()?.to_str()?);
            guard(&target.with_file_name(format!("{stem} {suffix}.{ext}"))).ok()
        })
        .filter(|version| version.is_file())
        .map_or_else(|| guard(&target), Ok)
}

/// A `.madesktop` file is a property list naming a thumbnail image
/// (`thumbnailPath`); return that path. Blocking.
fn madesktop_target(path: &Path) -> Option<PathBuf> {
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

/// The user's wallpaper choices, in the home folder.
const INDEX: &str = "Library/Application Support/com.apple.wallpaper/Store/Index.plist";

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
    let index = guard(&home.join(INDEX))?;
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
        each_desktop(&root, 0, &mut |desktop| match desktop.and_then(entries) {
            Some(list) => choices.extend(list.iter().map(|entry| choice(&entry))),
            None => choices.push(Choice::Other),
        });
        Some(choices)
    })
}

/// Call `found` for every dictionary with `Choices` for a desktop, and with
/// `None` where the nesting is too deep to look.
fn each_desktop(dict: &Dict, depth: usize, found: &mut dyn FnMut(Option<&Dict>)) {
    // The real nesting is about 6.
    if depth > 16 {
        return found(None);
    }
    let (keys, values) = dict.to_vecs();
    for (key, value) in keys.iter().zip(values) {
        let key = key.downcast_ref::<NSString>().map(ToString::to_string);
        match key.as_deref() {
            Some("Idle" | "SystemDefault") => {}
            Some("Choices") => found(Some(dict)),
            _ => {
                if let Some(inner) = value.downcast_ref::<Dict>() {
                    each_desktop(inner, depth + 1, found);
                }
            }
        }
    }
}

fn entries(desktop: &Dict) -> Option<Retained<NSArray>> {
    value(desktop, "Choices")?.downcast().ok()
}

/// The version of the wallpaper `path` the user fixed, going by the content
/// of `Index.plist`. `None` if it is to follow the system, if nothing is
/// known, or if desktops with this wallpaper differ.
fn fixed_in(plist: &[u8], path: &Path) -> Option<Appearance> {
    autoreleasepool(|_| {
        let root = parse_plist(plist)?.downcast::<Dict>().ok()?;
        let mut fixed = Vec::new();
        each_desktop(&root, 0, &mut |desktop| {
            let Some((desktop, list)) = desktop.and_then(|d| Some((d, entries(d)?))) else {
                return;
            };
            for entry in list.iter() {
                if let Some(entry) = entry.downcast_ref::<Dict>() {
                    if is_choice_of(entry, path) {
                        fixed.push(fixed_by(desktop, entry));
                    }
                }
            }
        });
        let first = *fixed.first()?;
        first.filter(|_| fixed.iter().all(|f| *f == first))
    })
}

/// What the user picked for a wallpaper with two versions. The names and
/// values are those the system's own `WallpaperTypes.DynamicOption` and
/// `DynamicWallpaperChoiceConfiguration` are written with (macOS 26.5).
fn fixed_by(desktop: &Dict, entry: &Dict) -> Option<Appearance> {
    let picked = plist_in(desktop, "EncodedOptionValues").and_then(|options| {
        let picked = dict(&options, &["values", "style", "picker", "_0"])?;
        text(&picked, "id")
    });
    match picked.as_deref() {
        Some("light") => Some(Appearance::Light),
        Some("dark") => Some(Appearance::Dark),
        Some(_) => None,
        // The older form keeps it with the choice; 1 is "dynamic".
        None => match plist_in(entry, "Configuration").and_then(|c| number(&c, "style")) {
            Some(2) => Some(Appearance::Light),
            Some(3) => Some(Appearance::Dark),
            _ => None,
        },
    }
}

/// Whether `entry` is the choice of the wallpaper `path`.
fn is_choice_of(entry: &Dict, path: &Path) -> bool {
    let url = match text(entry, "Provider").as_deref() {
        Some("default") => return is_default_desktop(path),
        Some(IMAGE) => picture_url(
            entry,
            &["imageFile", "systemDesktopPicture"],
            "backgroundColor",
        ),
        Some("com.apple.wallpaper.choice.dynamic") => {
            picture_url(entry, &["systemDesktopPicture"], "style")
        }
        _ => None,
    };
    let chosen = url
        .and_then(|url| NSURL::URLWithString(&NSString::from_str(&url)))
        .and_then(|url| url.to_file_path());
    let Some(chosen) = chosen else {
        return false;
    };
    // The system names the downloaded picture of a `.madesktop` file.
    let is_download = || {
        path.parent()
            .is_some_and(|dir| dir.ends_with("com.apple.mobileAssetDesktop"))
            && has_extension(&chosen, &["madesktop"])
            && path.file_stem() == chosen.file_stem()
    };
    chosen == path || is_download()
}

fn choice(entry: &AnyObject) -> Choice {
    let Some(entry) = entry.downcast_ref::<Dict>() else {
        return Choice::Other;
    };
    match text(entry, "Provider").as_deref() {
        Some("default") => Choice::Default,
        Some("com.apple.wallpaper.choice.aerials") => plist_in(entry, "Configuration")
            .and_then(|config| text(&config, "assetID"))
            .filter(|id| is_asset_id(id))
            .map_or(Choice::Other, Choice::Aerial),
        // That kind also covers folders and shuffled photos, for which the
        // system may name no file and fall back to the stock picture.
        Some(IMAGE) if picture_url(entry, &["imageFile"], "backgroundColor").is_some() => {
            Choice::File
        }
        _ => Choice::Other,
    }
}

const IMAGE: &str = "com.apple.wallpaper.choice.image";

/// The address of the picture file `entry` chooses, if it is a choice of
/// one of these `kinds` or in the older form. That does not tell the kind;
/// it is recognized by the key `older`.
fn picture_url(entry: &Dict, kinds: &[&str], older: &str) -> Option<String> {
    let config = plist_in(entry, "Configuration")?;
    let url = if value(&config, "type").is_some() {
        text(&config, "type").filter(|kind| kinds.contains(&kind.as_str()))?;
        dict(&config, &["url"])?
    } else if value(&config, older).is_some() {
        // The older form lists the file next to the configuration.
        let files = value(entry, "Files")?.downcast::<NSArray>().ok()?;
        files.firstObject()?.downcast::<Dict>().ok()?
    } else {
        return None;
    };
    text(&url, "relative").filter(|url| url.starts_with("file://") && !url.ends_with('/'))
}

/// It becomes part of a file name.
fn is_asset_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn value(dict: &Dict, key: &str) -> Option<Retained<AnyObject>> {
    dict.objectForKey(&NSString::from_str(key))
}

/// The dictionary found by following `keys` inwards.
fn dict(outer: &Dict, keys: &[&str]) -> Option<Retained<Dict>> {
    let (key, rest) = keys.split_first()?;
    let inner = value(outer, key)?.downcast::<Dict>().ok()?;
    if rest.is_empty() {
        Some(inner)
    } else {
        dict(&inner, rest)
    }
}

fn text(dict: &Dict, key: &str) -> Option<String> {
    Some(value(dict, key)?.downcast_ref::<NSString>()?.to_string())
}

fn number(dict: &Dict, key: &str) -> Option<i64> {
    Some(value(dict, key)?.downcast_ref::<NSNumber>()?.as_i64())
}

/// The property list stored as data under `key`.
fn plist_in(dict: &Dict, key: &str) -> Option<Retained<Dict>> {
    let data = value(dict, key)?.downcast::<NSData>().ok()?;
    parse_plist(&data.to_vec())?.downcast().ok()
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
/// wallpapers are Display P3). Transparent parts come out black.
///
/// A dynamic wallpaper holds several pictures: this takes the one the file
/// marks for `appearance`, or its main one if there is no usable mark.
/// Blocking.
pub(super) fn decode(
    bytes: &[u8],
    limits: &Limits,
    appearance: Option<Appearance>,
) -> Result<RgbImage, Unavailable> {
    autoreleasepool(|_| {
        let data = CFData::from_bytes(bytes);
        // SAFETY: no options are passed.
        let source = unsafe { CGImageSource::with_data(&data, None) };
        let source = source.ok_or(Unavailable::DecodeFailed)?;
        // SAFETY: plain query of a valid source.
        let main = unsafe { source.primary_image_index() };
        let index = appearance.and_then(|a| marked_picture(&source, a));
        match index.filter(|index| *index != main) {
            // Rather the other version than none.
            Some(index) => reduced(&source, index, limits).or_else(|reason| {
                log::debug!("wallpaper: picture {index} not usable: {reason:?}");
                reduced(&source, main, limits)
            }),
            None => reduced(&source, main, limits),
        }
    })
}

/// The number of the picture for `appearance` in a file with several.
fn marked_picture(source: &CGImageSource, appearance: Appearance) -> Option<usize> {
    // SAFETY: plain queries of a valid source; no options are passed.
    let (count, metadata) = unsafe { (source.count(), source.metadata_at_index(0, None)) };
    let metadata = metadata.filter(|_| count > 1)?;
    // By appearance, by time of day, by position of the sun.
    ["apr", "h24", "solar"].iter().find_map(|kind| {
        let path = CFString::from_str(&format!("apple_desktop:{kind}"));
        // SAFETY: no parent is passed.
        let mark = unsafe { metadata.string_value_with_path(None, &path) }?;
        parse_mark(&mark.to_string(), appearance).filter(|index| *index < count)
    })
}

/// A mark is a property list in base64. The numbers of the light (`l`) and
/// the dark picture (`d`) are at the top (`apr`) or in `ap` (the others).
fn parse_mark(mark: &str, appearance: Appearance) -> Option<usize> {
    if mark.len() as u64 > MAX_TEXT_BYTES {
        return None;
    }
    let plist = NSData::initWithBase64EncodedString_options(
        NSData::alloc(),
        &NSString::from_str(mark),
        NSDataBase64DecodingOptions::IgnoreUnknownCharacters,
    )?;
    let root = parse_plist(&plist.to_vec())?.downcast::<Dict>().ok()?;
    let numbers = dict(&root, &["ap"]).unwrap_or(root);
    let key = match appearance {
        Appearance::Light => "l",
        Appearance::Dark => "d",
    };
    number(&numbers, key)?.try_into().ok()
}

fn reduced(source: &CGImageSource, index: usize, limits: &Limits) -> Result<RgbImage, Unavailable> {
    const FAILED: Unavailable = Unavailable::DecodeFailed;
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
    use objc2_core_foundation::CFMutableData;
    use objc2_foundation::NSDataBase64EncodingOptions;
    use objc2_image_io::{CGImageDestination, CGMutableImageMetadata};

    fn decode(bytes: &[u8], limits: &Limits) -> Result<RgbImage, Unavailable> {
        super::decode(bytes, limits, None)
    }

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
        let wallpaper = super::super::decode(&bytes, Decoder::System, None).unwrap();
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
        let config = data(&format!("<dict>{config}</dict>"));
        format!(
            "<dict><key>Configuration</key>{config}<key>Files</key><array>{files}</array>\
             <key>Provider</key><string>{provider}</string></dict>"
        )
    }

    /// A property list stored inside another one.
    fn data(body: &str) -> String {
        format!("<data>{}</data>", base64(plist(body).as_bytes()))
    }

    fn base64(bytes: &[u8]) -> String {
        NSData::with_bytes(bytes)
            .base64EncodedStringWithOptions(NSDataBase64EncodingOptions::empty())
            .to_string()
    }

    /// Add the option values to an [`entry`], as the system writes them.
    fn with_options(entry: &str, options: &str) -> String {
        let options = data(&format!(
            "<dict><key>values</key><dict>{options}</dict></dict>"
        ));
        let place = "<key>Shuffle</key>";
        assert!(entry.contains(place));
        entry.replace(
            place,
            &format!("<key>EncodedOptionValues</key>{options}{place}"),
        )
    }

    fn style(id: &str) -> String {
        format!(
            "<key>style</key><dict><key>picker</key><dict><key>_0</key><dict>\
             <key>id</key><string>{id}</string></dict></dict></dict>"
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

    // --- light and dark --------------------------------------------------

    use Appearance::{Dark, Light};

    fn mark(l: &str, d: &str) -> String {
        format!("<dict><key>l</key>{l}<key>d</key>{d}</dict>")
    }

    fn int(n: i64) -> String {
        format!("<integer>{n}</integer>")
    }

    #[test]
    fn marks_give_the_number_of_the_light_and_of_the_dark_picture() {
        let parse = |body: &str| {
            let mark = base64(plist(body).as_bytes());
            [Light, Dark].map(|a| parse_mark(&mark, a))
        };
        let top = mark(&int(4), &int(7));
        assert_eq!(parse(&top), [Some(4), Some(7)]);
        // By time and by the sun: next to the list for the time of day.
        let nested =
            |list: &str| format!("<dict><key>{list}</key><array/><key>ap</key>{top}</dict>");
        assert_eq!(parse(&nested("ti")), [Some(4), Some(7)]);
        assert_eq!(parse(&nested("si")), [Some(4), Some(7)]);

        for unusable in [
            "<dict><key>si</key><array/></dict>",
            "<dict><key>ap</key><string>x</string></dict>",
            "<array/>",
            &mark(&int(-1), &int(-9)),
            &mark("<string>0</string>", "<array/>"),
        ] {
            assert_eq!(parse(unusable), [None; 2], "{unusable}");
        }
        for unusable in ["", "%%%", "AAAA", &base64(b"bplist00\xff\xff\xff")] {
            assert_eq!(parse_mark(unusable, Dark), None, "{unusable}");
        }
        let huge = "A".repeat(MAX_TEXT_BYTES as usize + 1);
        assert_eq!(parse_mark(&huge, Dark), None);
        // The one in "Sonoma.heic".
        let binary =
            "YnBsaXN0MDDSAQIDBFFsUWQQABABCA0PERMAAAAAAAABAQAAAAAAAAAFAAAAAAAAAAAAAAAAAAAAFQ==";
        assert_eq!(parse_mark(binary, Light), Some(0));
        assert_eq!(parse_mark(binary, Dark), Some(1));
    }

    const RED: [u8; 3] = [200, 30, 30];
    const BLUE: [u8; 3] = [30, 30, 200];

    /// A file of `kind` with one-coloured pictures, the first of them the
    /// main one, and a mark. `None` if this Mac cannot write that kind.
    fn pictures(
        kind: &str,
        pictures: &[(u32, u32, [u8; 3])],
        mark: Option<(&str, &str)>,
    ) -> Option<Vec<u8>> {
        let out = CFMutableData::new(None, 0).unwrap();
        // SAFETY: valid objects of the documented types, no options.
        unsafe {
            let kind = CFString::from_str(kind);
            let file = CGImageDestination::with_data(&out, &kind, pictures.len(), None)?;
            for (n, (w, h, colour)) in pictures.iter().enumerate() {
                let mut png = std::io::Cursor::new(Vec::new());
                image::RgbImage::from_pixel(*w, *h, image::Rgb(*colour))
                    .write_to(&mut png, image::ImageFormat::Png)
                    .unwrap();
                let png = CFData::from_bytes(png.get_ref());
                let picture = CGImageSource::with_data(&png, None).unwrap();
                let picture = picture.image_at_index(0, None).unwrap();
                let metadata = CGMutableImageMetadata::new();
                if let (0, Some((key, body))) = (n, mark) {
                    let text = CFString::from_str(&base64(plist(body).as_bytes()));
                    assert!(metadata.register_namespace_for_prefix(
                        &CFString::from_str("http://ns.apple.com/namespace/1.0/"),
                        &CFString::from_str("apple_desktop"),
                        std::ptr::null_mut(),
                    ));
                    let path = CFString::from_str(&format!("apple_desktop:{key}"));
                    assert!(metadata.set_value_with_path(None, &path, &text));
                }
                file.add_image_and_metadata(&picture, Some(&metadata), None);
            }
            file.finalize().then(|| out.to_vec())
        }
    }

    #[test]
    fn a_file_with_two_pictures_gives_the_one_marked_for_the_appearance() {
        let both = [(64, 40, RED), (64, 40, BLUE)];
        let usual = mark(&int(0), &int(1));
        let swapped = mark(&int(1), &int(0));
        let nested = format!("<dict><key>ap</key>{usual}</dict>");
        let outside = mark(&int(2), &int(99));
        let half = mark(&int(1), "<string>?</string>");
        // The mark, and the colours for light and for dark.
        let cases = [
            (Some(("apr", usual.as_str())), RED, BLUE),
            (Some(("apr", &swapped)), BLUE, RED),
            (Some(("solar", &nested)), RED, BLUE),
            (Some(("h24", &nested)), RED, BLUE),
            // No mark, or none that can be used: the main picture.
            (None, RED, RED),
            (Some(("other", &usual)), RED, RED),
            (Some(("apr", &outside)), RED, RED),
            (Some(("apr", "<array/>")), RED, RED),
            (Some(("apr", &half)), BLUE, RED),
        ];
        for kind in ["public.heic", "public.tiff"] {
            for (mark, light, dark) in cases {
                let Some(file) = pictures(kind, &both, mark) else {
                    // Not every (virtual) Mac can write HEIC.
                    assert_eq!(kind, "public.heic");
                    continue;
                };
                for (appearance, expected) in
                    [(Some(Light), light), (Some(Dark), dark), (None, RED)]
                {
                    let img = super::decode(&file, &Limits::DEFAULT, appearance).unwrap();
                    close(&img.rgb[..3], expected, 12);
                }
            }
        }
    }

    #[test]
    fn the_size_limit_is_for_the_picture_taken_and_the_main_one_stands_in() {
        let tight = Limits {
            max_side: 100,
            ..Limits::DEFAULT
        };
        let file = |first, second| {
            let mark = mark(&int(0), &int(1));
            pictures("public.tiff", &[first, second], Some(("apr", &mark))).unwrap()
        };
        let (small, large) = ((64, 40, RED), (160, 100, BLUE));
        let take =
            |file: &[u8], a| super::decode(file, &tight, Some(a)).map(|i| i.rgb[..3].to_vec());
        // The main picture is too large, the one to take is not.
        let img = take(&file(large, small), Dark).unwrap();
        close(&img, RED, 12);
        assert_eq!(take(&file(large, small), Light), Err(Unavailable::TooLarge));
        // The other way round: better the main one than none.
        let img = take(&file(small, large), Dark).unwrap();
        close(&img, RED, 12);
        assert_eq!(take(&file(large, large), Dark), Err(Unavailable::TooLarge));
    }

    /// Two pictures, the second for dark (macOS 14 to 26).
    #[test]
    fn sonoma_of_this_mac_is_darker_in_the_dark() {
        let path = Path::new("/System/Library/Desktop Pictures/Sonoma.heic");
        if !path.exists() {
            return;
        }
        let bytes = read_limited(path, super::super::MAX_FILE_BYTES).unwrap();
        let brightness = |appearance| {
            let img = super::decode(&bytes, &Limits::DEFAULT, appearance).unwrap();
            img.rgb.iter().map(|v| u64::from(*v)).sum::<u64>() / img.rgb.len() as u64
        };
        let [light, dark, main] = [Some(Light), Some(Dark), None].map(brightness);
        assert!(dark + 20 < light, "{dark} and {light}");
        assert_eq!(main, light);
    }

    #[test]
    fn a_madesktop_file_leads_to_the_version_next_to_its_thumbnail() {
        let dir = std::env::temp_dir().join(format!("rk-madesktop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // The guard resolves links, and the temporary folder is behind one.
        let dir = std::fs::canonicalize(dir).unwrap();
        let thumbnail = dir.join("Lake.heic");
        let pointer = dir.join("Lake.madesktop");
        let text = format!(
            "<dict><key>thumbnailPath</key><string>{}</string></dict>",
            thumbnail.display()
        );
        std::fs::write(&pointer, plist(&text)).unwrap();
        for name in ["Lake.heic", "Lake Light.heic"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let source = |appearance| madesktop_source(&pointer, appearance, guard);
        assert_eq!(source(Some(Light)), Ok(dir.join("Lake Light.heic")));
        // Without a dark version, or with something else of that name.
        assert_eq!(source(Some(Dark)), Ok(thumbnail.clone()));
        std::fs::create_dir(dir.join("Lake Dark.heic")).unwrap();
        assert_eq!(source(Some(Dark)), Ok(thumbnail.clone()));
        std::fs::remove_dir(dir.join("Lake Dark.heic")).unwrap();
        std::fs::write(dir.join("Lake Dark.heic"), b"x").unwrap();
        assert_eq!(source(Some(Dark)), Ok(dir.join("Lake Dark.heic")));
        assert_eq!(source(None), Ok(thumbnail));
        std::fs::write(&pointer, b"garbage").unwrap();
        assert_eq!(source(Some(Dark)), Err(Unavailable::Unreadable));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn madesktop_versions_go_through_the_guard() {
        let dir = std::env::temp_dir().join(format!("rk-madesktop2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pointer = dir.join("Lake.madesktop");
        let thumbnail = dir.join("Lake.heic");
        let dark = dir.join("Lake Dark.heic");
        let text = format!(
            "<dict><key>thumbnailPath</key><string>{}</string></dict>",
            thumbnail.display()
        );
        std::fs::write(&pointer, plist(&text)).unwrap();
        // Both exist, so only the guard can keep them from being used.
        std::fs::write(&thumbnail, b"x").unwrap();
        std::fs::write(&dark, b"x").unwrap();
        let source = |refused: &[&PathBuf]| {
            madesktop_source(&pointer, Some(Dark), |path| {
                if refused.iter().any(|r| *r == path) {
                    Err(Unavailable::Protected)
                } else {
                    Ok(path.to_path_buf())
                }
            })
        };
        assert_eq!(source(&[]), Ok(dark.clone()));
        assert_eq!(source(&[&dark]), Ok(thumbnail.clone()));
        assert_eq!(source(&[&thumbnail]), Ok(dark.clone()));
        assert_eq!(source(&[&dark, &thumbnail]), Err(Unavailable::Protected));
        // What the guard resolved the path to is what is read.
        let resolved = dir.join("elsewhere.heic");
        std::fs::write(&resolved, b"x").unwrap();
        assert_eq!(
            madesktop_source(&pointer, Some(Dark), |_| Ok(resolved.clone())),
            Ok(resolved.clone())
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Through [`check_source`]: from the pointer file to the picture.
    #[test]
    fn a_madesktop_file_shows_the_version_for_the_appearance() {
        use super::super::{Check, check_source};

        let dir = std::env::temp_dir().join(format!("rk-madesktop3-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pointer = dir.join("Lake.madesktop");
        let text = format!(
            "<dict><key>thumbnailPath</key><string>{}/Lake.heic</string></dict>",
            dir.display()
        );
        std::fs::write(&pointer, plist(&text)).unwrap();
        let both = [120, 120, 120];
        for (name, colour) in [("Lake", both), ("Lake Light", RED), ("Lake Dark", BLUE)] {
            // The decoder goes by the content, not by the name.
            let mut png = std::io::Cursor::new(Vec::new());
            image::RgbImage::from_pixel(64, 40, image::Rgb(colour))
                .write_to(&mut png, image::ImageFormat::Png)
                .unwrap();
            std::fs::write(dir.join(format!("{name}.heic")), png.get_ref()).unwrap();
        }
        for (forced, name, colour) in [
            (Light, "Lake Light.heic", RED),
            (Dark, "Lake Dark.heic", BLUE),
        ] {
            let located = Located::File {
                path: pointer.clone(),
                decoder: Decoder::System,
            };
            let Check::Updated { sig, wallpaper } = check_source(Some(located), None, Some(forced))
            else {
                panic!("nothing to compare with, so it has to be read");
            };
            assert!(sig.unwrap().path.ends_with(name));
            close(&wallpaper.unwrap().thumb.rgb()[..3], colour, 2);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_system_setting_is_dark_only_if_it_says_so() {
        let setting = |stored: Option<&str>| {
            appearance_setting(|key| match key {
                "AppleInterfaceStyle" => stored.map(str::to_owned),
                // Any other key would hold the opposite.
                _ if stored.is_some_and(|s| s.eq_ignore_ascii_case("dark")) => None,
                _ => Some("Dark".to_owned()),
            })
        };
        assert_eq!(setting(Some("Dark")), Dark);
        assert_eq!(setting(Some("dark")), Dark);
        assert_eq!(setting(None), Light);
        for other in ["", "Light", "Darker", "1"] {
            assert_eq!(setting(Some(other)), Light, "{other}");
        }
    }

    #[test]
    fn a_fixed_version_goes_before_the_test_file_and_that_before_the_system() {
        let home = std::env::temp_dir().join(format!("rk-fixed-{}", std::process::id()));
        let file = home.join(INDEX);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let guard = |path: &Path| Ok(path.to_path_buf());
        let choose =
            |forced, system| appearance_in(Path::new(LAKE), forced, Some(&home), guard, || system);
        let store = |options: &str| {
            let photo = entry("Desktop", &image("imageFile", PHOTO));
            std::fs::write(&file, index(&with_options(&photo, options), &[])).unwrap();
        };

        for (id, fixed, other) in [("dark", Dark, Light), ("light", Light, Dark)] {
            store(&style(id));
            assert_eq!(choose(Some(other), other), fixed);
            assert_eq!(choose(None, other), fixed);
        }
        // Not read where the guard or the lack of a home folder forbids it.
        store(&style("dark"));
        let refuse = |_: &Path| Err(Unavailable::Protected);
        let lake = Path::new(LAKE);
        assert_eq!(
            appearance_in(lake, None, Some(&home), refuse, || Light),
            Light
        );
        assert_eq!(appearance_in(lake, None, None, guard, || Light), Light);

        // Nothing fixed, then nothing stored at all.
        store(&style("dynamic"));
        for _ in 0..2 {
            for (one, other) in [(Dark, Light), (Light, Dark)] {
                assert_eq!(choose(Some(one), other), one);
                assert_eq!(choose(None, one), one);
            }
            let _ = std::fs::remove_file(&file);
        }
        let _ = std::fs::remove_dir_all(home);
    }

    const LAKE: &str = "/Users/me/Pictures/a b.jpg";
    const DYNAMIC: &str = "com.apple.wallpaper.choice.dynamic";

    #[test]
    fn a_fixed_version_counts_only_for_the_wallpaper_shown() {
        let fixed = |choice: &str, options: &str, path: &str| {
            let desktop = with_options(&entry("Desktop", choice), options);
            fixed_in(&index(&desktop, &[]), Path::new(path))
        };
        let photo = image("imageFile", PHOTO);
        for (id, expected) in [
            ("light", Some(Light)),
            ("dark", Some(Dark)),
            ("dynamic", None),
            ("automatic", None),
            ("", None),
        ] {
            assert_eq!(fixed(&photo, &style(id), LAKE), expected, "{id}");
            assert_eq!(fixed(&older_image(PHOTO), &style(id), LAKE), expected);
        }
        assert_eq!(fixed(&photo, "", LAKE), None);
        assert_eq!(
            fixed(&photo, "<key>style</key><string>dark</string>", LAKE),
            None
        );
        // Another picture is shown.
        assert_eq!(
            fixed(&photo, &style("dark"), "/Users/me/Pictures/c.jpg"),
            None
        );
        assert_eq!(
            fixed(&image("imageFolder", PHOTO), &style("dark"), LAKE),
            None
        );

        let stock_path = "/System/Library/CoreServices/DefaultDesktop.heic";
        assert_eq!(fixed(&stock(), &style("dark"), stock_path), Some(Dark));
        assert_eq!(fixed(&stock(), &style("dark"), LAKE), None);

        // A picture of the system that is downloaded: the choice names the
        // pointer file, the system the picture.
        let dome = "<dict><key>relative</key>\
             <string>file:///System/Library/Desktop%20Pictures/Dome.madesktop</string></dict>";
        let config =
            format!("<key>type</key><string>systemDesktopPicture</string><key>url</key>{dome}");
        let newer = chosen(DYNAMIC, &config, "");
        let older = |style| chosen(DYNAMIC, &format!("<key>style</key>{}", int(style)), dome);
        let pointer = "/System/Library/Desktop Pictures/Dome.madesktop";
        let downloaded =
            "/Users/me/Library/Application Support/com.apple.mobileAssetDesktop/Dome.heic";
        for path in [pointer, downloaded] {
            assert_eq!(fixed(&newer, &style("dark"), path), Some(Dark));
            assert_eq!(fixed(&newer, "", path), None);
            // Before macOS 26 it was part of the choice.
            assert_eq!(fixed(&older(1), "", path), None);
            assert_eq!(fixed(&older(2), "", path), Some(Light));
            assert_eq!(fixed(&older(3), "", path), Some(Dark));
            assert_eq!(fixed(&older(3), &style("dynamic"), path), None);
        }
        for path in [
            "/Users/me/Pictures/Dome.heic",
            &downloaded.replace("Dome", "Peak"),
        ] {
            assert_eq!(fixed(&newer, &style("dark"), path), None, "{path}");
        }
    }

    #[test]
    fn desktops_that_differ_leave_it_to_the_system() {
        let photo =
            |options: &str| with_options(&entry("Desktop", &image("imageFile", PHOTO)), options);
        let fixed = |screens: &[String]| fixed_in(&index("", screens), Path::new(LAKE));
        let (dark, light) = (photo(&style("dark")), photo(&style("light")));
        assert_eq!(fixed(&[dark.clone(), dark.clone()]), Some(Dark));
        assert_eq!(fixed(&[dark.clone(), light]), None);
        assert_eq!(fixed(&[dark.clone(), photo("")]), None);
        assert_eq!(fixed(&[photo(""), dark.clone()]), None);
        // Desktops with other wallpapers have no say.
        let other = with_options(&entry("Desktop", &stock()), &style("light"));
        assert_eq!(fixed(&[other.clone(), dark.clone()]), Some(Dark));
        assert_eq!(fixed(&[other]), None);
        // Nor has the screen saver.
        let idle = dark.replace("<key>Desktop</key>", "<key>Idle</key>");
        assert_eq!(fixed(&[idle]), None);

        for damaged in [&b"garbage"[..], b"", &index(&dark, &[])[..200]] {
            assert_eq!(fixed_in(damaged, Path::new(LAKE)), None);
        }
        let damaged = dark.replace(
            "<key>EncodedOptionValues</key><data>",
            "<key>EncodedOptionValues</key><data>AAAA",
        );
        assert_eq!(fixed(&[damaged]), None);
        assert_eq!(fixed(&[]), None);
    }

    /// Through the whole chain, with the test overrides L05 and L12.
    #[tokio::test]
    async fn a_change_of_appearance_is_noticed_and_reported_only_if_it_shows() {
        use super::super::{Overrides, WallpaperWatcher};

        let dir = std::env::temp_dir().join(format!("rk-appearance-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (file, setting) = (dir.join("wall.heic"), dir.join("setting"));
        let mark = mark(&int(0), &int(1));
        // Decided by the content, so a TIFF will do where HEIC cannot be written.
        let write = |list: &[(u32, u32, [u8; 3])]| {
            let marked = Some(("apr", mark.as_str()));
            let bytes = pictures("public.heic", list, marked)
                .or_else(|| pictures("public.tiff", list, marked));
            std::fs::write(&file, bytes.unwrap()).unwrap();
        };
        let set = |text: &str| std::fs::write(&setting, text).unwrap();
        let watcher = || WallpaperWatcher {
            overrides: Overrides {
                file: Some(file.clone()),
                appearance: Some(setting.clone()),
                ..Overrides::default()
            },
            ..WallpaperWatcher::default()
        };
        let first_pixel = |w: Option<Option<super::super::Wallpaper>>| {
            w.unwrap().unwrap().thumb.rgb()[..3].to_vec()
        };

        write(&[(64, 40, RED), (64, 40, BLUE)]);
        set("light");
        let mut two = watcher();
        close(&first_pixel(two.poll().await), RED, 12);
        assert_eq!(two.poll().await, None);
        set("dark");
        close(&first_pixel(two.poll().await), BLUE, 12);
        assert_eq!(two.poll().await, None);
        set("light");
        close(&first_pixel(two.poll().await), RED, 12);

        write(&[(64, 40, RED)]);
        let mut one = watcher();
        close(&first_pixel(one.poll().await), RED, 12);
        let before = one.sig.clone();
        set("dark");
        assert_eq!(one.poll().await, None);
        // It was looked at again, with nothing to report.
        assert_ne!(one.sig, before);
        assert_eq!(one.sig.as_ref().unwrap().appearance, Some(Dark));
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
