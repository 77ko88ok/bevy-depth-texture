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

fn draw_camera_gizmo(

    cameras: Query<(&Camera, &GlobalTransform)>,
    mut gizmos: Gizmos

) {

    for (camera, transform) in &cameras {

        // mainカメラを除外
        if camera.order >= 0 {
            continue;
        }

        // プリミティブ形状を描画
        gizmos.primitive_3d(
            &Cone {

                radius: 1.0,
                height: 3.0,

            },

            Isometry3d::new(

                transform.translation(),
                transform.rotation() * Quat::from_rotation_x(FRAC_PI_2)

            ),

            LIME,

        );

    }

    // 課題：->は何になるか？ Gizmos?

}

#[derive(Clone, Copy, Debug)]
struct SphericalCoordinates {
    radius: f32,
    inclination: f32,
    azimuth: f32,
}

impl SphericalCoordinates {

    fn from_cartesian(p: Vec3) -> SphericalCoordinates {

        let radius = p.length() ;

        SphericalCoordinates {

            radius,
            inclination: acos(p.y / radius),
            azimus: atan2(p.z, p.x)

        }

    }

}


fn move_camera(

    mut cameras: Query<&Camera, &mut Transform>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>

) {

    for (camera, mut transform) in &mut cameras { // camerasはmutである必要あるか？

        if comera.order >= 0 {
            continue;
        }

        let mut spherical_coords
            = SphericalCoordinates::from_cartesian(transform.translation);

        let mut changed = false;

        if keyboard.pressed(KeyCode::KeyW) {

            spherical_coords.inclination 
                -= time.delta_secs() * CAMERA_MOVEMENT_SPEED;

            changed = true;

        }

        if keyboard.pressed(KeyCode::KeyS) {

            spherical_coords.inclination 
                += time.delta_secs() * CAMERA_MOVEMENT_SPEED;
            
            changed = true;

        }

        if keyboard.pressed(KeyCode::KeyA) {

            spherical_coords.azimuth
                += time.delta_secs() * CAMERA_MOVEMENT_SPEED;
            
            changed = true;

        }

        if keyboard.pressed(KeyCode::KeyD) {

            spherical_coords.azimuth
                -= time .delta_secs() * CAMERA_MOVEMENT_SPEED;
            
            changed = true;

        }

        if changed {

            spherical_coords.inclination 
                = spherical_coords.inclination.clamp(0.01, PI - 0.01);

            transform.translation = spherical_coords.to_cartesian();

            transform.look_at(Vec3::ZERO, Vec3::Y);

        }

    }

}