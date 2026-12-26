use depth_texture_original::*;

mod setup;
use setup::{
    world_setup,
};

mod render;
use render::{
    DemoDepthTexture,
    ShowDepthTextureMaterial,
    copy_depth_texture_system,
};

mod world;
use world::{
    cube::{
        rotate_cube,
    },
    camera::{
        draw_camera_gizmo,
        move_camera,
    }
};

// debug用
#[cfg(feature = "debug")]
use bevy::log::{
    LogPlugin,
};
// expected one of "off", "error", "warn", "info", "debug", "trace", or a number 0-5
#[cfg(feature = "debug")]
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};


// 本コード

fn main() {
    let mut app = App::new();

    // debug用
    #[cfg(feature = "debug")]
    app
    .add_plugins(
        DefaultPlugins.set(
            LogPlugin {
                filter: "wgpu=3, bevy_render=3, bevy_ecs=3".to_string(),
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
        .add_plugins(ExtractResourcePlugin::<DemoDepthTexture>::default()) //ExtractResourcePluginでDemoDepthTextureをトレイトする必要があるのか？DemoDepthTextureのままではだめなのか？
        .init_resource::<DemoDepthTexture>()
        .add_systems(Startup, world_setup)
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