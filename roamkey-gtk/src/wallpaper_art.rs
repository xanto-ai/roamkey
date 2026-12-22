//! Turns a computer's wallpaper picture into what its tile draws: the
//! picture cropped to the tile, a frosted-glass version of it for hovering,
//! and how dark the area behind the text has to be (research R16.3).
//!
//! All of it happens once per picture, away from the main thread; drawing a
//! frame then only pastes textures.

use gtk::{gdk, glib, prelude::*};
use roamkey_ipc::{
    picture::Picture,
    thumb::{MIN_CONTRAST, Rgb, contrast_with_white},
};

/// Textures have this many pixels per unit of tile size, for HiDPI screens.
const OVERSAMPLE: usize = 2;
/// Blur radius (standard deviation) of the frosted picture, as a share of
/// its width: colours and rough outlines stay recognisable.
const FROST_SIGMA: f32 = 0.0105;
/// The frosted picture is a little darker than the clear one.
const FROST_KEEP: f32 = 0.95;
/// Contrast the shade is computed for: [`MIN_CONTRAST`] plus what rounding
/// to 8 bits can lose while a frame is put together.
const AIM_CONTRAST: f32 = MIN_CONTRAST + 0.1;
/// A colour with no component above this has [`AIM_CONTRAST`] for sure
/// (it is not brighter than this grey).
const SAFE_COMPONENT: f32 = 0.459;
/// The shade starts this far down, as a share of the distance from the top
/// of the tile to its text; above it the picture is untouched.
pub const SHADE_START: f32 = 0.35;

/// An sRGB image, row-major, 3 bytes per pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixels {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

impl Pixels {
    fn texture(self) -> gdk::MemoryTexture {
        gdk::MemoryTexture::new(
            self.width as i32,
            self.height as i32,
            gdk::MemoryFormat::R8g8b8,
            &glib::Bytes::from_owned(self.rgb),
            self.width * 3,
        )
    }
}

/// What a tile needs of a picture, before it becomes textures.
#[derive(Clone, Debug)]
pub struct Art {
    pub clear: Pixels,
    pub frosted: Pixels,
    pub shade: Shade,
}

/// How dark a black layer has to be for white text to stay readable, for
/// text starting at any row of the picture.
#[derive(Clone, Debug)]
pub struct Shade {
    /// Opacity needed when the text covers this row and everything below;
    /// never grows from one row to the next.
    from_row: Vec<f32>,
}

impl Shade {
    /// Opacity for text whose upper edge is at `y`, a fraction of the
    /// picture's height.
    pub fn alpha_below(&self, y: f32) -> f32 {
        // One row more: scaling mixes neighbouring rows.
        let row = (y * self.from_row.len() as f32).floor() as usize;
        let row = row.saturating_sub(1).min(self.from_row.len() - 1);
        self.from_row[row]
    }
}

/// Opacity of the shade at `y` when it has to be `full` from `text_top`
/// down: nothing in the upper part, then a soft slope that ends where the
/// text starts.
pub fn shade_alpha(y: f32, text_top: f32, full: f32) -> f32 {
    let start = text_top * SHADE_START;
    if y >= text_top {
        return full;
    }
    let t = ((y - start) / (text_top - start)).clamp(0.0, 1.0);
    // Smoothstep: a plain slope leaves visible creases at its ends.
    full * t * t * (3.0 - 2.0 * t)
}

/// The part of a `source` image that fills `target`, centred and with the
/// target's proportions: `(x, y, width, height)`.
fn cover(source: (usize, usize), target: (usize, usize)) -> (f32, f32, f32, f32) {
    let (sw, sh) = (source.0 as f32, source.1 as f32);
    let aspect = target.0 as f32 / target.1 as f32;
    let (w, h) = if sw / sh > aspect {
        (sh * aspect, sh)
    } else {
        (sw, sw / aspect)
    };
    ((sw - w) / 2.0, (sh - h) / 2.0, w, h)
}

/// Which source samples make up one output sample: consecutive ones from
/// `first` on. Those outside the image count as the nearest edge sample.
struct Taps {
    first: isize,
    weights: Vec<f32>,
}

