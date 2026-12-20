// ============================================================================
// src/setup_annotated.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。`src/setup.rs` を注釈付きで解説したファイルです。
//
// このファイルはビルドには組み込まれません（`mod setup_annotated;` とは
// しません）。元の `src/setup.rs` と比較・参照用として保持します。
//
// 主な役割:
//  `Startup` スケジュールで実行される `world_setup` システム。キューブ、平面、
//  光、深度専用カメラ、メインカメラ、操作説明テキストをスポーンし、シーンを
//  初期化します。
//
// ============================================================================

use bevy_depth_texture::*;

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

/// シーン初期化システム。`Startup` スケジュールに登録され、アプリ起動時に
/// 1 回だけ実行されます。
///
/// 各スポーン関数を順に呼び出し、デプス・トゥ・テクスチャのデモに必要な
/// エンティティをすべて配置します。
pub fn world_setup (

    mut commands: Commands,

    // --- アセット系リソース ---
    // `Assets<Mesh>`: メッシュアセットの管理リソース。`add()` でメッシュを登録。
    // `Assets<StandardMaterial>`: 標準マテリアル（PBR）の管理リソース。
    // `Assets<ShowDepthTextureMaterial>`: このサンプル独自の深度表示マテリアル管理。
    // `ResMut` は読み書き可能なシステムパラメータ。
    mut meshes: ResMut<Assets<Mesh>>,
    mut standard_materials: ResMut<Assets<StandardMaterial>>,
    mut show_depth_texture_materials: ResMut<Assets<ShowDepthTextureMaterial>>,

    // --- リソース参照 ---
    // `DemoDepthTexture`: 深度テクスチャコピー先ハンドルを保持。
    // `Res` は読み取り専用システムパラメータ。
    demo_depth_texture: Res<DemoDepthTexture>,

) {

    // 回転するキューブをスポーン（標準マテリアル、白、非ライトなし）。
    spawn_rotating_cube(&mut commands, &mut meshes, &mut standard_materials);

    // 深度テクスチャを貼り付けた平面をスポーン。
    spawn_plane(
        &mut commands,
        &mut meshes,
        &mut show_depth_texture_materials,
        &demo_depth_texture,
    );

    // シーン照明（ポイントライト）をスポーン。
    spawn_light(&mut commands);

    // 深度専用カメラをスポーン（order = -1、カラーバッファ無し、深度プリパス有効）。
    spawn_depth_only_camera(&mut commands);

    // メインカメラをスポーン（ウィンドウへレンダリング、デフォルトのカラーバッファ）。
    spawn_main_camera(&mut commands);

    // 操作説明テキスト（UI）をスポーン。
    spawn_instructions(&mut commands);
}

/// ポイントライトをスポーンするヘルパー関数。
///
/// `PointLight::default()` でデフォルト設定の点光源を作成し、
/// `Transform` でワールド位置 (5.0, 6.0, 7.0) に配置。
/// `commands.spawn((...))` で 1 つのエンティティに複数のコンポーネントを
/// まとめてアタッチする Bevy のビルダーパターンを使用。
fn spawn_light(commands: &mut Commands) {
    commands.spawn(
        (
            PointLight::default(),
            Transform::from_xyz(5.0, 6.0, 7.0)
        )
    );
}
