// ============================================================================
// src/main_annotated.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。`src/main.rs` を注釈付きで解説したファイルです。
//
// このファイルはビルドには組み込まれません（`mod main_annotated;` とは
// しません）。元の `src/main.rs` と比較・参照用として保持します。
//
// ご要望に従い、`// 主実装` より後の本実装部分（`fn main` の Bevy アプリ
// 構築・レンダーサブアプリ設定・実行）を重点的に解説しています。
// それ以前のインポートやデバッグ機能追加についても、簡潔に注釈を
// 付与しています。
//
// ============================================================================

use bevy_depth_texture::*;

// --- モジュール宣言 ---
// このクレート内のサブモジュールを宣言。それぞれ対応する `_annotated.rs`
// はビルドには組み込まれず、元のモジュールが使用されます。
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

// --- デバッグ用機能（feature = "debug" のときのみ有効）---
// `Cargo.toml` の `[features] debug = ["dep:bevy-inspector-egui"]` により、
// `cargo run --features debug` でログ出力とエディター（WorldInspector）が
// 有効になります。
#[cfg(feature = "debug")]
use bevy::log::{
    LogPlugin,
};
// `bevy_inspector_egui` は Bevy 0.20 では `0.38` 系。EGUI ベースの
// ワールドインスペクターで、実行中の ECS ワールドを GUI で閲覧・編集。
#[cfg(feature = "debug")]
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

// ============================================================================
// fn main — Bevy アプリの構築と実行
// ============================================================================

