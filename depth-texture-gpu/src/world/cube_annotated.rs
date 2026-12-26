// ============================================================================
// src/world/cube_annotated.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。`src/world/cube.rs` を注釈付きで解説したファイルです。
//
// このファイルはビルドには組み込まれません（`mod cube_annotated;` とは
// しません）。元の `src/world/cube.rs` と比較・参照用として保持します。
//
// 主な役割:
//  1. 回転キューブのマーカーコンポーネント (`RotatingCube`)
//  2. キューブを毎フレーム回転させるシステム (`rotate_cube`)
//  3. キューブエンティティをスポーンする関数 (`spawn_rotating_cube`)
//
// ============================================================================

use bevy_depth_texture::*;

// --- コンポーネント ---

/// 回転するキューブであることを示すマーカーコンポーネント。
///
/// データを持たないユニット構造体。`Query<&mut Transform, With<RotatingCube>>`
/// のフィルタとして使用し、キューブエンティティだけを抽出する。
#[derive(Component)]
pub struct RotatingCube;

// --- システム ---

/// キューブを毎フレーム回転させるシステム。`Update` スケジュールに登録。
///
/// `Query<&mut Transform, With<RotatingCube>>` は、`RotatingCube` コンポーネントを
/// 持つすべてのエンティティの `Transform` を可変で取得。
/// `time.delta_secs()` でフレーム間の経過秒数を得て、フレームレートに依存
/// しない一定角速度で回転させる。
pub fn rotate_cube(mut cubes: Query<&mut Transform, With<RotatingCube>>, time: Res<Time>) {

    for mut transform in &mut cubes {

        // X・Y・Z 軸周りにそれぞれ異なる角速度で回転。
        // 各軸の回転は累積され、立体的な回転運動になる。
        transform.rotate_x(1.5 * time.delta_secs());
        transform.rotate_y(1.1 * time.delta_secs());
        transform.rotate_z(-1.3 * time.delta_secs());

    }

}

/// 回転するキューブエンティティをスポーンする関数。
///
/// `world_setup` から呼ばれ、メッシュ・マテリアル・Transform・マーカーを
/// まとめてアタッチしてエンティティを生成。
pub fn spawn_rotating_cube (

    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    standard_materials: &mut Assets<StandardMaterial>,

) {

    // 立方体メッシュ（3.0×3.0×3.0）を作成し、アセットサーバーに登録。
    // `meshes.add(...)` は `Handle<Mesh>` を返す。
    let cube_handle = meshes.add(Cuboid::new(3.0, 3.0, 3.0));

    // 標準マテリアル（PBR）を作成。`base_color: Color::WHITE`（白）、
    // `unlit: false`（ライティング有効）。`..default()` で残りをデフォルト。
    let rotating_cube_material_handle = standard_materials.add(StandardMaterial {

        base_color: Color::WHITE,
        unlit: false,
        ..default()

    });

    // エンティティをスポーン。4 つのコンポーネントをまとめてアタッチ:
    // - `Mesh3d(cube_handle.clone())`: メッシュ参照
    // - `MeshMaterial3d(...)`: マテリアル参照
    // - `Transform::IDENTITY`: 位置・回転・スケール（原点、倍率1）
    // - `RotatingCube`: マーカー（rotate_cube システムのフィルタ対象）
    commands.spawn(
        (
            Mesh3d(cube_handle.clone()),
            MeshMaterial3d(rotating_cube_material_handle),
            Transform::IDENTITY,
            RotatingCube,
        )
    );

}
