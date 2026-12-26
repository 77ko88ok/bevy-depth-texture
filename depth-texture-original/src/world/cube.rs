use depth_texture_original::*;

#[derive(Component)]
pub struct RotatingCube;

pub fn rotate_cube(mut cubes: Query<&mut Transform, With<RotatingCube>>, time: Res<Time>) {

    for mut transform in &mut cubes {

        transform.rotate_x(1.5 * time.delta_secs());
        transform.rotate_y(1.1 * time.delta_secs());
        transform.rotate_z(-1.3* time.delta_secs());

    }
}

pub fn spawn_rotating_cube (

    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    standard_materials: &mut Assets<StandardMaterial>,

) {

    let cube_handle = meshes.add(Cuboid::new(3.0, 3.0, 3.0));

    let rotating_cube_material_handle = standard_materials.add(StandardMaterial {

        base_color: Color::WHITE,
        unlit: false,
        ..default()

    });

    commands.spawn(
        (
            Mesh3d(cube_handle.clone()),
            MeshMaterial3d(rotating_cube_material_handle),
            Transform::IDENTITY,
            RotatingCube,
        )
    );

}