fn main() {
    // --- 1. Bevy アプリのインスタンス化 ---
    // `App::new()` で Bevy のアプリケーション本体を作成。
    // Bevy は ECS（エンティティ・コンポーネント・システム）ベースで、
    // アプリは複数の「ワールド」（メインワールドとレンダーワールド）を
    // 持ちます。
    let mut app = App::new();

    // --- 2. デフォルトプラグイン（デバッグ時） ---
    // `#[cfg(feature = "debug")]` で条件付きコンパイル。
    // `DefaultPlugins` は Bevy の標準プラグインセット（ウィンドウ、入力、
    // アセット、レンダーなど）をまとめたもの。
    // `.set(LogPlugin {...})` でログフィルタをカスタマイズ。
    // `wgpu=3, bevy_render=3, bevy_ecs=3` はログレベル（0-5 または
    // off/error/warn/info/debug/trace）。ここではレンダー・ECS 関係を
    // `3`（debug）にして詳細ログを出力。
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
    // EGUI プラグインとワールドインスペクターを追加。
    // `EguiPlugin`: EGUI 描画基盤。
    // `WorldInspectorPlugin`: 実行中のエンティティ・コンポーネント・
    // リソースを GUI で検査・編集できるデバッグツール。
    .add_plugins(EguiPlugin::default())
    .add_plugins(WorldInspectorPlugin::default());

    // --- 2'. デフォルトプラグイン（リリース時 / デバッグ無効時） ---
    // デバッグ機能を使わない場合は、ログ・インスペクターなしの
    // `DefaultPlugins` のみを追加。
    #[cfg(not(feature = "debug"))]
    app.add_plugins(DefaultPlugins);

    // ========================================================================
    // 【本実装】Bevy アプリにこのサンプル固有のプラグイン・リソース・
    // システムを登録する部分
    // ========================================================================

    // --- MaterialPlugin の登録 ---
    // `ShowDepthTextureMaterial` を Bevy のマテリアルシステムに登録。
    // `AsBindGroup` を派生したマテリアル型に対し、シェーダーとのバインド
    // グループ紐付けやパイプライン特殊化を自動処理するプラグイン。
    // これにより、`MeshMaterial3d(ShowDepthTextureMaterial)` を持つエンティティ
    // がレンダリング可能になる。
    app.add_plugins(MaterialPlugin::<ShowDepthTextureMaterial>::default())

    // --- ExtractResourcePlugin の登録 ---
    // `DemoDepthTexture` リソースを「メインワールド」から「レンダーワールド」
    // （RenderApp）へ毎フレーム抽出（Extract）するプラグインを登録。
    //
    // 【あなたの疑問への回答】
    // 「ExtractResourcePluginでDemoDepthTextureをトレイトする必要があるのか？
    // DemoDepthTextureのままではだめなのか？」
    //
    // → `ExtractResourcePlugin::<T>` は、型 `T` が `ExtractResource<RenderApp>`
    //    トレイトを実装していることを前提とします（トレイト境界により
    //    コンパイル時に保証）。
    //    理由：レンダーワールドはメインワールドとは別の `World` インスタンス
    //    であり、メインワールドのリソースをそのまま参照できません。
    //    `ExtractResource` トレイトの `extract_resource()` で、レンダーワールド
    //    側にコピー・変換した値を生成する必要があるためです。
    //    `DemoDepthTexture` は `Handle<Image>`（ハンドル＝内部ID）を持つだけなので
    //    `clone()` は軽量（テクスチャ実体は複製されない）であり、抽出に
    //    適しています。
    //    したがって、`DemoDepthTexture` のままでは不十分で、
    //    `ExtractResource<RenderApp>` を実装した上でプラグインに渡す必要があります。
    //
    // `.add_plugins(...)` はメソッドチェーンで継続。
    .add_plugins(ExtractResourcePlugin::<DemoDepthTexture>::default())

    // --- リソースの初期化 ---
    // `init_resource::<DemoDepthTexture>()` で `DemoDepthTexture` リソースを
    // 初期化。内部で `FromWorld::from_world()` が呼ばれ、`src/render_annotated.rs`
    // で実装済みの `FromWorld` が深度テクスチャ (`Image`) を作成して
    // `Handle<Image>` を取得し、`DemoDepthTexture` に包んでメインワールドの
    // リソースとして登録します。
    .init_resource::<DemoDepthTexture>()

    // --- システムの登録 ---
    // `add_systems(スケジュール, システム)` で、指定スケジュールにシステムを
    // 登録。Bevy はスケジュール単位でシステムを実行順序を決定して動かす。
    //
    // `Startup`: アプリ起動時に 1 回だけ実行。シーン初期化に使用。
    // `Update`: 毎フレーム実行。ゲームロジック・カメラ移動・ギズモ更新に使用。
    .add_systems(Startup, world_setup)                                     // シーン初期化（キューブ・平面・カメラ等）
    .add_systems(Update, rotate_cube)                                       // キューブの毎フレーム回転
    .add_systems(Update, draw_camera_gizmo)                                 // 深度カメラのギズモ描画
    .add_systems(Update, move_camera);                                       // WASD で深度カメラを軌道移動

    // --- レンダーサブアプリ（RenderApp）の取得 ---
    // `app.get_sub_app_mut(RenderApp)` で、レンダリング専用のサブアプリ
    // (`RenderApp`) の可変参照を取得。
    // Bevy 0.20 では「メインアプリ」と「レンダーアプリ」が分離されており、
    // レンダリングに関するシステム（`copy_depth_texture_system` など）は
    // メインアプリではなくレンダーアプリ側のスケジュールに登録する必要がある。
    // `expect(...)` で RenderApp が存在することを前提に panic せず取得。
    let render_app = app
        .get_sub_app_mut(RenderApp)
        .expect("Render app should be present");

    // --- レンダースケジュールへのシステム登録 ---
    // `render_app.add_systems(Core3d, ...)` で、`Core3d` スケジュール（3D
    // レンダリングのメインスケジュール）に `copy_depth_texture_system` を登録。
    //
    // `.after(Core3dSystems::Prepass)`
    //   → 「深度プリパス」の後に実行。`DepthPrepass` コンポーネントを持つ
    //     カメラ（深度専用カメラ）が深度バッファを書き込んだ後でないと、
    //     コピー対象の深度テクスチャがまだ準備されていない。
    // `.before(Core3dSystems::MainPass)`
    //   → 「メインパス（通常の 3D 描画）」の前に実行。コピーした深度テクスチャを
    //     メインパスのシェーダーでサンプリングできるようにするため。
    //
    // これにより、毎フレーム：深度プリパス → 深度テクスチャコピー → メインパス
    // という順序で処理が行われる。
    render_app.add_systems(
        Core3d,
        copy_depth_texture_system
            .after(Core3dSystems::Prepass)
            .before(Core3dSystems::MainPass),
    );

    // --- アプリの実行 ---
    // `app.run()` で Bevy のメインループを開始。
    // ウィンドウイベント処理、システム実行、レンダリングを繰り返し、
    // ウィンドウが閉じられるまで実行し続ける。
    app.run();
}
