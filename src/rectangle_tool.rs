use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, PrimaryEguiContext,
    egui::{self},
};

// TODO: extract this into an enum for multiple shapes
#[derive(Component)]
struct DrawnRectangle;

#[derive(Component)]
struct PreviewShape;

#[derive(Resource)]
pub struct RectangleSettings {
    pub color: Color,
}

impl Default for RectangleSettings {
    fn default() -> Self {
        Self {
            color: Color::srgb(0.2, 0.4, 0.8),
        }
    }
}

impl egui::Widget for &mut RectangleSettings {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        ui.horizontal(|ui| {
            ui.label("Rectangle Color:");
            ui.add_space(20.0);

            let [r, g, b, a] = self.color.to_srgba().to_f32_array();
            let mut color = egui::Color32::from_rgba_unmultiplied(
                (r * 255.0) as u8,
                (g * 255.0) as u8,
                (b * 255.0) as u8,
                (a * 255.0) as u8,
            );

            if ui.color_edit_button_srgba(&mut color).changed() {
                let [r, g, b, a] = color.to_array();
                self.color = Color::srgba(
                    r as f32 / 255.0,
                    g as f32 / 255.0,
                    b as f32 / 255.0,
                    a as f32 / 255.0,
                );
            }
        })
        .response
    }
}

#[derive(Resource, Default)]
struct RectangleDragState {
    start_position: Option<Vec2>,
    cursor_position: Option<Vec2>,
    last_cursor_position: Option<Vec2>,
}

pub struct RectangleToolPlugin;

impl Plugin for RectangleToolPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RectangleDragState>()
            .init_resource::<RectangleSettings>()
            .add_systems(Update, handle_rectangle_drawing);
    }
}

fn handle_rectangle_drawing(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform), With<PrimaryEguiContext>>,
    mut drag_state: ResMut<RectangleDragState>,
    mut contexts: EguiContexts,
    mut preview_shapes: Query<(&mut Transform, Entity), With<PreviewShape>>,
    settings: Res<RectangleSettings>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    if ctx.is_using_pointer() {
        return Ok(());
    }

    let window = windows.single()?;
    let (camera, camera_transform) = cameras.single()?;

    let cursor_position = match window.cursor_position() {
        Some(position) => camera
            // TODO: tighten up this error handling
            .viewport_to_world_2d(camera_transform, position)
            .expect("viewport conversion should never fail"),
        None => {
            drag_state.cursor_position = None;
            match drag_state.last_cursor_position {
                Some(position) => position,
                None => return Ok(()),
            }
        }
    };
    drag_state.cursor_position = Some(cursor_position);
    drag_state.last_cursor_position = Some(cursor_position);

    if mouse_button.just_pressed(MouseButton::Left) {
        drag_state.start_position = Some(cursor_position);

        commands.spawn((
            PreviewShape,
            Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
            MeshMaterial2d(materials.add(ColorMaterial::from_color(settings.color))),
            Transform::from_translation(cursor_position.extend(0.0)),
        ));

        return Ok(());
    }

    let Some(start_position) = drag_state.start_position else {
        return Ok(());
    };
    let size = cursor_position - start_position;
    let center = start_position + size / 2.0;

    let (mut transform, preview_entity) = preview_shapes.single_mut()?;

    if mouse_button.just_released(MouseButton::Left) {
        drag_state.start_position = None;

        commands.entity(preview_entity).despawn();
        commands.spawn((
            DrawnRectangle,
            Mesh2d(meshes.add(Rectangle::new(size.x, size.y))),
            MeshMaterial2d(materials.add(ColorMaterial::from_color(settings.color))),
            Transform::from_translation(center.extend(0.0)),
        ));
    } else {
        transform.translation = center.extend(0.0);
        transform.scale = size.extend(0.0);
    }

    Ok(())
}
