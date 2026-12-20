// ============================================================================
// src/gpu_depth_diagnostics.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。GPU 深度テクスチャ作成・コピーのオーバーヘッドを
// 計測・報告する診断モジュール。
//
// このファイルは `main.rs` とは独立しており、ビルドには組み込まれません。
//
// 提供する計測機能:
//   1. フレーム時間（FPS / フレーム秒）のログ出力
//   2. エンティティ数・コンポーネント数などの ECS 状態情報
//   3. GPU テクスチャ作成・コピーの実行有無フラグ
//
// 使用方法:
//   use bevy_depth_texture::gpu_depth_diagnostics::GpuDepthDiagnosticsPlugin;
//   app.add_plugins(GpuDepthDiagnosticsPlugin);
//
// 環境変数で詳細ログを有効化:
//   RUST_LOG=bevy_depth_texture=debug,tracing=info cargo run
// ============================================================================

use bevy::{
    app::{App, Plugin, Update},
    core_pipeline::schedule::Core3dSystems,
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    ecs::world::World,
    prelude::*,
};
use tracing::{debug, info, warn};

// --- 計測対象のマーカーリソース ---
#[derive(Resource, Default, Debug)]
pub struct GpuDepthDiagnostics {
    pub frames_since_startup: u64,
    pub gpu_texture_create_calls: u64,
    pub gpu_texture_copy_calls: u64,
}

/// 診断プラグイン。
pub struct GpuDepthDiagnosticsPlugin;

impl Plugin for GpuDepthDiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin)
            .init_resource::<GpuDepthDiagnostics>()
            .add_systems(Update, report_diagnostics);
    }
}

/// フレームごとの診断レポートを出力するシステム。
fn report_diagnostics(
    diagnostics: Res<DiagnosticsStore>,
    mut state: ResMut<GpuDepthDiagnostics>,
    time: Res<Time>,
) {
    state.frames_since_startup += 1;

    // 1 秒ごとにサマリーを出力（過剰ログを避けるため）。
    if state.frames_since_startup % 60 == 0 {
        let fps = diagnostics
            .get(FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|d| d.value())
            .unwrap_or(0.0);

        let frame_ms = diagnostics
            .get(bevy::diagnostic::FrameTimeDiagnosticsPlugin::FRAME_TIME)
            .and_then(|d| d.value())
            .unwrap_or(0.0);

        info!(
            frames = state.frames_since_startup,
            fps = %fps,
            frame_ms = %frame_ms,
            delta_secs = %time.delta_secs(),
            "diagnostics summary (per 60 frames)"
        );

        debug!(
            gpu_create_calls = state.gpu_texture_create_calls,
            gpu_copy_calls = state.gpu_texture_copy_calls,
            "gpu depth texture call counters"
        );
    }
}

/// ECS ワールドの状態をスナップショットする診断システム。
/// エンティティ数や archetype 数などをログ出力し、メモリ・オーバーヘッドの
/// 目安とする。
pub fn report_ecs_state(world: &World) {
    let entity_count = world.entities().len();
    let archetype_count = world.archetypes().len();
    let resource_count = world.resources().len();

    info!(
        entity_count,
        archetype_count,
        resource_count,
        "ecs state snapshot"
    );

    if entity_count > 10_000 {
        warn!("entity count is high ({}); consider archetype analysis", entity_count);
    }
}
