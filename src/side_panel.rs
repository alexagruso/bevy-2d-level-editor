use bevy::prelude::*;
use bevy_egui::egui::{Color32, Stroke, color_picker};
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

use crate::image_button::{ImageButton, ImageButtons};
use crate::rectangle_tool::{
    SHAPE_TOOL_ELLIPSE_BUTTON, SHAPE_TOOL_RECTANGLE_BUTTON, ShapeSettings, ShapeType,
};

const SIDE_PANEL_LAYER_BUTTON: &str = "layer";
const SIDE_PANEL_WORLD_BUTTON: &str = "world";
const SIDE_PANEL_SETTINGS_BUTTON: &str = "settings";
const SIDE_PANEL_PLACEHOLDER_BUTTON: &str = "placeholder";

const MAIN_PANEL_ID: &str = "main_panel";

const SIDE_PANEL_FILL_COLOR: Color32 = Color32::from_rgb(32, 32, 32);

const SIDE_PANEL_STROKE_WIDTH: f32 = 3.0;
const SIDE_PANEL_STROKE_COLOR: Color32 = Color32::from_rgb(48, 48, 48);

#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub enum TabMode {
    Layer,
    World,
    #[default]
    Settings,
}

// TODO: find a better name for this module
mod widgets {}

// TODO: move this to a dedicated file for general custom widgets and place in the above
// placeholder module
pub fn frame(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .outer_margin(egui::Margin::same(3))
        .inner_margin(egui::Margin::same(3))
        .stroke(Stroke::new(
            SIDE_PANEL_STROKE_WIDTH,
            SIDE_PANEL_STROKE_COLOR,
        ))
        .show(ui, add_contents);
}

fn layer_tab_ui(ui: &mut egui::Ui) {
    frame(ui, |ui| {
        ui.label("Layers");
    });
}

fn world_tab_ui(ui: &mut egui::Ui) {
    frame(ui, |ui| {
        ui.label("World");
    });
}

fn settings_tab_ui(
    ui: &mut egui::Ui,
    shape_settings: &mut ShapeSettings,
    image_buttons: &ImageButtons,
) {
    frame(ui, |ui| {
        ui.label("Settings");
        ui.separator();
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Shape Color:");
                ui.add_space(20.0);
                color_picker::color_edit_button_srgba(
                    ui,
                    &mut shape_settings.color,
                    color_picker::Alpha::OnlyBlend,
                );
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("Shape Type:");
                ui.add_space(20.0);

                if ui
                    .add(image_buttons.get(SHAPE_TOOL_RECTANGLE_BUTTON).unwrap())
                    .clicked()
                {
                    shape_settings.shape_type = ShapeType::Rectangle;
                }

                if ui
                    .add(image_buttons.get(SHAPE_TOOL_ELLIPSE_BUTTON).unwrap())
                    .clicked()
                {
                    shape_settings.shape_type = ShapeType::Ellipse;
                }
            });
        });
    });
}

impl TabMode {
    fn show(
        &self,
        ui: &mut egui::Ui,
        shape_settings: &mut ShapeSettings,
        image_buttons: &ImageButtons,
    ) {
        match self {
            TabMode::Layer => layer_tab_ui(ui),
            TabMode::World => world_tab_ui(ui),
            TabMode::Settings => settings_tab_ui(ui, shape_settings, image_buttons),
        };
    }
}

#[derive(Resource, Default)]
pub struct SidePanelState {
    pub mode: TabMode,
    pub width: Option<f32>,
    pub initial_width: Option<f32>,
}

pub struct SidePanelPlugin;

impl Plugin for SidePanelPlugin {
    fn build(&self, app: &mut App) {
        // TODO: move the image buttons resource into a dedicated image button plugin
        app.init_resource::<ImageButtons>()
            .init_resource::<SidePanelState>()
            .add_systems(Startup, load_side_panel_button_textures)
            .add_systems(EguiPrimaryContextPass, side_panel_ui);
    }
}

fn load_side_panel_button_textures(
    mut contexts: EguiContexts,
    mut image_buttons: ResMut<ImageButtons>,
) -> Result {
    let context = contexts.ctx_mut()?;

    for name in [
        SIDE_PANEL_LAYER_BUTTON,
        SIDE_PANEL_WORLD_BUTTON,
        SIDE_PANEL_SETTINGS_BUTTON,
        SIDE_PANEL_PLACEHOLDER_BUTTON,
    ] {
        image_buttons.insert(
            name,
            ImageButton::new(egui::Vec2::new(48.0, 64.0), name, context),
        );
    }

    Ok(())
}

fn side_panel_ui(
    image_buttons: Res<ImageButtons>,
    mut contexts: EguiContexts,
    mut side_panel: ResMut<SidePanelState>,
    mut shape_settings: ResMut<ShapeSettings>,
) -> Result {
    let context = contexts.ctx_mut()?;

    let response = egui::SidePanel::left(MAIN_PANEL_ID)
        .frame(egui::Frame::default().fill(SIDE_PANEL_FILL_COLOR))
        // TODO: figure out how to detect panel resizing
        .resizable(false)
        .show(context, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add(image_buttons.get(SIDE_PANEL_LAYER_BUTTON).unwrap())
                    .clicked()
                {
                    side_panel.mode = TabMode::Layer;
                };

                if ui
                    .add(image_buttons.get(SIDE_PANEL_WORLD_BUTTON).unwrap())
                    .clicked()
                {
                    side_panel.mode = TabMode::World;
                };

                if ui
                    .add(image_buttons.get(SIDE_PANEL_SETTINGS_BUTTON).unwrap())
                    .clicked()
                {
                    side_panel.mode = TabMode::Settings;
                };

                for i in 0..4 {
                    if ui
                        .add(image_buttons.get(SIDE_PANEL_PLACEHOLDER_BUTTON).unwrap())
                        .clicked()
                    {
                        println!("Placeholder {}", i + 1);
                    };
                }
            });

            side_panel
                .mode
                .show(ui, &mut shape_settings, &*image_buttons);
            // ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::HOVER);
        })
        .response;

    side_panel.width = Some(response.rect.width());
    if side_panel.initial_width.is_none() {
        side_panel.initial_width = Some(response.rect.width());
    }

    Ok(())
}
