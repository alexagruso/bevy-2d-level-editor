use std::{collections::HashMap, path::Path};

use bevy::prelude::*;
use bevy_egui::egui::{self, Color32};

use crate::textures::from_aseprite_tag;

const BASE_TEXTURE_PATH: &str = "assets/textures";
const IMAGE_BUTTON_TEXTURE_PATH: &str = "buttons";

pub struct ImageButton {
    size: egui::Vec2,
    default: egui::TextureHandle,
    hovered: egui::TextureHandle,
}

impl ImageButton {
    pub fn new(size: egui::Vec2, name: &'static str, context: &egui::Context) -> Self {
        let path = &Path::new(BASE_TEXTURE_PATH)
            .join(IMAGE_BUTTON_TEXTURE_PATH)
            .join(&format!("{name}.aseprite"));
        let file =
            asefile::AsepriteFile::read_file(path).expect(&format!("File {path:?} not found"));

        let default =
            from_aseprite_tag(&file, "default", &format!("{name}_button_default"), context);
        let hovered =
            from_aseprite_tag(&file, "hovered", &format!("{name}_button_hovered"), context);

        Self {
            size,
            default,
            hovered,
        }
    }
}

impl egui::Widget for &ImageButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(self.size, egui::Sense::click());

        let texture = if response.hovered() {
            &self.hovered
        } else {
            &self.default
        };

        ui.painter().image(
            texture.id(),
            rect,
            egui::Rect {
                min: egui::Pos2::ZERO,
                max: egui::Pos2 { x: 1.0, y: 1.0 },
            },
            Color32::WHITE,
        );

        response
    }
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct ImageButtons {
    buttons: HashMap<&'static str, ImageButton>,
}
