// ============================================================================
// src/world/camera_annotated.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。`src/world/camera.rs` を注釈付きで解説したファイルです。
//
// このファイルはビルドには組み込まれません（`mod camera_annotated;` とは
// しません）。元の `src/world/camera.rs` と比較・参照用として保持します。
//
// 主な役割:
//  1. 深度専用カメラのスポーン (`spawn_depth_only_camera`)
//  2. メインカメラのスポーン (`spawn_main_camera`)
//  3. 操作説明テキストのスポーン (`spawn_instructions`)
//  4. 深度カメラのギズモ描画 (`draw_camera_gizmo`)
//  5. 球座標によるカメラ軌道移動 (`SphericalCoordinates`, `move_camera`)
//
// ============================================================================

use bevy_depth_texture::*;

use crate::world::CAMERA_MOVEMENT_SPEED;
use crate::world::DEPTH_TEXTURE_SIZE;

/// 深度専用カメラをスポーンする関数。
///
/// 深度バッファのみをレンダリングし、カラーバッファは作成しないカメラ。
/// このカメラの深度バッファが、後でテクスチャとしてコピー・サンプリングされます。
pub fn spawn_depth_only_camera(commands: &mut Commands) {

    commands.spawn(
        (
            // --- Camera3d ---
            // 3D カメラマーカー。Bevy の 3D レンダーパイプラインがこのエンティティを
            // カメラとして認識する。
            Camera3d::default(),

            // --- Transform ---
            // カメラのワールド位置・向き。(-4.0, -5.0, 5.0) に配置し、原点を Y 軸上向きで
            // 見渡す（`looking_at`）。
            Transform::from_xyz(-4.0, -5.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),

            // --- Camera ---
            // カメラ設定。`order: -1` でメインカメラ（order >= 0）より先にレンダリング。
            // 深度プリパスを実行させるために depth-only カメラを先に描画させる必要がある。
            Camera {
                order: -1,
                ..Camera::default()
            },

            // --- RenderTarget ---
            // `RenderTarget::None { size: ... }` はカラーレンダーターゲットを作成しない
            // 指定。カラーバッファを持たないため効率的。`size` を明示的に指定しないと
            // Bevy が深度バッファのサイズを判断できないため必須。
            RenderTarget::None {
                size: UVec2::splat(DEPTH_TEXTURE_SIZE),
            },

            // --- Msaa ---
            // マルチサンプルアンチエイリアシングをオフ。深度テクスチャがマルチサンプル
            // になるとコピー処理が複雑になるため、デモではオフにする。
            Msaa::Off,

            // --- DepthPrepass ---
            // 深度プリパスコンポーネント。レンダーターゲットを持たないカメラでも
            // 深度バッファにレンダリングさせるために必要。
            // これがないと、このカメラは何も描画しない（深度バッファも書き込まれない）。
            DepthPrepass,
        )
    );

}

/// メインカメラをスポーンする関数。
///
/// ウィンドウへ通常の 3D シーンをレンダリングするカメラ。深度テクスチャ表示用
/// 平面やキューブをこちらから見ます。
pub fn spawn_main_camera(commands: &mut Commands) {

    commands.spawn(
        (
            Camera3d::default(),
            Transform::from_xyz(5.0, 2.0, 30.0).looking_at(vec3(5.0, 2.0, 0.0), Vec3::Y),
            Msaa::Off,
            // `RenderTarget` を指定しないため、デフォルトでウィンドウ（スワップチェーン）
            // へレンダリングされ、カラーバッファ＋深度バッファが自動作成される。
        )
    );

}

/// 操作説明テキスト（UI）をスポーンする関数。
///
/// ビューポート左上に「Use WASD to move the secondary camera」と表示。
pub fn spawn_instructions(commands: &mut Commands) {

    commands.spawn(
        (
            Text::new("Use WASD to move the secondary camera"),
            Node {
                position_type: PositionType::Absolute,
                top: px(12.0),
                left: px(12.0),
                ..Node::default()
            },
        )
    );

}

/// 深度カメラの向きを表すギズモ（円錐）を描画するシステム。`Update` に登録。
///
/// `Gizmos` は Bevy のデバッグ描画機能で、一時的な 3D プリミティブを描画する。
pub fn draw_camera_gizmo(

    // `Query<(&Camera, &GlobalTransform)>`: 全カメラエンティティから
    // `Camera`（order など）と `GlobalTransform`（ワールド変換）を読み取り。
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut gizmos: Gizmos

) {

    for (camera, transform) in &cameras {

        // `Camera.order` が 0 以上ならメインカメラなので、ギズモ描画対象から除外。
        // 深度カメラ（order < 0）のみギズモを描画。
        if camera.order >= 0 {
            continue;
        }

        // `gizmos.primitive_3d`: 3D プリミティブを描画。
        // ここでは `Cone`（円錐）でカメラの視錐体の向きを視覚化。
        gizmos.primitive_3d(

            &Cone {
                radius: 1.0,
                height: 3.0,
            },

            // `Isometry3d::new(translation, rotation)`: 等変変換（回転＋並進）。
            // 円錐はデフォルトで +Y 軸方向を向くため、カメラは +Z 軸方向を見る
            // 仕様に合わせて X 軸周りに π/2 回転させて向きを補正。
            Isometry3d::new(

                transform.translation(),

                transform.rotation() * Quat::from_rotation_x(FRAC_PI_2)

            ),

            LIME, // 描画色（ライム）

        );

    }

    // 課題：`->` は何になるか？ → `Gizmos` は `&mut` 参照としてシステムパラメータに
    // 取り、戻り値は `()`（ユニット型）。
}

