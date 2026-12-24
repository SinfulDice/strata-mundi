use crate::texture::{MAX_IMAGES, Rgba, RgbaImage};
use std::io::Cursor;
use std::path::Path;

/// Texture sizes accepted from packs and resource packs.
pub const ACCEPTED_SIZES: [u32; 3] = [16, 32, 64];

/// Reads a square 16, 32 or 64 px PNG as RGBA, or a vertical strip of such squares
/// (animation frames, top to bottom).
pub fn read_texture_png(path: &Path) -> Result<RgbaImage, String> {
    read_png(path, |(width, height)| {
        let frames = height / width.max(1);
        if ACCEPTED_SIZES.contains(&width)
            && height.is_multiple_of(width)
            && (1..=MAX_IMAGES).contains(&frames)
        {
            return Ok(());
        }
        Err(format!(
            "texture is {width}×{height} px; expected 16×16, 32×32 or 64×64, or a vertical \
             strip of {MAX_IMAGES} such squares at most"
        ))
    })
}

/// Reads a PNG as RGBA. `check` judges the size it claims before any memory is taken for
/// its pixels.
pub fn read_png(
    path: &Path,
    check: impl FnOnce((u32, u32)) -> Result<(), String>,
) -> Result<RgbaImage, String> {
    let bytes = crate::vfs::read(path).map_err(|e| e.to_string())?;
    check(png_size(&bytes)?)?;
    decode_png(&bytes)
}

/// The size a PNG claims, read from its header alone.
pub fn png_size(bytes: &[u8]) -> Result<(u32, u32), String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    let header = decoder.read_header_info().map_err(|e| e.to_string())?;
    Ok((header.width, header.height))
}

/// The pixels as RGBA; judge `png_size` first, they take that much memory.
pub fn decode_png(bytes: &[u8]) -> Result<RgbaImage, String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| "image too large".to_string())?;
    let mut buffer = vec![0; size];
    let info = reader.next_frame(&mut buffer).map_err(|e| e.to_string())?;
    let channels = info.color_type.samples();
    let pixels = buffer[..info.buffer_size()]
        .chunks(info.line_size)
        .flat_map(|line| line[..info.width as usize * channels].chunks(channels))
        .flat_map(|p| to_rgba(p).0)
        .collect();
    RgbaImage::from_bytes(info.width, info.height, pixels)
        .ok_or_else(|| "unexpected pixel data size".to_string())
}

fn to_rgba(pixel: &[u8]) -> Rgba {
    match *pixel {
        [r, g, b, a] => Rgba([r, g, b, a]),
        [r, g, b] => Rgba([r, g, b, 255]),
        [l, a] => Rgba([l, l, l, a]),
        [l] => Rgba([l, l, l, 255]),
        _ => Rgba([255, 0, 255, 255]),
    }
}

/// Magenta and black checkerboard shown wherever a texture is missing or broken.
pub fn missing_texture(size: u32) -> RgbaImage {
    let mut image = RgbaImage::new(size, size, Rgba([0, 0, 0, 255]));
    let half = size / 2;
    for y in 0..size {
        for x in 0..size {
            if (x < half) == (y < half) {
                image.set(x, y, Rgba([255, 0, 255, 255]));
            }
        }
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The signature and header of a picture this large, without its pixels.
    fn header(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        drop(encoder.write_header().unwrap());
        bytes
    }

    #[test]
    fn a_huge_picture_is_refused_before_it_takes_memory() {
        let path = std::env::temp_dir().join(format!("strata-huge-{}.png", std::process::id()));
        std::fs::write(&path, header(60_000, 60_000)).unwrap();
        let texture = read_texture_png(&path).unwrap_err();
        let skin = read_png(&path, crate::texture::check_size).unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert!(texture.contains("60000×60000"), "{texture}");
        assert!(skin.contains("60000×60000"), "{skin}");
    }
}
