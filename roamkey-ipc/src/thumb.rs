//! Wallpaper thumbnails and the per-computer tile colours (feature 003).
//!
//! A [`Thumb`] is an 8x5 grid of average colours (120 bytes) that stands in
//! for a computer's wallpaper: small enough for the LAN advertisement, too
//! coarse to show any content. The tile colour functions are copied
//! verbatim from the GTK frontend so a computer keeps its colour.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// Columns of the thumbnail grid.
pub const THUMB_COLS: usize = 8;
/// Rows of the thumbnail grid.
pub const THUMB_ROWS: usize = 5;
/// Bytes in a thumbnail (8 x 5 pixels, 3 bytes each).
pub const THUMB_BYTES: usize = THUMB_COLS * THUMB_ROWS * 3;
/// Width of [`Thumb::upscale_blurred`] output.
pub const UPSCALE_WIDTH: usize = 64;
/// Height of [`Thumb::upscale_blurred`] output.
pub const UPSCALE_HEIGHT: usize = 40;

/// Format version character at the start of the `wp` text.
const WP_VERSION: char = '1';
/// Length of the `wp` text: version character + 160 base64url characters.
const WP_LEN: usize = 1 + THUMB_BYTES / 3 * 4;
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Wallpaper colour blocks: 8x5 sRGB pixels, row-major.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Thumb([u8; THUMB_BYTES]);

impl Thumb {
    pub fn new(rgb: [u8; THUMB_BYTES]) -> Self {
        Self(rgb)
    }

    pub fn rgb(&self) -> &[u8; THUMB_BYTES] {
        &self.0
    }

    /// Averages an RGB image (row-major, 3 bytes per pixel) into 8x5 blocks.
    ///
    /// Column `i` covers `x` in `[i*w/8, (i+1)*w/8)`, row `j` covers `y` in
    /// `[j*h/5, (j+1)*h/5)`; plain arithmetic mean of the 8-bit sRGB values,
    /// rounded half up. `None` when `w < 8`, `h < 5` or the length is wrong.
    pub fn from_rgb(width: usize, height: usize, rgb: &[u8]) -> Option<Thumb> {
        if width < THUMB_COLS || height < THUMB_ROWS {
            return None;
        }
        if width.checked_mul(height)?.checked_mul(3)? != rgb.len() {
            return None;
        }
        let mut out = [0u8; THUMB_BYTES];
        for j in 0..THUMB_ROWS {
            let (y0, y1) = (j * height / THUMB_ROWS, (j + 1) * height / THUMB_ROWS);
            for i in 0..THUMB_COLS {
                let (x0, x1) = (i * width / THUMB_COLS, (i + 1) * width / THUMB_COLS);
                let n = ((x1 - x0) * (y1 - y0)) as u64;
                let mut sum = [0u64; 3];
                for y in y0..y1 {
                    for x in x0..x1 {
                        let p = (y * width + x) * 3;
                        for (c, s) in sum.iter_mut().enumerate() {
                            *s += u64::from(rgb[p + c]);
                        }
                    }
                }
                let o = (j * THUMB_COLS + i) * 3;
                for c in 0..3 {
                    out[o + c] = ((sum[c] + n / 2) / n) as u8;
                }
            }
        }
        Some(Thumb(out))
    }

    /// Text for the LAN advertisement: `1` + 160 base64url characters.
    pub fn to_wp(&self) -> String {
        let mut out = String::with_capacity(WP_LEN);
        out.push(WP_VERSION);
        for chunk in self.0.chunks(3) {
            let n = u32::from(chunk[0]) << 16 | u32::from(chunk[1]) << 8 | u32::from(chunk[2]);
            for shift in [18, 12, 6, 0] {
                out.push(char::from(B64[(n >> shift & 63) as usize]));
            }
        }
        out
    }

    /// Inverse of [`Thumb::to_wp`]; `None` for another version, length or
    /// any character outside the base64url alphabet.
    pub fn from_wp(text: &str) -> Option<Thumb> {
        if text.len() != WP_LEN || !text.starts_with(WP_VERSION) {
            return None;
        }
        let mut out = [0u8; THUMB_BYTES];
        for (k, chunk) in text.as_bytes()[1..].chunks(4).enumerate() {
            let mut n = 0u32;
            for &b in chunk {
                let v = B64.iter().position(|&a| a == b)?;
                n = n << 6 | v as u32;
            }
            out[k * 3] = (n >> 16) as u8;
            out[k * 3 + 1] = (n >> 8) as u8;
            out[k * 3 + 2] = n as u8;
        }
        Some(Thumb(out))
    }