/// 直交座標から球座標（半径・仰角・方位角）へ変換する構造体。
///
/// カメラを立方体の周りで軌道移動させるために使用。Y 軸を上とする数学的な
/// 球座標 convention を採用。
#[derive(Clone, Copy, Debug)]
struct SphericalCoordinates {
    radius: f32,      // 半径（ワールド単位の距離）
    inclination: f32, // 仰角（緯度）。0 = 下、π/2 = 水平、π = 上
    azimuth: f32,     // 方位角（経度）
}

impl SphericalCoordinates {

    /// 直交座標 (`Vec3`) から球座標に変換。
    fn from_cartesian(p: Vec3) -> SphericalCoordinates {

        let radius = p.length() ;

        SphericalCoordinates {

            radius,
            inclination: acos(p.y / radius), // Y 成分から仰角を計算（acos は math::ops から）
            azimuth: atan2(p.z, p.x)         // X-Z 平面から方位角を計算（atan2 は math::ops から）

        }

    }

    /// 球座標から直交座標 (`Vec3`) に変換。
    fn to_cartesian(self) -> Vec3 {

        let (sin_inclination, cos_inclination) = sin_cos(self.inclination); // 同時に計算
        let (sin_azimuth, cos_azimuth) = sin_cos(self.azimuth);

        self.radius
            * vec3(
                sin_inclination * cos_azimuth, // X
                cos_inclination,               // Y
                sin_inclination * sin_azimuth, // Z
            )

    }

}

/// 深度カメラを WASD で軌道移動させるシステム。`Update` に登録。
///
/// `Camera.order < 0` のカメラのみ対象。球座標を増減させて直交座標に戻し、
/// 原点を向き直すことで、立方体の周りをカメラが回るように見せます。
pub fn move_camera(

    // `Query<(&Camera, &mut Transform)>`: カメラとその可変 Transform を取得。
    // `mut cameras` はイテレータ自体を可変にするため（Transform を変更するため）。
    mut cameras: Query<(&Camera, &mut Transform)>,

    // `Res<ButtonInput<KeyCode>>`: キーボード入力状態。
    keyboard: Res<ButtonInput<KeyCode>>,

    // `Res<Time>`: フレーム時間。`delta_secs()` で前フレームからの経過秒数を取得。
    time: Res<Time>

) {

    for (camera, mut transform) in &mut cameras {

        // メインカメラ（order >= 0）は移動対象外。
        if camera.order >= 0 {
            continue;
        }

        // 現在のカメラ位置を球座標に変換。
        let mut spherical_coords
            = SphericalCoordinates::from_cartesian(transform.translation);

        let mut changed = false;

        // W: 仰角を減らす（カメラを下方向へ移動）
        if keyboard.pressed(KeyCode::KeyW) {

            spherical_coords.inclination
                -= time.delta_secs() * CAMERA_MOVEMENT_SPEED;

            changed = true;

        }

        // S: 仰角を増やす（カメラを上方向へ移動）
        if keyboard.pressed(KeyCode::KeyS) {

            spherical_coords.inclination
                += time.delta_secs() * CAMERA_MOVEMENT_SPEED;

            changed = true;

        }

        // A: 方位角を増やす（反時計回りに回転）
        if keyboard.pressed(KeyCode::KeyA) {

            spherical_coords.azimuth
                += time.delta_secs() * CAMERA_MOVEMENT_SPEED;

            changed = true;

        }

        // D: 方位角を減らす（時計回りに回転）
        if keyboard.pressed(KeyCode::KeyD) {

            spherical_coords.azimuth
                -= time .delta_secs() * CAMERA_MOVEMENT_SPEED;

            changed = true;

        }

        // 何かキーが押されていたら、仰角をクランプして直交座標に戻し、
        // カメラの Transform を更新し原点を見渡すように向きを設定。
        if changed {

            spherical_coords.inclination
                = spherical_coords.inclination.clamp(0.01, PI - 0.01); // 上下の Extremum を避ける

            transform.translation = spherical_coords.to_cartesian();

            transform.look_at(Vec3::ZERO, Vec3::Y);

        }

    }

}