/// `count` outputs of `kernel` (nonzero within `support`), centred at
/// `centre(i)` and stretched by `scale` source samples.
fn taps(
    count: usize,
    centre: impl Fn(usize) -> f32,
    scale: f32,
    support: f32,
    kernel: impl Fn(f32) -> f32,
) -> Vec<Taps> {
    (0..count)
        .map(|i| {
            let centre = centre(i);
            let first = (centre - support * scale).ceil() as isize;
            let last = (centre + support * scale).floor() as isize;
            let mut weights: Vec<f32> = (first..=last)
                .map(|s| kernel((s as f32 - centre) / scale))
                .collect();
            let sum: f32 = weights.iter().sum();
            weights.iter_mut().for_each(|w| *w /= sum);
            Taps { first, weights }
        })
        .collect()
}

/// Catmull-Rom: sharp when shrinking, smooth when enlarging.
fn catmull_rom(x: f32) -> f32 {
    let x = x.abs();
    if x < 1.0 {
        (1.5 * x - 2.5) * x * x + 1.0
    } else if x < 2.0 {
        ((-0.5 * x + 2.5) * x - 4.0) * x + 2.0
    } else {
        0.0
    }
}

fn resize_taps(count: usize, from: f32, length: f32) -> Vec<Taps> {
    let step = length / count as f32;
    let centre = |i: usize| from + (i as f32 + 0.5) * step - 0.5;
    taps(count, centre, step.max(1.0), 2.0, catmull_rom)
}

fn blur_taps(count: usize, sigma: f32) -> Vec<Taps> {
    taps(count, |i| i as f32, sigma, 3.0, |x| (-0.5 * x * x).exp())
}

/// Applies `columns` to every row, then `rows` to every column.
fn filter(image: &Pixels, columns: &[Taps], rows: &[Taps]) -> Pixels {
    let (width, height) = (columns.len(), rows.len());
    let mut wide = vec![0f32; width * image.height * 3];
    for (line, out) in image
        .rgb
        .chunks_exact(image.width * 3)
        .zip(wide.chunks_exact_mut(width * 3))
    {
        for (taps, out) in columns.iter().zip(out.chunks_exact_mut(3)) {
            for (k, weight) in taps.weights.iter().enumerate() {
                let x = (taps.first + k as isize).clamp(0, image.width as isize - 1) as usize;
                for c in 0..3 {
                    out[c] += weight * f32::from(line[x * 3 + c]);
                }
            }
        }
    }
    let mut rgb = Vec::with_capacity(width * height * 3);
    let mut sum = vec![0f32; width * 3];
    for taps in rows {
        sum.fill(0.0);
        for (k, weight) in taps.weights.iter().enumerate() {
            let y = (taps.first + k as isize).clamp(0, image.height as isize - 1) as usize;
            let line = &wide[y * width * 3..(y + 1) * width * 3];
            for (sum, value) in sum.iter_mut().zip(line) {
                *sum += weight * value;
            }
        }
        // Float to integer casts saturate, which cuts off the overshoot.
        rgb.extend(sum.iter().map(|v| v.round() as u8));
    }
    Pixels { width, height, rgb }
}

/// The shade for text over any of `images` (all of the same size).
///
/// It then also holds for every mixture of them: mixing adds up sRGB
/// values, luminance is a convex function of those, so a mixture is never
/// brighter than the brighter one of its parts.
fn shade_for(images: &[&Pixels]) -> Shade {
    let height = images[0].height;
    let mut from_row = vec![0f32; height];
    // Share of the light the black layer may let through so far.
    let mut keep = 1f32;
    for row in (0..height).rev() {
        for image in images {
            let stride = image.width * 3;
            for pixel in image.rgb[row * stride..(row + 1) * stride].chunks_exact(3) {
                let rgb = [0, 1, 2].map(|c| f32::from(pixel[c]) / 255.0);
                if rgb.iter().all(|c| c * keep <= SAFE_COMPONENT) || readable(rgb, keep) {
                    continue;
                }
                let (mut low, mut high) = (0f32, keep);
                for _ in 0..16 {
                    let middle = (low + high) / 2.0;
                    if readable(rgb, middle) {
                        low = middle;
                    } else {
                        high = middle;
                    }
                }
                keep = low;
            }
        }
        from_row[row] = 1.0 - keep;
    }
    Shade { from_row }
}

