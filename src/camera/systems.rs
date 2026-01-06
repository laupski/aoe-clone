//! Camera systems for panning and zooming

use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

/// Marker component for the main game camera
#[derive(Component)]
pub struct MainCamera;

/// Camera movement speed in pixels per second
const CAMERA_SPEED: f32 = 500.0;

/// Zoom speed multiplier
const ZOOM_SPEED: f32 = 0.1;

/// Minimum zoom level (zoomed in)
const MIN_ZOOM: f32 = 0.5;

/// Maximum zoom level (zoomed out)
const MAX_ZOOM: f32 = 3.0;

/// Spawns the main 2D camera
pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, MainCamera, Transform::from_xyz(0.0, 0.0, 1000.0)));

    info!("Camera spawned");
}

/// Handles camera panning with WASD or arrow keys
pub fn camera_pan(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &OrthographicProjection), With<MainCamera>>,
) {
    let Ok((mut transform, projection)) = query.get_single_mut() else {
        return;
    };

    let mut direction = Vec2::ZERO;

    // WASD controls
    if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
        direction.y += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
        direction.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }

    // Normalize to prevent faster diagonal movement
    if direction != Vec2::ZERO {
        direction = direction.normalize();
    }

    // Scale speed by zoom level (move faster when zoomed out)
    let speed = CAMERA_SPEED * projection.scale * time.delta_secs();

    transform.translation.x += direction.x * speed;
    transform.translation.y += direction.y * speed;
}

/// Handles camera zoom with mouse scroll wheel
pub fn camera_zoom(
    mut scroll_events: EventReader<MouseWheel>,
    mut query: Query<&mut OrthographicProjection, With<MainCamera>>,
) {
    let Ok(mut projection) = query.get_single_mut() else {
        return;
    };

    for event in scroll_events.read() {
        // Scroll up = zoom in (smaller scale), scroll down = zoom out (larger scale)
        let zoom_delta = -event.y * ZOOM_SPEED;
        projection.scale = (projection.scale + zoom_delta).clamp(MIN_ZOOM, MAX_ZOOM);
    }
}
