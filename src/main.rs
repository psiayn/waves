//! A simple 3D scene with light shining over a cube sitting on a plane.

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, camera_controller)
        .run();
}

/// set up a simple 3D scene
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // circular base
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(4.0))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    ));
    // cube
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0.0, 0.5, 0.0),
    ));
    // light
    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));
    // camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// Control the camera with keyboard input
fn camera_controller(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Camera3d>>,
    time: Res<Time>,
) {
    let Ok(mut transform) = query.single_mut() else {
        return;
    };

    let speed = 5.0;
    let rotation_speed = 2.0;
    let delta_time = time.delta_secs();

    // Movement
    let mut direction = Vec3::ZERO;

    if keyboard_input.pressed(KeyCode::KeyW) {
        direction += transform.forward() * 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        direction -= transform.forward() * 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        direction -= transform.right() * 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        direction += transform.right() * 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyQ) {
        direction -= transform.up() * 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyE) {
        direction += transform.up() * 1.0;
    }

    // Normalize direction to prevent faster diagonal movement
    if direction.length() > 0.0 {
        direction = direction.normalize();
        transform.translation += direction * speed * delta_time;
    }

    // Rotation
    let mut rotation = 0.0;
    if keyboard_input.pressed(KeyCode::ArrowLeft) {
        rotation += rotation_speed * delta_time;
    }
    if keyboard_input.pressed(KeyCode::ArrowRight) {
        rotation -= rotation_speed * delta_time;
    }

    if rotation != 0.0 {
        transform.rotate_y(rotation);
    }
}
