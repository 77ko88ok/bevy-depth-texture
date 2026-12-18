use bevy_depth_texture::*;

#[derive(Component)]
pub struct RotatingCube;

fn rotate_cube(mut cubes: Query<&mut Transform, With<RotatingCube>>, time: Res<Time>) {

    for mut transform in &mut cubes {

        transform.rotate_x(1.5 * time.delta_secs());
        transform.rotate_y(1.1 * time.delta_secs());
        transform.rotate_z(-1.3* time.delta_secs());

    }
}

fn spawn_rotating_cube (

    commands: &mut Commands,

)