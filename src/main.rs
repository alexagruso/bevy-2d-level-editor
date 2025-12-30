mod image_button;
mod rectangle_tool;
mod side_panel;
mod textures;

use bevy::{
    camera::{CameraOutputMode, visibility::RenderLayers},
    log::LogPlugin,
    prelude::*,
    render::render_resource::BlendState,
};
use bevy_egui::{
    EguiContexts, EguiGlobalSettings, EguiPlugin, EguiStartupSet, PrimaryEguiContext, egui,
};

use crate::{rectangle_tool::RectangleToolPlugin, side_panel::SidePanelPlugin};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.25, 0.25, 0.25)))
        .add_plugins(DefaultPlugins.build().disable::<LogPlugin>())
        .add_plugins(EguiPlugin::default())
        .add_plugins(SidePanelPlugin)
        .add_plugins(RectangleToolPlugin)
        // We need to initialize the camera on `PreStartup` so that the `EguiContexts` system
        // parameter is available during startup systems.
        .add_systems(
            PreStartup,
            setup_camera.before(EguiStartupSet::InitContexts),
        )
        .add_systems(Startup, setup_egui_styles)
        .add_systems(Update, exit_on_esc)
        .run();
}

fn setup_camera(mut commands: Commands, mut egui_global_settings: ResMut<EguiGlobalSettings>) {
    egui_global_settings.auto_create_primary_context = false;

    // Bevy camera
    commands.spawn(Camera2d);

    // Egui camera
    commands.spawn((
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 1,
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
    ));
}

fn setup_egui_styles(mut contexts: EguiContexts) -> Result {
    let context = contexts.ctx_mut()?;
    context.style_mut(|style| {
        style.spacing.item_spacing = egui::Vec2::ZERO;
    });

    Ok(())
}

fn exit_on_esc(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut app_exit_messages: MessageWriter<AppExit>,
) {
    if keyboard_input.just_pressed(KeyCode::Escape) {
        app_exit_messages.write(AppExit::Success);
    }
}
