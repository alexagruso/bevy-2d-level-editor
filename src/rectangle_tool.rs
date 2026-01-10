// TODO: rename everything to fit the general shape tool

use bevy::{prelude::*, window::PrimaryWindow};
use bevy_egui::{
    EguiContexts,
    egui::{self},
};

use crate::{
    WorldCamera,
    image_button::{ImageButton, ImageButtons},
};

pub const SHAPE_TOOL_RECTANGLE_BUTTON: &str = "rectangle";
pub const SHAPE_TOOL_ELLIPSE_BUTTON: &str = "ellipse";

#[allow(unused)]
pub fn bevy_color_to_egui(color: Color) -> egui::Color32 {
    let color = color.to_srgba().to_u8_array();
    egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3])
}

pub fn egui_color_to_bevy(color: egui::Color32) -> Color {
    let color = color.to_normalized_gamma_f32();
    Color::srgba(color[0], color[1], color[2], color[3])
}

#[derive(Component)]
struct DrawnShape;

#[derive(Component)]
struct PreviewShape;

#[derive(Default, Clone, Copy)]
pub enum ShapeType {
    #[default]
    Rectangle,
    Ellipse,
}

impl ShapeType {
    fn mesh2d(self, size: Vec2, meshes: &mut ResMut<Assets<Mesh>>) -> Mesh2d {
        let mesh = match self {
            Self::Rectangle => meshes.add(Rectangle::new(size.x, size.y)),
            Self::Ellipse => meshes.add(Ellipse::new(size.x / 2.0, size.y / 2.0)),
        };

        Mesh2d(mesh)
    }
}

#[derive(Resource)]
pub struct ShapeSettings {
    /// Using [`egui::Color32`] makes implementing the color picker ui easier.
    pub color: egui::Color32,
    pub shape_type: ShapeType,
}

impl Default for ShapeSettings {
    fn default() -> Self {
        Self {
            // Darkish red
            color: egui::Color32::from_rgb(128, 32, 32),
            shape_type: ShapeType::default(),
        }
    }
}

// TODO: extract this into a general drag state resource
#[derive(Resource, Default)]
struct ShapeDragState {
    /// The world-space position where the drag started.
    start_position: Option<Vec2>,
    /// The last known valid cursor position in world-space.
    /// This is maintained even when the cursor leaves the window.
    last_valid_cursor_position: Option<Vec2>,
}

pub struct ShapeToolPlugin;

impl Plugin for ShapeToolPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShapeDragState>()
            .init_resource::<ShapeSettings>()
            .add_systems(Startup, load_shape_tool_button_textures)
            .add_systems(Update, handle_shape_drawing);
    }
}

fn load_shape_tool_button_textures(
    mut contexts: EguiContexts,
    mut image_buttons: ResMut<ImageButtons>,
) -> Result {
    let context = contexts.ctx_mut()?;

    for name in [SHAPE_TOOL_RECTANGLE_BUTTON, SHAPE_TOOL_ELLIPSE_BUTTON] {
        image_buttons.insert(
            name,
            ImageButton::new(egui::Vec2::new(32.0, 32.0), name, context),
        );
    }

    Ok(())
}

/// Converts a screen-space cursor position to world-space using the given camera.
fn cursor_to_world(
    cursor_position: Vec2,
    camera: &Camera,
    camera_transform: &GlobalTransform,
) -> Option<Vec2> {
    camera
        .viewport_to_world_2d(camera_transform, cursor_position)
        .ok()
}

/// Handles creating new shapes.
fn handle_shape_drawing(
    mouse_button: Res<ButtonInput<MouseButton>>,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<WorldCamera>>,
    shape_tool_settings: Res<ShapeSettings>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut shape_drag_state: ResMut<ShapeDragState>,
    mut preview_shape: Query<(Entity, &mut Transform), With<PreviewShape>>,
    mut contexts: EguiContexts,
) -> Result {
    let window = window.single()?;
    let (camera, camera_transform) = camera.single()?;

    let egui_wants_pointer = contexts
        .ctx_mut()
        .is_ok_and(|ctx| ctx.wants_pointer_input());

    let cursor_screen_position = window.cursor_position();
    let current_world_position = cursor_screen_position
        .and_then(|position| cursor_to_world(position, camera, camera_transform));

    if current_world_position.is_some() {
        shape_drag_state.last_valid_cursor_position = current_world_position
    }

    let effective_cursor_position =
        current_world_position.or(shape_drag_state.last_valid_cursor_position);
    let settings_color = egui_color_to_bevy(shape_tool_settings.color);

    // Delete the preview, replace with a full shape, and exit
    if mouse_button.just_released(MouseButton::Left) {
        if let Ok((preview_entity, _)) = preview_shape.single() {
            commands.entity(preview_entity).despawn();
        }

        if let (Some(start_position), Some(end_position)) = (
            shape_drag_state.start_position.take(),
            effective_cursor_position,
        ) {
            let size = end_position - start_position;
            let center = start_position + size / 2.0;

            if size.x.abs() > 0.1 || size.y.abs() > 0.1 {
                commands.spawn((
                    DrawnShape,
                    shape_tool_settings.shape_type.mesh2d(size, &mut meshes),
                    MeshMaterial2d(materials.add(ColorMaterial::from_color(settings_color))),
                    Transform::from_translation(center.extend(0.0)),
                ));
            }
        }

        return Ok(());
    }

    // Create a new preview and exit
    if mouse_button.just_pressed(MouseButton::Left) && !egui_wants_pointer {
        let Some(cursor_position) = current_world_position else {
            return Ok(());
        };

        shape_drag_state.start_position = Some(cursor_position);

        commands.spawn((
            PreviewShape,
            shape_tool_settings
                .shape_type
                .mesh2d(Vec2::ONE, &mut meshes),
            MeshMaterial2d(materials.add(ColorMaterial::from_color(settings_color))),
            Transform::from_translation(cursor_position.extend(0.0)),
        ));

        return Ok(());
    }

    // Mouse is being held, resize preview according to current drag state
    if let (Some(start_position), Some(cursor_position)) =
        (shape_drag_state.start_position, effective_cursor_position)
    {
        let (_, mut transform) = preview_shape.single_mut()?;

        let size = cursor_position - start_position;
        let center = start_position + size / 2.0;

        transform.translation = center.extend(0.0);
        transform.scale = size.extend(1.0);
    }

    Ok(())
}
