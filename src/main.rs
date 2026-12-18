use bevy_depth_texture::*;

// debug用
#[cfg(feature = "debug")]
use bevy::log::{
    LogPlugin,
};
#[cfg(feature = "debug")]
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};


// 本コード





#[derive(Clone, Copy, Debug)]
struct SphericalCoordinates {
    radius: f32,
    inclination: f32,
    azimuth: f32,
}

static SHADER_ASSET_PATH: &str = "shaders/show_depth_texture_material_original.wesl";

// テクスチャーのサイズ
const DEPTH_TEXTURE_SIZE: u32 = 256;

// カメラを動かすスピード
const CAMERA_MOVEMENT_SPEED: f32 = 2.0;

fn main() {
    let mut app = App::new();

    // debug用
    #[cfg(feature = "debug")]
    app
    .add_plugins(
        DefaultPlugins.set(
            LogPlugin {
                filter: "wgpu=info, bevy_render=info, bevy_ecs=info".to_string(),
                ..Default::default()
            }
        ),
    )
    .add_plugins(EguiPlugin::default())
    .add_plugins(WorldInspectorPlugin::default());

    #[cfg(not(feature = "debug"))]
    app.add_plugins(DefaultPlugins);

    // 主実装
    app.add_plugins(MaterialPlugin::<ShowDepthTextureMaterial>::default())
        .add_plugins(ExtractResourcePlugin::<DemoDepthTexture>::default())
        .init_resource::<DemoDepthTexture>()
        .add_systems(Startup, setup)
        .add_systems(Update, rotate_cube)
        .add_systems(Update, draw_camera_gizmo)
        .add_systems(Update, move_camera);

    let render_app = app
        .get_sub_app_mut(RenderApp)
        .expect("Render app should be present");

    render_app.add_systems(
        Core3d,
        copy_depth_texture_system
            .after(Core3dSystems::Prepass)
            .before(Core3dSystems::MainPass),
    );

    app.run();
}