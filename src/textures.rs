use asefile::AsepriteFile;
use bevy_egui::egui::{self};

pub fn from_aseprite_tag(
    file: &AsepriteFile,
    tag_name: &str,
    texture_name: &str,
    context: &egui::Context,
) -> egui::TextureHandle {
    let tag = file
        .tag_by_name(tag_name)
        .expect(&format!("Tag '{tag_name}' not found"));

    let frame_index = tag.from_frame();
    let frame = file.frame(frame_index);
    let image = frame.image();

    let size = [image.width() as _, image.height() as _];
    let pixels = image.as_raw();

    context.load_texture(
        texture_name,
        egui::ColorImage::from_rgba_unmultiplied(size, pixels),
        egui::TextureOptions::LINEAR,
    )
}