    /// 64x40 RGB pixels (row-major): Catmull-Rom upscale of the 8x5 grid
    /// followed by three box blurs (7 taps, horizontal then vertical).
    /// Out-of-range samples use the nearest edge pixel.
    pub fn upscale_blurred(&self) -> Vec<u8> {
        let (w, h) = (UPSCALE_WIDTH, UPSCALE_HEIGHT);
        let mut buf = vec![0f32; w * h * 3];
        for v in 0..h {
            let sy = (v as f32 + 0.5) * THUMB_ROWS as f32 / h as f32 - 0.5;
            let (y0, wy) = catmull_rom_taps(sy);
            for u in 0..w {
                let sx = (u as f32 + 0.5) * THUMB_COLS as f32 / w as f32 - 0.5;
                let (x0, wx) = catmull_rom_taps(sx);
                for c in 0..3 {
                    let mut acc = 0f32;
                    for (dy, wyk) in wy.iter().enumerate() {
                        let yy = (y0 + dy as i32 - 1).clamp(0, THUMB_ROWS as i32 - 1) as usize;
                        for (dx, wxk) in wx.iter().enumerate() {
                            let xx = (x0 + dx as i32 - 1).clamp(0, THUMB_COLS as i32 - 1) as usize;
                            acc += wyk * wxk * f32::from(self.0[(yy * THUMB_COLS + xx) * 3 + c]);
                        }
                    }
                    buf[(v * w + u) * 3 + c] = acc;
                }
            }
        }
        for _ in 0..3 {
            box_blur_pass(&mut buf, w, h, true);
            box_blur_pass(&mut buf, w, h, false);
        }
        buf.iter()
            .map(|v| v.round().clamp(0.0, 255.0) as u8)
            .collect()
    }

    /// Opacity of the darkening overlay: from the brightest pixel of the
    /// bottom two rows (rows 3 and 4), `clamp(1 - 0.18 / Lmax, 0.25, 0.85)`;
    /// 0.25 when `Lmax` is 0. White gives 0.82, so white text keeps 4.5:1.
    pub fn overlay_alpha(&self) -> f32 {
        let lmax = self.0[3 * THUMB_COLS * 3..]
            .chunks(3)
            .map(|p| {
                relative_luminance([
                    f32::from(p[0]) / 255.0,
                    f32::from(p[1]) / 255.0,
                    f32::from(p[2]) / 255.0,
                ])
            })
            .fold(0.0f32, f32::max);
        if lmax <= 0.0 {
            return 0.25;
        }
        (1.0 - 0.18 / lmax).clamp(0.25, 0.85)
    }
}

/// First source index and the four Catmull-Rom (a = -0.5) weights for the
/// taps at `x0 - 1 ..= x0 + 2`.
fn catmull_rom_taps(s: f32) -> (i32, [f32; 4]) {
    let x0 = s.floor();
    let t = s - x0;
    let (t2, t3) = (t * t, t * t * t);
    (
        x0 as i32,
        [
            -0.5 * t3 + t2 - 0.5 * t,
            1.5 * t3 - 2.5 * t2 + 1.0,
            -1.5 * t3 + 2.0 * t2 + 0.5 * t,
            0.5 * t3 - 0.5 * t2,
        ],
    )
}

/// One box-blur pass (3 pixels either side, edge pixels repeated).
fn box_blur_pass(buf: &mut [f32], w: usize, h: usize, horizontal: bool) {
    let (len, lines) = if horizontal { (w, h) } else { (h, w) };
    let index = |line: usize, k: usize, c: usize| {
        if horizontal {
            (line * w + k) * 3 + c
        } else {
            (k * w + line) * 3 + c
        }
    };
    let mut tmp = vec![0f32; len];
    for line in 0..lines {
        for c in 0..3 {
            for (k, slot) in tmp.iter_mut().enumerate() {
                let mut sum = 0f32;
                for d in -3i32..=3 {
                    let kk = (k as i32 + d).clamp(0, len as i32 - 1) as usize;
                    sum += buf[index(line, kk, c)];
                }
                *slot = sum / 7.0;
            }
            for (k, v) in tmp.iter().enumerate() {
                buf[index(line, k, c)] = *v;
            }
        }
    }
}

