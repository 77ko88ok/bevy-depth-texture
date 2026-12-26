// ============================================================================
// src/lib_annotated.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。`bevy_depth_texture` クレートのルートモジュール
// (`src/lib.rs`) を注釈付きで解説したファイルです。
//
// このファイルはビルドには組み込まれません（`mod lib_annotated;` とは
// しません）。元の `src/lib.rs` と比較・参照用として保持します。
//
// ============================================================================

// `std::f32::consts` から円周率関連の定数を再エクスポート。
// `FRAC_PI_2` (π/2)、`PI` (π) はカメラの回転・ギズモ描画で使用。
pub use std::f32::consts::{FRAC_PI_2, PI};

// Bevy の各サブクレートから、このサンプルで直接使用する型・トレイトを
// 再エクスポートし、子モジュール側で `use bevy_depth_texture::*;` 一行で
// まとめて利用できるようにしています。
//
// Bevy 0.20 では `bevy` メタクレートは機能フラグで必要な機能のみを
// 有効化します（Cargo.toml 参照: `default-features = false, features = ["3d", "ui"]`）。
pub use bevy::{

    // --- asset: アセット管理 ---
    // `RenderAssetUsages`: アセットがレンダーワールドでどう使われるかを示す用途フラグ。
    // 深度テクスチャ作成時に `RenderAssetUsages::default()` を渡します。
    asset::RenderAssetUsages,

    // --- camera: カメラ ---
    // `RenderTarget`: カメラのレンダリング先（ウィンドウ、画像、無しなど）。
    // 深度専用カメラでは `RenderTarget::None { size: ... }` を指定し、
    // カラーバッファを作成せず深度バッファのみを確保します。
    camera::RenderTarget,

    // --- color: 色 ---
    // `LIME`: CSS パレットのライム色。深度カメラのギズモ（円錐）描画に使用。
    color::palettes::css::LIME,

    // --- core_pipeline: コアレンダーパイプライン ---
    // `DepthPrepass`: 深度プリパス。レンダーターゲットを持たないカメラでも
    // 深度バッファをレンダリングするために必要なコンポーネント。
    // `schedule::Core3d`: 3D レンダリングのメインスケジュールラベル。
    // `Core3dSystems`: Core3d スケジュール内のシステムセット
    // (`Prepass`, `MainPass` など)。深度コピーシステムの実行順序指定に使用。
    core_pipeline::{prepass::DepthPrepass, schedule::Core3d, Core3dSystems},

    // --- image: 画像/テクスチャ ---
    // `ImageCompareFunction`: テクスチャサンプリング時の比較関数。
    // 深度テクスチャを `comparison` サンプラーで読む場合に指定（`Always` など）。
    // `ImageSampler`: サンプラー設定のラッパー（`Descriptor` バリアントで詳細設定）。
    // `ImageSamplerDescriptor`: サンプラーデスクリプタ（ラップモード、比較関数など）。
    image::{ImageCompareFunction, ImageSampler, ImageSamplerDescriptor},

    // --- math: 数学 ---
    // `acos`, `atan2`: 逆三角関数。球座標↔直交座標変換で使用。
    // `sin_cos`: サインとコサインを同時に計算。
    math::ops::{acos, atan2, sin_cos},

    // --- prelude: Bevy のよく使う型を一括インポート ---
    // `App`, `Plugin`, `Component`, `Resource`, `Query`, `Res`, `ResMut`, `Commands`,
    // `Transform`, `Vec3`, `Vec2`, `UVec2`, `Color`, `Mesh3d`, `MeshMaterial3d`,
    // `StandardMaterial`, `Cuboid`, `Plane3d`, `PointLight`, `Text`, `Node`, `PositionType`,
    // `px`, `Gizmos`, `GlobalTransform`, `ButtonInput`, `KeyCode`, `Time`, `Isometry3d`,
    // `Quat`, `Cone`, `Camera3d`, `Camera`, `Msaa`, `Asset`, `TypePath`, `AsBindGroup`,
    // `Handle`, `Assets`, `Image`, `FromWorld`, `ExtractResource`, `ExtractResourcePlugin`,
    // `RenderApp`, `MaterialPlugin`, `Material`, `ShaderRef` など。
    // 子モジュールではこの prelude を `use bevy_depth_texture::*;` で間接的に利用。
    prelude::*,

    // --- render: レンダリング（低レベル API） ---
    render::{

        // --- camera: レンダーワールドのカメラ情報 ---
        // `ExtractedCamera`: メインワールドの `Camera` が抽出（Extract）されて
        // レンダーワールドに反映された構造体。`order`（描画順序）などを持つ。
        // `copy_depth_texture_system` の ViewQuery で取得し、
        // 深度カメラ（order < 0）かメインカメラ（order >= 0）かを判定するのに使用。
        camera::ExtractedCamera,

        // --- extract_resource: リソースのメイン→レンダーワールド抽出 ---
        // `ExtractResource`: メインワールドのリソースをレンダーワールドへ
        // 抽出するトレイト。`FromWorld` とセットで使われることが多い。
        // `ExtractResourcePlugin`: その抽出を自動化するプラグイン。
        extract_resource::{ExtractResource, ExtractResourcePlugin},

        // --- render_asset: レンダーアセット ---
        // `RenderAssets<T>`: レンダーワールドで GPU 上にアップロード済みの
        // アセット（`GpuImage` など）を Handle から引くリソース。
        // `image_assets.get(handle.id())` で `GpuImage` 実体を取得。
        render_asset::RenderAssets,

        // --- render_resource: レンダーリソース（wgpu ラッパー） ---
        // `AsBindGroup`: マテリアルのフィールドを自動的に WGSL/WESL バインドグループ
        // にマッピングする派生マクロ。
        // `Extent3d`: テクスチャの 3 次元サイズ（width, height, depth_or_array_layers）。
        // `Origin3d`: コピー開始位置の 3D オフセット（`default()` で原点）。
        // `TexelCopyTextureInfo`: `copy_texture_to_texture` のコピー元/先を指定する構造体
        //（texture, mip_level, origin, aspect）。
        // `TextureAspect`: コピー対象のアスペクト（`All` = すべての面）。
        // `TextureDimension`: テクスチャ次元（`D2` = 2D）。
        // `TextureFormat`: テクスチャフォーマット（`Depth32Float` = 32ビット浮動小数点深度）。
        render_resource::{
            AsBindGroup, Extent3d, Origin3d, TexelCopyTextureInfo, TextureAspect, TextureDimension,
            TextureFormat,
        },

        // --- renderer: レンダーContext ---
        // `RenderContext`: レンダリング中のコマンドエンコーダなどを保持する
        // システムパラメータ。`command_encoder()` で `CommandEncoder` を取得。
        // `ViewQuery`: 現在レンダリング中のビュー（カメラ）エンティティに対する
        // クエリ。`view.into_inner()` でクエリアイテムを取り出す。
        renderer::{RenderContext, ViewQuery},

        // --- texture: テクスチャ ---
        // `GpuImage`: `Image` の GPU 側表現。`texture` フィールドに
        // wgpu の `Texture` 実体を持つ。
        texture::GpuImage,

        // --- view: ビュー関連 ---
        // `ViewDepthStencilTexture`: カメラ固有の深度ステンシルテクスチャ。
        // `texture()` メソッドで深度テクスチャ実体（wgpu::Texture 参照）を取得。
        // `copy_depth_texture_system` ではここから深度テクスチャをコピー元にする。
        view::ViewDepthStencilTexture,

        // --- RenderApp: レンダーアプリ（サブアプリ） ---
        // `RenderApp`: レンダーワールドを持つ Bevy のサブアプリ。
        // `app.get_sub_app_mut(RenderApp)` で取得し、レンダースケジュールに
        // システムを登録する。
        RenderApp,
    },

    // --- shader: シェーダー ---
    // `ShaderRef`: シェーダーアセットへの参照。`Material::fragment_shader()` の
    // 戻り値型。WESL ファイルパスを `.into()` で変換して返す。
    shader::ShaderRef,
};
