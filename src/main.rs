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

use crate::{rectangle_tool::ShapeToolPlugin, side_panel::SidePanelPlugin};

const MOVEMENT_SPEED: f32 = 250.0;

/// A component for applying a translation offset to an entity
// TODO: implement appropriate systems for this component
#[derive(Component, Default)]
#[allow(unused)]
pub struct TranslationOffset {
    offset: Vec2,
    previous_translation: Vec2,
}

fn main() {
    #[cfg(debug_assertions)]
    unsafe {
        backtrace_on_stack_overflow::enable();
    }

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.25, 0.25, 0.25)))
        .add_plugins(DefaultPlugins.build().disable::<LogPlugin>())
        .add_plugins(EguiPlugin::default())
        .add_plugins(SidePanelPlugin)
        .add_plugins(ShapeToolPlugin)
        // We need to initialize the camera on `PreStartup` so that the `EguiContexts` system
        // parameter is available during startup systems.
        .add_systems(
            PreStartup,
            setup_camera.before(EguiStartupSet::InitContexts),
        )
        .add_systems(Startup, setup_egui_styles)
        .add_systems(Update, move_entity::<WorldCamera>)
        .add_systems(Update, exit_on_esc)
        .run();
}

/// Marker component for the main world camera
#[derive(Component)]
pub struct WorldCamera;

/// Marker component for the egui camera
#[derive(Component)]
pub struct EguiCamera;

fn setup_camera(mut commands: Commands, mut egui_global_settings: ResMut<EguiGlobalSettings>) {
    egui_global_settings.auto_create_primary_context = false;

    // World camera
    commands.spawn((Camera2d, WorldCamera));

    // Egui camera
    commands.spawn((
        EguiCamera,
        PrimaryEguiContext,
        Camera2d,
        // This ensures only egui stuff is rendered with this camera
        RenderLayers::none(),
        Camera {
            // We always want the UI to appear over the world
            order: 1,
            // TODO: figure out what this stuff does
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

fn exit_on_esc(keyboard: Res<ButtonInput<KeyCode>>, mut app_exit_messages: MessageWriter<AppExit>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        app_exit_messages.write(AppExit::Success);
    }
}

fn move_entity<T: Component>(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Fixed>>,
    mut entities: Query<&mut Transform, With<T>>,
) -> Result {
    let mut velocity = Vec2::ZERO;
    if keyboard.pressed(KeyCode::KeyA) {
        velocity.x -= MOVEMENT_SPEED;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        velocity.x += MOVEMENT_SPEED;
    }
    if keyboard.pressed(KeyCode::KeyW) {
        velocity.y += MOVEMENT_SPEED;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        velocity.y -= MOVEMENT_SPEED;
    }

    for mut transform in &mut entities {
        transform.translation += velocity.extend(0.0) * time.delta_secs();
    }

    Ok(())
}