impl Serialize for Thumb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_wp())
    }
}

impl<'de> Deserialize<'de> for Thumb {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct WpVisitor;
        impl de::Visitor<'_> for WpVisitor {
            type Value = Thumb;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a 161-character wallpaper thumbnail text")
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Thumb, E> {
                Thumb::from_wp(v).ok_or_else(|| E::custom("invalid wallpaper thumbnail text"))
            }
        }
        deserializer.deserialize_str(WpVisitor)
    }
}

// ---- Tile colours: copied verbatim from roamkey-gtk/src/device_tile.rs ----

/// What a tile's colour is derived from: the fingerprint when known,
/// otherwise the connection handle, otherwise the name.
pub fn color_seed(fingerprint: Option<&str>, handle: Option<u64>, name: &str) -> String {
    if let Some(fp) = fingerprint.map(str::trim).filter(|fp| !fp.is_empty()) {
        return crate::group::normalize_fingerprint(fp).unwrap_or_else(|| fp.to_lowercase());
    }
    match handle {
        Some(h) => format!("handle:{h}"),
        None => format!("name:{name}"),
    }
}

/// 64-bit FNV-1a: stable across runs and platforms, unlike `std`'s hasher.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// SplitMix64 finaliser: spreads FNV's output over all 64 bits so that
/// hue and gradient direction come from independent-looking bits.
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// sRGB colour, components in 0..=1.
pub type Rgb = [f32; 3];

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [r + m, g + m, b + m]
}

fn relative_luminance(rgb: Rgb) -> f32 {
    let lin = |c: f32| {
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2])
}

/// WCAG contrast ratio of white text on `rgb`.
pub fn contrast_with_white(rgb: Rgb) -> f32 {
    1.05 / (relative_luminance(rgb) + 0.05)
}

/// Minimum contrast of white text on the lighter end of the gradient.
pub const MIN_CONTRAST: f32 = 4.5;

/// Gradient (top-left, bottom-right) for a tile. Same seed, same colours;
/// white text on either end reaches [`MIN_CONTRAST`].
pub fn tile_colors(seed: &str) -> (Rgb, Rgb) {
    let hash = mix(fnv1a(seed));
    let hue = (hash % 360) as f32;
    // An independent bit decides which way the gradient turns, so two
    // seeds with a similar base hue still look different.
    let turn = if (hash >> 40) & 1 == 0 { 38.0 } else { -38.0 };
    // And another one picks a lighter or deeper shade.
    let shade = if (hash >> 41) & 1 == 0 { 0.0 } else { 0.10 };
    let start = readable(hue, 0.62, 0.50 - shade);
    let end = readable(hue + turn, 0.56, 0.38 - shade);
    (start, end)
}

/// `hsl(hue, saturation, light)`, darkened until white text on it
/// reaches [`MIN_CONTRAST`].
fn readable(hue: f32, saturation: f32, mut light: f32) -> Rgb {
    let mut rgb = hsl_to_rgb(hue, saturation, light);
    while contrast_with_white(rgb) < MIN_CONTRAST && light > 0.1 {
        light -= 0.01;
        rgb = hsl_to_rgb(hue, saturation, light);
    }
    rgb
}

#[cfg(test)]
mod tests {
    use super::*;

    const FP_A: &str = "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5";

