//! Mipmaps for a single-channel image, made on the CPU.
//!
//! The text is drawn into a render target, which has no mipmaps. Without
//! them, small text on a card in the grid would shimmer as the card moves.

/// Appends the smaller mip levels to `pixels` (one byte per pixel, rows of
/// `width`), halving each side until it reaches 1. Returns the number of
/// levels, the full-size one included.
pub fn add_mip_levels(pixels: &mut Vec<u8>, width: u32, height: u32) -> u32 {
    let (mut w, mut h) = (width as usize, height as usize);
    let mut start = 0;
    let mut levels = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let level_start = pixels.len();
        pixels.reserve(nw * nh);
        for y in 0..nh {
            // An odd last row or column is folded into its neighbour.
            let (y0, y1) = (2 * y, (2 * y + 1).min(h - 1));
            for x in 0..nw {
                let (x0, x1) = (2 * x, (2 * x + 1).min(w - 1));
                let at = |x: usize, y: usize| pixels[start + y * w + x] as u32;
                let sum = at(x0, y0) + at(x1, y0) + at(x0, y1) + at(x1, y1);
                pixels.push(((sum + 2) / 4) as u8);
            }
        }
        start = level_start;
        (w, h) = (nw, nh);
        levels += 1;
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_down_to_one_pixel() {
        let mut pixels = vec![0; 10 * 4];
        let levels = add_mip_levels(&mut pixels, 10, 4);
        // 10×4, 5×2, 2×1, 1×1.
        assert_eq!(levels, 4);
        assert_eq!(pixels.len(), 40 + 10 + 2 + 1);
    }

    #[test]
    fn averages_each_block() {
        let mut pixels = vec![
            0, 255, 100, 100, //
            255, 0, 100, 100,
        ];
        add_mip_levels(&mut pixels, 4, 2);
        assert_eq!(&pixels[8..], &[128, 100, 114]);
    }
}
