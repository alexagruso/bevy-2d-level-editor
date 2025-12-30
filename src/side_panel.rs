use std::collections::HashMap;

use bevy::prelude::*;
use bevy_egui::egui::Color32;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

use crate::image_button::ImageButton;
use crate::rectangle_tool::RectangleSettings;

const LAYER_BUTTON_NAME: &str = "layer";
const WORLD_BUTTON_NAME: &str = "world";
const SETTINGS_BUTTON_NAME: &str = "settings";

const MAIN_PANEL_ID: &str = "main_panel";

const SIDE_PANEL_FILL_COLOR: Color32 = Color32::from_rgb(32, 32, 32);

#[derive(Default, Copy, Clone, PartialEq, Eq)]
enum TabMode {
    Layer,
    World,
    #[default]
    Settings,
}

fn layer_tab_ui(ui: &mut egui::Ui) {
    ui.label("Layer");
}

fn world_tab_ui(ui: &mut egui::Ui) {
    ui.group(|ui| {
        ui.label("World");
    });
}

fn settings_tab_ui(ui: &mut egui::Ui, rect_settings: &mut RectangleSettings) {
    ui.group(|ui| {
        ui.label("Settings");
        ui.separator();
        ui.add(rect_settings);
    });
}

impl TabMode {
    fn show(&self, ui: &mut egui::Ui, rect_settings: &mut RectangleSettings) {
        match self {
            TabMode::Layer => layer_tab_ui(ui),
            TabMode::World => world_tab_ui(ui),
            TabMode::Settings => settings_tab_ui(ui, rect_settings),
        };
    }
}

#[derive(Resource, Default)]
pub struct SidePanelState {
    pub mode: TabMode,
    pub id: Option<egui::Id>,
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct ImageButtons {
    buttons: HashMap<&'static str, ImageButton>,
}

pub struct SidePanelPlugin;

impl Plugin for SidePanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ImageButtons>()
            .init_resource::<SidePanelState>()
            .add_systems(Startup, setup_image_buttons)
            .add_systems(EguiPrimaryContextPass, ui_system);
    }
}

fn setup_image_buttons(
    mut contexts: EguiContexts,
    mut button_textures: ResMut<ImageButtons>,
) -> Result {
    let context = contexts.ctx_mut()?;

    for name in [LAYER_BUTTON_NAME, WORLD_BUTTON_NAME, SETTINGS_BUTTON_NAME] {
        button_textures.insert(
            name,
            ImageButton::new(0.6 * egui::Vec2::new(48.0, 64.0), name, context),
        );
    }

    Ok(())
}

fn ui_system(
    image_buttons: ResMut<ImageButtons>,
    mut contexts: EguiContexts,
    mut side_panel: ResMut<SidePanelState>,
    mut rect_settings: ResMut<RectangleSettings>,
) -> Result {
    let context = contexts.ctx_mut()?;

    let id = egui::SidePanel::left(MAIN_PANEL_ID)
        .frame(egui::Frame::default().fill(SIDE_PANEL_FILL_COLOR))
        .resizable(true)
        .show(context, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add(image_buttons.get(LAYER_BUTTON_NAME).unwrap())
                    .clicked()
                {
                    side_panel.mode = TabMode::Layer;
                };

                if ui
                    .add(image_buttons.get(WORLD_BUTTON_NAME).unwrap())
                    .clicked()
                {
                    side_panel.mode = TabMode::World;
                };

                if ui
                    .add(image_buttons.get(SETTINGS_BUTTON_NAME).unwrap())
                    .clicked()
                {
                    side_panel.mode = TabMode::Settings;
                };
            });

            side_panel.mode.show(ui, &mut rect_settings);
            ui.allocate_rect(ui.available_rect_before_wrap(), egui::Sense::HOVER);
        })
        .response
        .id;

    side_panel.id = Some(id);

    Ok(())
}
