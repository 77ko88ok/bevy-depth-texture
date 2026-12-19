use bevy_depth_texture::*;

fn spawn_depth_only_camera(commands: &mut Commands) {

    commands.spawn(
        (
            Camera3d::default(),
            
            Transform::from_xyz(-4.0, -5.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),

            Camera {
                order: -1,
                ..camera::default()
            },
            
            RenderTarget::None {
                size: UVec2::splat(DEPTH_TEXTURE_SIZE),
            },

            Msaa::Off,

            DepthPrepass,
        )
    );

}


fn spawn_main_camera(commands: &mut Commands) {

    commands.spawn(
        (
            Camera3d::default(),
            Transform::from_xzy(5.0, 2.0, 30.0).looking_at(vec3(5.0, 2.0, 0.0), Vec3::Y),
            Msaa::Off,
        )
    );
}

fn spawn_instructions(commands: &mut Commands) {

    commands.spawn(
        {
            Text::new("Use WASD to move the secondary camera"),
            Node {
                position_type: PositionType::Absolute,
                top: px(12.0),
                left: px(12.0),
                ..Node::default()
            },
        }
    );
}

fn draw_camera_gizmo