// =============================================================================
// 頂点シェーダーでの距離計算 & フラグメントでの可視化 (WESL)
// =============================================================================

import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip,
};
import bevy_pbr::render::view::View;

// Group 0 (Bevy標準のカメラ・ビュー情報)
// view.world_position にカメラのワールド座標(xyz)が入っています
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var depth_dexture: texture_2d<f32>; 

@group(constants::MATERIAL_BIND_GROUP) @binding(1) var depth_sampler: sampler;

//Group 2 (マテリアル設定)
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> cutoff_depth: f32;

// -----------------------------------------------------------------------------
// 頂点入力構造体
// -----------------------------------------------------------------------------

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) distance: f32,
};

// -----------------------------------------------------------------------------
// 頂点シェーダー (@vertex)
// 各頂点ごとに1回実行され、位置と距離を計算します
// -----------------------------------------------------------------------------

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;

    // 1. ローカル座標をワールド座標へ変換
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    out.world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local, 
        vec4<f32>(vertex.position, 1.0)
    );

    // 2. ワールド座標をクリップ空間（画面表示位置）へ変換
    out.clip_position = position_world_to_clip(out.world_position.xyz);

    // 3. 【今回の核】カメラ座標（view.world_position.xyz）と頂点位置の距離を計算！
    out.distance = length(out.world_position.xyz - view.world_position.xyz);

    return out;
}

// -----------------------------------------------------------------------------
// フラグメントシェーダー (@fragment)
// ピクセルごとに実行され、補間された in.distance を使って描画します
// -----------------------------------------------------------------------------

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // 頂点シェーダーから渡され、面上で補間された距離（メートル単位）
    let dist = in.distance;

    // 1. 距離に応じた色分け（しきい値 cutoff_depth より近いか遠いか）
    var base_color: vec3<f32>;
    if (dist < cutoff_depth) {
        base_color = vec3<f32>(0.1, 0.7, 1.0); // 手前（シアン）
    } else {
        base_color = vec3<f32>(1.0, 0.3, 0.1); // 奥（オレンジ）
    }
    // 2. 距離に応じた等高線（1.0m ごとに黒いスジを描画）
    let line_pattern = fract(dist * 1.0); // 1.0m 周期
    if (line_pattern < 0.05) {             // 幅 5% の黒線
        base_color = vec3<f32>(0.0, 0.0, 0.0);
    }

    return vec4<f32>(base_color, 1.0);
}