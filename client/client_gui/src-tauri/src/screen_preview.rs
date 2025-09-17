use std::fs::File;
use std::io::Write;
use crate::vp8_encoder::{Vp8Encoder};
use image::{ExtendedColorType, ImageBuffer, Rgba};
use image::imageops::{resize, FilterType};
use base64::{engine::general_purpose, Engine as _};
use image::codecs::png::PngEncoder;
use image::{ColorType, ImageEncoder};
use scrap::{Capturer, Display};

#[tauri::command]
pub fn get_screen_count() -> Result<usize, String> {
    Display::all()
        .map(|d| d.len())
        .map_err(|e| format!("Failed to enumerate displays: {}", e))
}

#[tauri::command]
pub fn get_available_screen(id: usize) -> Result<String, String> {

    let displays = Display::all().map_err(|e| format!("Failed to enumerate displays: {}", e))?;
    let display = displays
        .into_iter()
        .nth(id)
        .ok_or_else(|| format!("No display with id {}", id))?;
    let mut capturer = Capturer::new(display)
        .map_err(|e| format!("Failed to create capturer for display {}: {}", id, e))?;

    let width = capturer.width();
    let height = capturer.height();

    // Wait for a frame
    let frame = loop {
        match capturer.frame() {
            Ok(buffer) => break buffer,
            Err(_) => continue,
        }
    };

    // Build RGBA image
    let img_buffer = ImageBuffer::<Rgba<u8>, _>::from_fn(width as u32, height as u32, |x, y| {
        let i = (y * width as u32 + x) as usize * 4;
        let b = frame[i];
        let g = frame[i + 1];
        let r = frame[i + 2];
        Rgba([r, g, b, 255])
    });

    // Resize for faster preview
    let resized = resize(&img_buffer, 320, 180, FilterType::Triangle);

    // Encode resized frame into PNG
    let mut png_bytes = Vec::new();
    PngEncoder::new(&mut png_bytes)
        .write_image(
            resized.as_raw(),
            resized.width(),
            resized.height(),
            ExtendedColorType::from(image::ColorType::Rgba8),
        )
        .map_err(|e| format!("PNG encoding error: {}", e))?;

    // Base64 encode the PNG bytes
    let base64_image = general_purpose::STANDARD.encode(&png_bytes);
    Ok(format!("data:image/png;base64,{}", base64_image))
}
