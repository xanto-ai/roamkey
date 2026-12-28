use gtk::gdk_pixbuf::{InterpType, Pixbuf};

// Windows 安装包内置 PNG 解码器，SVG 则依赖额外的加载器和缓存。
// 在 resources/icons 下用 rsvg-convert -w 64 -h 64 roamkey-tray.svg -o roamkey-tray.png 更新。
const GLYPH: &[u8] = include_bytes!("../resources/icons/roamkey-tray.png");

/// 仅使用模板的透明度，输出自上而下、预乘透明度的 BGRA 像素。
pub(super) fn render(width: i32, height: i32, light_taskbar: bool) -> Option<Vec<u8>> {
    let template = Pixbuf::from_read(GLYPH)
        .map_err(|e| {
            log::warn!("windows_tray: 无法读取内嵌图标: {e}");
        })
        .ok()?;
    let image = template.scale_simple(width, height, InterpType::Bilinear)?;
    if !image.has_alpha() || image.n_channels() != 4 || image.bits_per_sample() != 8 {
        return None;
    }
    let bytes = image.read_pixel_bytes();
    let row_bytes = width as usize * 4;
    let mut pixels = Vec::with_capacity(row_bytes * height as usize);
    for row in bytes.chunks(image.rowstride() as usize) {
        for pixel in row[..row_bytes].chunks_exact(4) {
            let alpha = pixel[3];
            let ink = if light_taskbar { 0 } else { alpha };
            pixels.extend_from_slice(&[ink, ink, ink, alpha]);
        }
    }
    Some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_glyph_is_visible_on_both_themes() {
        for size in [16, 20, 24, 32, 48, 64] {
            let light = render(size, size, true).unwrap();
            let dark = render(size, size, false).unwrap();
            assert_eq!(light.len(), (size * size * 4) as usize);
            assert_eq!(light.len(), dark.len());
            let mut visible = 0;
            for (black, white) in light.chunks_exact(4).zip(dark.chunks_exact(4)) {
                let alpha = black[3];
                assert_eq!(black, [0, 0, 0, alpha]);
                assert_eq!(white, [alpha; 4]);
                if alpha >= 128 {
                    visible += 1;
                }
            }
            assert!(visible > size * size / 5, "{size}px");
            assert_eq!(light[3], 0);
        }
    }
}
