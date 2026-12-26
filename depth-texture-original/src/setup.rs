use depth_texture_original::*;

use crate::render::{
    ShowDepthTextureMaterial,
    DemoDepthTexture,
    spawn_plane,
};

use crate::world::{
    cube::{
        spawn_rotating_cube,
    },
    camera::{
        spawn_depth_only_camera,
        spawn_main_camera,
        spawn_instructions,
    }
};

pub fn world_setup (

    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut standard_materials: ResMut<Assets<StandardMaterial>>,
    mut show_depth_texture_materials: ResMut<Assets<ShowDepthTextureMaterial>>,
    demo_depth_texture: Res<DemoDepthTexture>,

) {

    spawn_rotating_cube(&mut commands, &mut meshes, &mut standard_materials);

    spawn_plane(
        &mut commands,
        &mut meshes,
        &mut show_depth_texture_materials,
        &demo_depth_texture,
    );

    spawn_light(&mut commands);

    spawn_depth_only_camera(&mut commands);

    spawn_main_camera(&mut commands);

    spawn_instructions(&mut commands);
}

fn spawn_light(commands: &mut Commands) {
    commands.spawn(
        (
            PointLight::default(),
            Transform::from_xyz(5.0, 6.0, 7.0)
        )
    );
}