    fn image(w: usize, h: usize, f: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
        let mut v = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                v.extend_from_slice(&f(x, y));
            }
        }
        v
    }

    fn cell(t: &Thumb, i: usize, j: usize) -> [u8; 3] {
        let o = (j * THUMB_COLS + i) * 3;
        [t.0[o], t.0[o + 1], t.0[o + 2]]
    }

    fn gradient_thumb() -> Thumb {
        let mut b = [0u8; THUMB_BYTES];
        for (k, v) in b.iter_mut().enumerate() {
            *v = (k * 7 % 256) as u8;
        }
        Thumb::new(b)
    }

    #[test]
    fn from_rgb_averages_evenly_divisible_regions() {
        let rgb = image(16, 10, |x, y| [(x / 2 * 20) as u8, (y / 2 * 40) as u8, 7]);
        let t = Thumb::from_rgb(16, 10, &rgb).unwrap();
        for j in 0..THUMB_ROWS {
            for i in 0..THUMB_COLS {
                assert_eq!(cell(&t, i, j), [(i * 20) as u8, (j * 40) as u8, 7]);
            }
        }
    }

    #[test]
    fn from_rgb_9x6_uneven_regions_and_rounding() {
        // Columns start at 0,1,2,3,4,5,6,7 and end at 9; rows 0,1,2,3,4 and 6.
        let rgb = image(9, 6, |x, y| [(x * 10 + y) as u8, 0, 255]);
        let t = Thumb::from_rgb(9, 6, &rgb).unwrap();
        assert_eq!(cell(&t, 0, 0), [0, 0, 255]);
        assert_eq!(cell(&t, 3, 2), [32, 0, 255]);
        // Last cell: x in {7, 8}, y in {4, 5}: (74 + 84 + 75 + 85) / 4 = 79.5 -> 80.
        assert_eq!(cell(&t, 7, 4), [80, 0, 255]);
        // Cell (6, 4): x = 6, y in {4, 5}: (64 + 65) / 2 = 64.5 -> 65.
        assert_eq!(cell(&t, 6, 4), [65, 0, 255]);
    }

    #[test]
    fn from_rgb_17x11_uneven_regions() {
        // Columns start at 0,2,4,6,8,10,12,14 and end at 17; rows 0,2,4,6,8 and 11.
        let rgb = image(17, 11, |x, y| [x as u8, y as u8, 200]);
        let t = Thumb::from_rgb(17, 11, &rgb).unwrap();
        // x in 14..17 -> 15; y in 8..11 -> 9.
        assert_eq!(cell(&t, 7, 4), [15, 9, 200]);
        // x in {6, 7} -> 6.5 -> 7; y in {4, 5} -> 4.5 -> 5.
        assert_eq!(cell(&t, 3, 2), [7, 5, 200]);
        // x in {2, 3} -> 3; y in {2, 3} -> 3 (2.5 rounds up).
        assert_eq!(cell(&t, 1, 1), [3, 3, 200]);
    }

    #[test]
    fn from_rgb_rounds_half_up_and_down() {
        // 16x5: each cell averages two horizontal pixels.
        let rgb = image(16, 5, |x, _| {
            if x % 2 == 0 {
                [10, 10, 10]
            } else {
                [11, 12, 13]
            }
        });
        let t = Thumb::from_rgb(16, 5, &rgb).unwrap();
        // (10 + 11) / 2 = 10.5 -> 11, (10 + 12) / 2 = 11, (10 + 13) / 2 = 11.5 -> 12.
        assert_eq!(cell(&t, 4, 2), [11, 11, 12]);
        // 2x2 cells: (10 + 10 + 10 + 11) / 4 = 10.25 -> 10.
        let rgb = image(16, 10, |x, y| {
            if x % 2 == 1 && y % 2 == 1 {
                [11; 3]
            } else {
                [10; 3]
            }
        });
        assert_eq!(cell(&Thumb::from_rgb(16, 10, &rgb).unwrap(), 0, 0), [10; 3]);
    }

    #[test]
    fn from_rgb_minimum_size_is_one_pixel_per_cell() {
        let rgb = image(8, 5, |x, y| [x as u8, y as u8, 0]);
        let t = Thumb::from_rgb(8, 5, &rgb).unwrap();
        assert_eq!(cell(&t, 5, 3), [5, 3, 0]);
    }

    #[test]
    fn from_rgb_rejects_small_or_mismatched_input() {
        let ok = vec![0u8; 8 * 5 * 3];
        assert!(Thumb::from_rgb(8, 5, &ok).is_some());
        assert!(Thumb::from_rgb(7, 5, &[0u8; 7 * 5 * 3]).is_none());
        assert!(Thumb::from_rgb(8, 4, &[0u8; 8 * 4 * 3]).is_none());
        assert!(Thumb::from_rgb(8, 5, &ok[1..]).is_none());
        assert!(Thumb::from_rgb(8, 5, &[ok.clone(), vec![0]].concat()).is_none());
        assert!(Thumb::from_rgb(0, 0, &[]).is_none());
        assert!(Thumb::from_rgb(usize::MAX, usize::MAX, &ok).is_none());
    }

    #[test]
    fn wp_known_encodings() {
        let zeros = Thumb::new([0; THUMB_BYTES]).to_wp();
        assert_eq!(zeros, format!("1{}", "A".repeat(160)));
        let ones = Thumb::new([255; THUMB_BYTES]).to_wp();
        assert_eq!(ones, format!("1{}", "_".repeat(160)));
        // RFC 4648 section 5: 0xfb 0xff 0xbf -> "-_-_".
        let mut b = [0u8; THUMB_BYTES];
        b[..3].copy_from_slice(&[0xfb, 0xef, 0xbe]);
        assert!(Thumb::new(b).to_wp().starts_with("1----"));
    }

    #[test]
    fn wp_round_trips() {
        let t = gradient_thumb();
        let wp = t.to_wp();
        assert_eq!(wp.len(), 161);
        assert!(wp.starts_with('1'));
        assert!(wp.bytes().skip(1).all(|b| B64.contains(&b)));
        assert_eq!(Thumb::from_wp(&wp), Some(t));
    }

    #[test]
    fn wp_rejects_invalid_input() {
        let wp = gradient_thumb().to_wp();
        assert!(Thumb::from_wp("").is_none());
        assert!(Thumb::from_wp("1").is_none());
        assert!(Thumb::from_wp(&format!("2{}", &wp[1..])).is_none());
        assert!(Thumb::from_wp(&wp[..160]).is_none());
        assert!(Thumb::from_wp(&format!("{wp}A")).is_none());
        assert!(Thumb::from_wp(&format!("{}+", &wp[..160])).is_none());
        assert!(Thumb::from_wp(&format!("{}=", &wp[..160])).is_none());
        assert!(Thumb::from_wp(&format!("{} ", &wp[..160])).is_none());
        // Same byte length, but a multi-byte character in the body.
        assert!(Thumb::from_wp(&format!("{}é", &wp[..159])).is_none());
    }

    #[test]
    fn thumb_serde_round_trip() {
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct Holder {
            wallpaper: Option<Thumb>,
        }
        let h = Holder {
            wallpaper: Some(gradient_thumb()),
        };
        let json = serde_json::to_string(&h).unwrap();
        assert_eq!(
            json,
            format!("{{\"wallpaper\":\"{}\"}}", gradient_thumb().to_wp())
        );
        assert_eq!(serde_json::from_str::<Holder>(&json).unwrap(), h);
        let none = Holder { wallpaper: None };
        let json = serde_json::to_string(&none).unwrap();
        assert_eq!(serde_json::from_str::<Holder>(&json).unwrap(), none);
        assert!(serde_json::from_str::<Thumb>("\"1abc\"").is_err());
        assert!(serde_json::from_str::<Thumb>("42").is_err());
    }

    #[test]
    fn upscale_has_expected_size() {
        let out = gradient_thumb().upscale_blurred();
        assert_eq!(out.len(), 64 * 40 * 3);
    }

    #[test]
    fn upscale_keeps_a_solid_colour() {
        let mut b = [0u8; THUMB_BYTES];
        for p in b.chunks_mut(3) {
            p.copy_from_slice(&[12, 200, 77]);
        }
        let out = Thumb::new(b).upscale_blurred();
        assert!(out.chunks(3).all(|p| p == [12, 200, 77]));
    }

    #[test]
    fn upscale_follows_the_source_left_to_right() {
        let mut b = [0u8; THUMB_BYTES];
        for (k, p) in b.chunks_mut(3).enumerate() {
            let v = if k % THUMB_COLS < 4 { 0 } else { 255 };
            p.copy_from_slice(&[v; 3]);
        }
        let out = Thumb::new(b).upscale_blurred();
        let at = |u: usize, v: usize| out[(v * UPSCALE_WIDTH + u) * 3];
        assert!(at(2, 20) < 20);
        assert!(at(61, 20) > 235);
        assert!(at(30, 20) < at(33, 20));
    }

    #[test]
    fn overlay_is_082_for_white_and_025_for_black() {
        assert!((Thumb::new([255; THUMB_BYTES]).overlay_alpha() - 0.82).abs() < 1e-4);
        assert_eq!(Thumb::new([0; THUMB_BYTES]).overlay_alpha(), 0.25);
    }

    #[test]
    fn overlay_looks_only_at_the_bottom_two_rows() {
        let mut b = [0u8; THUMB_BYTES];
        b[..3 * THUMB_COLS * 3].fill(255);
        assert_eq!(Thumb::new(b).overlay_alpha(), 0.25);
        // One white pixel in row index 3 is enough.
        let mut b = [0u8; THUMB_BYTES];
        let o = (3 * THUMB_COLS + 5) * 3;
        b[o..o + 3].fill(255);
        assert!((Thumb::new(b).overlay_alpha() - 0.82).abs() < 1e-4);
        // The last row counts as well.
        let mut b = [0u8; THUMB_BYTES];
        b[THUMB_BYTES - 3..].fill(255);
        assert!((Thumb::new(b).overlay_alpha() - 0.82).abs() < 1e-4);
    }

    #[test]
    fn overlay_is_clamped() {
        // Mid grey: Lmax ~ 0.216, 1 - 0.18 / 0.216 ~ 0.166 -> clamped up to 0.25.
        assert_eq!(Thumb::new([128; THUMB_BYTES]).overlay_alpha(), 0.25);
        // Light grey sits between the bounds.
        let a = Thumb::new([230; THUMB_BYTES]).overlay_alpha();
        assert!(a > 0.25 && a < 0.85);
    }

    #[test]
    fn white_text_stays_readable_under_the_overlay() {
        // White text over the overlay on the brightest wallpaper: blend a
        // white background with black at `alpha`.
        let alpha = Thumb::new([255; THUMB_BYTES]).overlay_alpha();
        let bg = 1.0 - alpha;
        assert!(contrast_with_white([bg; 3]) >= 4.5 - 1e-3);
    }

    fn bits(c: Rgb) -> [u32; 3] {
        c.map(f32::to_bits)
    }

    /// Expected values were computed by running the unmodified
    /// `tile_colors` from `roamkey-gtk/src/device_tile.rs` on each seed
    /// (a scratch program outside the repository); compared bit for bit.
    #[test]
    fn tile_colors_match_the_original_implementation() {
        let long = format!("name:{}", "sample-long-".repeat(20));
        let cases: [(&str, [u32; 3], [u32; 3]); 6] = [
            (
                FP_A,
                [1039731056, 1057273311, 1054031507],
                [1039945800, 1054843968, 1042171128],
            ),
            (
                "sample-fp-1",
                [1041999331, 1056105616, 1059447636],
                [1039945800, 1054843968, 1051862545],
            ),
            (
                "handle:3",
                [1056494852, 1055662702, 1038711002],
                [1054843968, 1046380198, 1039945800],
            ),
            (
                "name:sample-mini",
                [1044549468, 1054190772, 1062165545],
                [1041247714, 1056937767, 1056937767],
            ),
            (
                "",
                [1062165545, 1046629843, 1044549468],
                [1058521534, 1043019386, 1054128142],
            ),
            (
                &long,
                [1054163932, 1041999331, 1059447636],
                [1054843968, 1039945800, 1053090191],
            ),
        ];
        for (seed, start, end) in cases {
            let (s, e) = tile_colors(seed);
            assert_eq!((bits(s), bits(e)), (start, end), "seed {seed:?}");
        }
        // One value spelled out, for readability.
        let (s, e) = tile_colors("sample-fp-1");
        assert_eq!(s, [0.152, 0.47440004, 0.648]);
        assert_eq!(e, [0.1232, 0.4368, 0.34794667]);
        assert_eq!(fnv1a("abc"), 0xe71f_a219_0541_574b);
    }

    #[test]
    fn same_seed_always_gives_the_same_colours() {
        for seed in ["", "x", FP_A, "handle:9"] {
            assert_eq!(tile_colors(seed), tile_colors(seed));
        }
        let a = color_seed(Some(FP_A), Some(3), "sample-studio");
        let b = color_seed(Some(&format!(" {} ", FP_A.to_uppercase())), None, "other");
        assert_eq!(a, FP_A);
        assert_eq!(a, b);
        assert_ne!(tile_colors("handle:7"), tile_colors("handle:8"));
    }

    #[test]
    fn seed_falls_back_to_handle_then_name() {
        assert_eq!(color_seed(None, Some(7), "x"), "handle:7");
        assert_eq!(color_seed(Some("  "), None, "sample-pc"), "name:sample-pc");
        assert_eq!(color_seed(Some("Not-A-Print"), None, "x"), "not-a-print");
    }

    #[test]
    fn white_text_is_readable_on_every_hue() {
        for n in 0..2000u32 {
            let (start, end) = tile_colors(&format!("seed-{n}"));
            assert!(contrast_with_white(start) >= MIN_CONTRAST, "seed-{n} start");
            assert!(contrast_with_white(end) >= MIN_CONTRAST, "seed-{n} end");
        }
    }
}
