// ============================================================================
// src/world_annotated.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。`src/world.rs` を注釈付きで解説したファイルです。
//
// このファイルはビルドには組み込まれません（`mod world_annotated;` とは
// しません）。元の `src/world.rs` と比較・参照用として保持します。
//
// 主な役割:
//  サンプル全体で共有する定数と、サブモジュール (`camera`, `cube`) の
//  宣言を行います。
//
// ============================================================================

// 深度テクスチャのサイズ（テクセル単位）。256×256。
//
// この値は以下で使用:
//   - `render.rs`: `copy_depth_texture_system` のコピー範囲 `Extent3d`
//   - `camera.rs`: `RenderTarget::None { size: UVec2::splat(DEPTH_TEXTURE_SIZE) }`
//   - `render.rs`: `Image::new_uninit` の深度テクスチャサイズ
pub const DEPTH_TEXTURE_SIZE: u32 = 256;

// カメラ移動速度（ラジアン/秒）。WASD で深度カメラを軌道移動させる際に使用。
pub const CAMERA_MOVEMENT_SPEED: f32 = 2.0;

// サブモジュールの宣言。それぞれ `src/world/camera.rs`、`src/world/cube.rs`
// に対応。
pub mod camera;
pub mod cube;