fn readable(rgb: Rgb, keep: f32) -> bool {
    contrast_with_white(rgb.map(|c| c * keep)) >= AIM_CONTRAST
}

/// Prepares `image` for a tile of `size`. `None` for an empty image or one
/// whose pixels do not match its size.
pub fn render(image: &Pixels, size: (usize, usize)) -> Option<Art> {
    if image.width == 0 || image.height == 0 || size.0 == 0 || size.1 == 0 {
        return None;
    }
    if image.width.checked_mul(image.height)?.checked_mul(3)? != image.rgb.len() {
        return None;
    }
    let (width, height) = (size.0 * OVERSAMPLE, size.1 * OVERSAMPLE);
    let (x, y, w, h) = cover((image.width, image.height), (width, height));
    let clear = filter(image, &resize_taps(width, x, w), &resize_taps(height, y, h));
    let sigma = width as f32 * FROST_SIGMA;
    let mut frosted = filter(&clear, &blur_taps(width, sigma), &blur_taps(height, sigma));
    for v in &mut frosted.rgb {
        *v = (f32::from(*v) * FROST_KEEP).round() as u8;
    }
    let shade = shade_for(&[&clear, &frosted]);
    Some(Art {
        clear,
        frosted,
        shade,
    })
}

/// Decodes a picture. `None` when it is damaged.
pub fn decode(picture: &Picture) -> Option<Pixels> {
    let texture = gdk::Texture::from_bytes(&glib::Bytes::from(picture.jpeg()))
        // The error is about the format; it has none of the contents.
        .inspect_err(|e| log::warn!("cannot decode a wallpaper picture: {e}"))
        .ok()?;
    let (width, height) = (
        usize::try_from(texture.width()).ok()?,
        usize::try_from(texture.height()).ok()?,
    );
    let mut argb = vec![0u8; width.checked_mul(height)?.checked_mul(4)?];
    if argb.is_empty() {
        return None;
    }
    texture.download(&mut argb, width * 4);
    // Cairo's ARGB32: one native-endian u32 per pixel. A JPEG has no
    // transparency, so premultiplied or not makes no difference.
    let rgb = argb
        .chunks_exact(4)
        .flat_map(|p| {
            let [_, r, g, b] = u32::from_ne_bytes([p[0], p[1], p[2], p[3]]).to_be_bytes();
            [r, g, b]
        })
        .collect();
    Some(Pixels { width, height, rgb })
}

/// [`Art`] ready to be drawn.
pub struct ArtTextures {
    pub clear: gdk::MemoryTexture,
    pub frosted: gdk::MemoryTexture,
    pub shade: Shade,
}

/// Everything above in one go. Takes some milliseconds: run it off the
/// main thread.
pub fn prepare(picture: &Picture, size: (usize, usize)) -> Option<ArtTextures> {
    let art = render(&decode(picture)?, size)?;
    Some(ArtTextures {
        clear: art.clear.texture(),
        frosted: art.frosted.texture(),
        shade: art.shade,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID: (usize, usize) = (184, 104);
    const HERO: (usize, usize) = (196, 122);

    fn image(width: usize, height: usize, f: impl Fn(usize, usize) -> [u8; 3]) -> Pixels {
        let mut rgb = Vec::with_capacity(width * height * 3);
        for y in 0..height {
            for x in 0..width {
                rgb.extend_from_slice(&f(x, y));
            }
        }
        Pixels { width, height, rgb }
    }

    fn at(image: &Pixels, x: usize, y: usize) -> [u8; 3] {
        let o = (y * image.width + x) * 3;
        [image.rgb[o], image.rgb[o + 1], image.rgb[o + 2]]
    }

    fn noise(x: usize, y: usize) -> [u8; 3] {
        let mut z = (x as u64) << 32 | y as u64;
        z = (z ^ (z >> 30)).wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        let b = (z ^ (z >> 31)).to_le_bytes();
        [b[0], b[1], b[2]]
    }

    fn samples() -> Vec<(&'static str, Pixels)> {
        let checks = |size: usize| {
            image(640, 400, move |x, y| {
                [if (x / size + y / size) & 1 == 0 {
                    255
                } else {
                    0
                }; 3]
            })
        };
        vec![
            ("white", image(640, 400, |_, _| [255; 3])),
            ("black", image(640, 400, |_, _| [0; 3])),
            ("fine checks", checks(3)),
            ("coarse checks", checks(40)),
            (
                "stripes",
                image(640, 400, |x, _| {
                    [[255, 230, 0], [0, 255, 255], [255, 0, 255], [20, 20, 20]][x / 12 % 4]
                }),
            ),
            (
                "bright above",
                image(
                    640,
                    400,
                    |_, y| if y < 200 { [255; 3] } else { [10, 12, 30] },
                ),
            ),
            (
                "bright below",
                image(640, 400, |_, y| if y < 330 { [10; 3] } else { [255; 3] }),
            ),
            ("noise", image(640, 400, noise)),
            ("one bright spot", {
                image(640, 400, |x, y| {
                    let near = x.abs_diff(300) < 4 && y.abs_diff(350) < 4;
                    if near { [255; 3] } else { [5, 20, 5] }
                })
            }),
        ]
    }

    /// Lowest contrast of white text from `text_top` down, composited the
    /// way the tile does it, with rounding to 8 bits after every layer.
    fn lowest_contrast(art: &Art, text_top: f32, frost: f32) -> f32 {
        let full = art.shade.alpha_below(text_top);
        let first = (text_top * art.clear.height as f32).floor() as usize;
        let from = first * art.clear.width * 3;
        art.clear.rgb[from..]
            .chunks_exact(3)
            .zip(art.frosted.rgb[from..].chunks_exact(3))
            .map(|(clear, frosted)| {
                contrast_with_white([0, 1, 2].map(|c| {
                    let (a, b) = (f32::from(clear[c]), f32::from(frosted[c]));
                    let mixed = (a * (1.0 - frost) + b * frost).round();
                    (mixed * (1.0 - full)).round() / 255.0
                }))
            })
            .fold(f32::MAX, f32::min)
    }

    #[test]
    fn white_text_is_readable_clear_frosted_and_in_between() {
        for (name, picture) in samples() {
            for size in [GRID, HERO] {
                let art = render(&picture, size).unwrap();
                // Two lines of text, one line, and the three-line hint.
                for text_top in [0.3, 0.58, 0.62, 0.75] {
                    for step in 0..=10 {
                        let frost = step as f32 / 10.0;
                        let contrast = lowest_contrast(&art, text_top, frost);
                        assert!(
                            contrast >= MIN_CONTRAST,
                            "{name}: {contrast} from {text_top} at {frost}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_shade_is_as_light_as_the_contrast_allows() {
        let white = render(&image(640, 400, |_, _| [255; 3]), GRID).unwrap();
        let alpha = white.shade.alpha_below(0.6);
        assert!((0.52..0.56).contains(&alpha), "{alpha}");
        // A dark forest needs none at all.
        let forest = image(640, 400, |x, y| {
            let [r, g, b] = noise(x, y);
            [r / 4 + 10, g / 3 + 15, b / 6]
        });
        let forest = render(&forest, GRID).unwrap();
        assert_eq!(forest.shade.alpha_below(0.6), 0.0);
        // What is bright above the text does not count.
        let above = image(640, 400, |_, y| [if y < 200 { 255 } else { 20 }; 3]);
        let above = render(&above, GRID).unwrap();
        assert!(above.shade.alpha_below(0.65) < 0.01);
        assert!(above.shade.alpha_below(0.3) > 0.5);
    }

    #[test]
    fn the_shade_is_clear_above_and_full_where_the_text_starts() {
        let (top, full) = (0.6, 0.54);
        assert_eq!(shade_alpha(0.0, top, full), 0.0);
        assert_eq!(shade_alpha(0.2, top, full), 0.0);
        assert_eq!(shade_alpha(top, top, full), full);
        assert_eq!(shade_alpha(1.0, top, full), full);
        let mut last = 0.0;
        for step in 0..=100 {
            let alpha = shade_alpha(step as f32 / 100.0, top, full);
            assert!(alpha >= last && alpha <= full);
            last = alpha;
        }
        // Text over the whole tile: the shade covers all of it.
        assert_eq!(shade_alpha(0.0, 0.0, full), full);
    }

    #[test]
    fn the_crop_is_centred() {
        // Wider than the tile: the sides go.
        let (x, y, w, h) = cover((1000, 100), (200, 100));
        assert_eq!((x, y, w, h), (400.0, 0.0, 200.0, 100.0));
        // Taller: top and bottom go.
        let (x, y, w, h) = cover((100, 1000), (200, 100));
        assert_eq!((x, y, w, h), (0.0, 475.0, 100.0, 50.0));
        let art = render(
            &image(1000, 100, |x, _| match x {
                0..400 => [255, 0, 0],
                400..600 => [0, 100, 0],
                _ => [0, 0, 255],
            }),
            (200, 100),
        )
        .unwrap();
        assert_eq!((art.clear.width, art.clear.height), (400, 200));
        for x in [4, 200, 395] {
            assert_eq!(at(&art.clear, x, 100), [0, 100, 0], "{x}");
        }
    }

    #[test]
    fn pictures_of_any_size_and_shape_fill_the_tile() {
        for (w, h) in [(1, 1), (3, 200), (214, 130), (640, 20), (640, 640)] {
            for size in [GRID, HERO] {
                let art = render(&image(w, h, |_, _| [80, 120, 200]), size).unwrap();
                for (image, colour) in
                    [(&art.clear, [80, 120, 200]), (&art.frosted, [76, 114, 190])]
                {
                    assert_eq!((image.width, image.height), (size.0 * 2, size.1 * 2));
                    assert!(image.rgb.chunks_exact(3).all(|p| p == colour), "{w}x{h}");
                }
            }
        }
    }

    #[test]
    fn unusable_images_are_refused() {
        let bad = |width, height, len| Pixels {
            width,
            height,
            rgb: vec![0; len],
        };
        assert!(render(&bad(0, 0, 0), GRID).is_none());
        assert!(render(&bad(10, 10, 299), GRID).is_none());
        assert!(render(&bad(usize::MAX, 2, 6), GRID).is_none());
        assert!(render(&bad(2, 2, 12), (0, 10)).is_none());
    }

    #[test]
    fn frost_hides_detail_but_keeps_shapes() {
        // Fine checks blend to a grey; a wide trunk stays visible.
        let picture = image(640, 400, |x, y| {
            if (250..390).contains(&x) {
                [220, 180, 140]
            } else {
                [if (x / 4 + y / 4) & 1 == 0 { 120 } else { 0 }; 3]
            }
        });
        let art = render(&picture, GRID).unwrap();
        let row = art.clear.height / 2;
        let spread = |image: &Pixels, from: usize, to: usize| {
            let values: Vec<u8> = (from..to).map(|x| at(image, x, row)[0]).collect();
            values.iter().max().unwrap() - values.iter().min().unwrap()
        };
        assert!(spread(&art.clear, 20, 100) > 60);
        assert!(spread(&art.frosted, 20, 100) < 12);
        let trunk = at(&art.frosted, art.frosted.width / 2, row)[0];
        assert!(trunk > at(&art.frosted, 60, row)[0] + 80);
    }

    #[test]
    fn a_damaged_jpeg_is_not_an_error() {
        let broken = Picture::new(vec![0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]).unwrap();
        assert!(decode(&broken).is_none());
        assert!(prepare(&broken, GRID).is_none());
    }
}
