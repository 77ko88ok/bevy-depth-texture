// ============================================================================
// src/render_annotated.rs
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。`src/render.rs` を注釈付きで解説したファイルです。
//
// このファイルはビルドには組み込まれません（`mod render_annotated;` とは
// しません）。元の `src/render.rs` と比較・参照用として保持します。
//
// 主な役割:
//  1. 深度テクスチャを表示するマテリアル (`ShowDepthTextureMaterial`) の定義
//  2. 深度バッファのコピー元ハンドルを保持するリソース (`DemoDepthTexture`) の定義
//  3. 深度テクスチャを GPU メモリ間でコピーするシステム (`copy_depth_texture_system`)
//  4. 深度テクスチャを貼り付けた平面をスポーンする関数 (`spawn_plane`)
//  5. `DemoDepthTexture` の `FromWorld`（レンダーワールド初期化）と
//     `ExtractResource<RenderApp>`（メイン→レンダーワールド抽出）の実装
//
// ============================================================================

use bevy_depth_texture::*;

use crate::world::DEPTH_TEXTURE_SIZE;

// WESL シェーダーアセットパス。`ShowDepthTextureMaterial::fragment_shader()` で
// 返され、レンダーパイプラインがこのシェーダーを断片シェーダーとして使用。
// 元の公式例は `show_depth_texture_material.wesl` ですが、本リポジトリでは
// `_annotated` 版のシェーダーを参照するようにパスが変更されています。
static SHADER_ASSET_PATH: &str = "shaders/show_depth_texture_material_annotated.wesl";

/// 深度テクスチャの内容を描画するマテリアル。
///
/// このマテリアルは平面に貼り付けられ、シェーダー内で深度テクスチャを
/// サンプリングして深度値に基づく色を出力します。
///
/// `#[derive(AsBindGroup)]` により、構造体の各フィールドが自動的に
/// バインドグループ（`@group(2)` など）にマッピングされ、シェーダーから
/// アクセス可能になります（Bevy の Material システム標準の仕組み）。
#[derive(Clone, Debug, Asset, TypePath, AsBindGroup)]
pub struct ShowDepthTextureMaterial {
    /// バインドスロット 0: 深度テクスチャ。
    ///
    /// `sample_type = "depth"` は、このテクスチャが深度テクスチャであることを
    /// 示し、シェーダーでは `texture_depth_2d` として扱われます。
    /// `Option<Handle<Image>>` なので、テクスチャが未設定の場合も許容します。
    #[texture(0, sample_type = "depth")]
    /// バインドスロット 1: サンプラー。
    ///
    /// `sampler_type = "comparison"` は比較サンプラーを指定し、深度比較
    ///（`textureSampleCompare`）に対応します。深度テクスチャをサンプリング
    /// する際に必須の設定です。
    #[sampler(1, sampler_type = "comparison")]
    depth_texture: Option<Handle<Image>>,
}

/// `Material` トレイトを実装し、このマテリアルを Bevy のレンダーパイプラインで
/// 使用可能にします。
impl Material for ShowDepthTextureMaterial {
    /// 断片シェーダー（フラグメントシェーダー）のアセット参照を返します。
    ///
    /// `ShaderRef` はパス文字列を受け取り、`From<&str>` や `From<String>` で
    /// 変換可能です。ここでは静的パス文字列を `.into()` で変換。
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}

/// 深度専用カメラが生成した深度バッファのコピーを保持するリソース。
///
/// 2 つの理由でコピーが必要です:
/// 1. Bevy レンダラーはカメラの深度バッファを自動管理しており、レンダーアプリ
///    外部から直接参照・マテリアルに添付する仕組みが標準ではない。
/// 2. wgpu は同じ深度テクスチャに同時にレンダリングとサンプリングを
///    行うことを許可しないため、コピーを作ってサンプル側に回す必要がある。
///
/// `Handle<Image>` は新しく作成した深度テクスチャ（`Image`）のハンドル。
#[derive(Clone, Resource)]
pub struct DemoDepthTexture(Handle<Image>);

/// 深度テクスチャをカメラの深度バッファから `DemoDepthTexture`（コピー先）へ
/// GPU メモリ間でコピーするレンダーシステム。
///
/// `Core3d` スケジュールに登録され、`Prepass` の後、`MainPass` の前に実行されます。
/// これにより、深度プリパスで深度バッファが書き込まれた直後にコピーを行い、
/// 後のメインパスでコピー先テクスチャをサンプリングできます。
pub fn copy_depth_texture_system(

    // --- ViewQuery ---
    // レンダリング中の現在のビュー（カメラ）エンティティに紐づくコンポーネントを
    // まとめて取得するシステムパラメータ。`CurrentView` リソース経由で
    // `query.get(current_view.entity())` と同等の動作。
    // ここでは `ExtractedCamera`（カメラ設定）と `ViewDepthStencilTexture`（深度テクスチャ）
    // をペアで取得。
    view: ViewQuery<(&ExtractedCamera, &ViewDepthStencilTexture)>,

    // --- Option<Res<DemoDepthTexture>> ---
    // `DemoDepthTexture` リソースのオプショナル参照。初期化前などで
    // リソースがまだ存在しない場合に安全に早期リターンできるよう `Option` で包む。
    demo_depth_texture: Option<Res<DemoDepthTexture>>,

    // --- Res<RenderAssets<GpuImage>> ---
    // レンダーワールドの GPU アセットストレージ。`Image` ハンドルに対応する
    // `GpuImage`（GPU 上のテクスチャ実体）を取得する。
    // `image_assets.get(demo_depth_texture.0.id())` でコピー先テクスチャ実体を取得。
    image_assets: Res<RenderAssets<GpuImage>>,

    // --- RenderContext ---
    // レンダリング中のコマンドエンコーダを保持するシステムパラメータ。
    // `ctx.command_encoder()` で `wgpu::CommandEncoder` を取得し、
    // テクスチャコピーなどの GPU 命令を記録する。
    mut ctx: RenderContext,

) {

    // `DemoDepthTexture` が未初期化なら処理を中断。
    let Some(demo_depth_texture) = demo_depth_texture else {
        return;
    };

    // `ViewQuery` はタプル型のラッパー。`into_inner()` で内部の参照タプル
    // `(&ExtractedCamera, &ViewDepthStencilTexture)` を取り出す。
    let (camera, depth_texture) = view.into_inner();

    // --- カメラ判定 ---
    // `ExtractedCamera.order` は描画順序。負の値なら深度専用カメラ、
    // 0 以上ならメインカメラと見なし、メインカメラではコピーをスキップ。
    // このサンプルではマーカーコンポーネントを使わず `order` で区別。
    if camera.order >= 0 {
        return;
    }

    // --- コピー先 GpuImage の取得 ---
    // ハンドルの内部 ID (`Handle<Image>::id()` → `AssetId<Image>`) をキーに
    // `RenderAssets<GpuImage>` から `GpuImage` 実体を引く。
    // まだ GPU アップロードされていない場合は `None` となり早期リターン。
    let Some(demo_depth_image) = image_assets.get(demo_depth_texture.0.id()) else {
        return;
    };

    // --- コマンドエンコーダの取得 ---
    // `wgpu::CommandEncoder` は GPU に実行させる命令リストを記録するビルダ。
    // `ctx.command_encoder()` で現在のレンダーコンテキストのエンコーダを取得。
    let command_encoder = ctx.command_encoder();

    // --- デバッググループの開始 ---
    // `push_debug_group` で GPU プロファイラ / グラフィックスデバッガ上に
    // デバッグ用グループ名を挿入。`pop_debug_group()` で必ずスコープを閉じる。
    // 閉じ忘れるとエンコーダ生成時にエラーになる。
    command_encoder.push_debug_group("copy depth to demotexture");

    // --- wgpu copy_texture_to_texture API ---
    // GPU メモリ間でテクスチャデータを直接高速コピー（Blit）。
    // 引数は (コピー元 TexelCopyTextureInfo, コピー先 TexelCopyTextureInfo, コピー範囲 Extent3d)。
    command_encoder.copy_texture_to_texture(

        // --- コピー元: ビュー固有の深度テクスチャ ---
        TexelCopyTextureInfo {
            // `ViewDepthStencilTexture::texture()` で wgpu::Texture への参照を取得。
            // Bevy がカメラビュー用に自動生成・管理する内部深度テクスチャ。
            texture: depth_texture.texture(),

            // ミップマップレベル。0 は最も詳細なベースレベル。
            mip_level: 0,

            // コピー開始位置のオフセット。`Origin3d::default()` で (0,0,0)。
            origin: Origin3d::default(),

            // コピー対象のアスペクト。`TextureAspect::All` で
            // 深度・ステンシルすべての面をコピー対象とする。
            aspect: TextureAspect::All,
        },

        // --- コピー先: アプリ独自の深度テクスチャ ---
        TexelCopyTextureInfo {

            // `demo_depth_image.texture` で `GpuImage` が持つ wgpu::Texture 実体を参照。
            texture: &demo_depth_image.texture,
            mip_level: 0,
            origin: Origin3d::default(),
            aspect: TextureAspect::All,
        },

        // --- コピーする領域のサイズ ---
        // `DEPTH_TEXTURE_SIZE` × `DEPTH_TEXTURE_SIZE` の 2D 領域（1 レイヤー）。
        Extent3d {
            width: DEPTH_TEXTURE_SIZE,
            height: DEPTH_TEXTURE_SIZE,
            depth_or_array_layers: 1,
        },
    );

    // --- デバッググループの終了 ---
    // `push_debug_group` と対になり、スコープを閉じる。必須。
    command_encoder.pop_debug_group();

}

/// 深度テクスチャを貼り付けた平面メッシュをスポーンする関数。
///
/// `world_setup` から呼ばれ、回転するキューブと並んで平面に深度テクスチャを
/// 表示します。
pub fn spawn_plane(

    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    show_depth_texture_materials: &mut Assets<ShowDepthTextureMaterial>,
    demo_depth_texture: &DemoDepthTexture,

) {

    // 平面メッシュを作成。`Plane3d::new(正規化法線, サイズ)` で XY 平面に並行な
    // 平面（ここでは Z 法線、2.0×2.0）を生成し、`Assets<Mesh>::add` で
    // アセットサーバーに登録して `Handle<Mesh>` を得る。
    let plane_handle = meshes.add(
        Plane3d::new(
            Vec3::Z,
            Vec2::splat(2.0)
        )
    );

    // 深度テクスチャを保持するマテリアルを作成。
    // `demo_depth_texture.0` は `Handle<Image>`（コピー先深度テクスチャ）。
    let show_depth_texture_material = show_depth_texture_materials.add(
        ShowDepthTextureMaterial {
            depth_texture: Some(demo_depth_texture.0.clone())
        }
    );

    // エンティティをスポーン。`Mesh3d` と `MeshMaterial3d` でメッシュとマテリアルを
    // 関連付け、`Transform` で位置・スケールを指定。
    commands.spawn(
        (
            Mesh3d(plane_handle),
            MeshMaterial3d(show_depth_texture_material),
            Transform::from_xyz(10.0, 4.0, 0.0).with_scale(Vec3::splat(2.5))

        )
    );

}

/// `DemoDepthTexture` の `FromWorld` 実装。
///
/// `app.init_resource::<DemoDepthTexture>()` 呼び出し時に Bevy がこのメソッドを
/// 実行し、メインワールドの `Assets<Image>` から深度テクスチャを作成して
 * ハンドルを取得します。
///
/// 注意: `FromWorld` は**レンダーワールド**ではなくメインワールドで呼ばれる
/// ため、`world.resource_mut::<Assets<Image>>()` でメイン側アセットにアクセス。
/// 作成した `Image` は GPU アップロード対象として扱われます。
impl FromWorld for DemoDepthTexture {

    fn from_world(world: &mut World) -> Self {

        // メインワールドから `Assets<Image>` リソースを可変取得。
        let mut images = world.resource_mut::<Assets<Image>>();

        // 未初期化の深度テクスチャ (`Image`) を作成。
        // `Image::new_uninit` はデータバッファを確保せず、GPU 側だけでテクスチャ
        // オブジェクトを作るため、深度バッファ用途に適している。
        let mut depth_image = Image::new_uninit(

            Extent3d {
                width: DEPTH_TEXTURE_SIZE,
                height: DEPTH_TEXTURE_SIZE,
                depth_or_array_layers: 1,
            },

            TextureDimension::D2, // 2D テクスチャ

            TextureFormat::Depth32Float, // 32ビット浮動小数点深度フォーマット

            RenderAssetUsages::default(), // レンダーアセット用途フラグ（デフォルト）

        );

        // 深度テクスチャのサンプリング設定。
        // `ImageSampler::Descriptor` で `ImageSamplerDescriptor` を指定。
        // `compare: Some(ImageCompareFunction::Always)` は比較サンプラーとして
        // 常に真を返す設定（深度比較サンプリングとの整合性のため）。
        depth_image.sampler = ImageSampler::Descriptor(
            ImageSamplerDescriptor {
                compare: Some(
                    ImageCompareFunction::Always
                ),
                ..ImageSamplerDescriptor::default()
            }
        );

        // 作成した深度テクスチャをアセットサーバーに登録し、GPU アップロード。
        // `images.add(depth_image)` で `Handle<Image>` が返り、`DemoDepthTexture`
        // に包んでリソースとして返す。
        // これにより `DemoDepthTexture` がレンダーワールドで利用可能になる。
        DemoDepthTexture(
            images.add(depth_image)
        )

        // ※この処理は CPU 側で Image オブジェクトを作り、アセットサーバーを
        // 経由して GPU にアップロードする流れ（CPU→GPU 転送）。
    }

}

/// `ExtractResource<RenderApp>` の実装。
///
/// `DemoDepthTexture` をメインワールドからレンダーワールド（RenderApp）へ
/// 抽出（Extract）するためのトレイト実装。
///
/// `ExtractResourcePlugin::<DemoDepthTexture>::default()` により、この抽出処理が
/// `ExtractSchedule` に自動登録され、毎フレームメインワールドの値が
/// レンダーワールドへコピーされます。
///
/// `copy_depth_texture_system` はレンダーワールドで実行されるため、
/// メインワールドの `DemoDepthTexture` をそのまま参照できず、この抽出が必須。
impl ExtractResource<RenderApp> for DemoDepthTexture {

    // 抽出元（ソース）の型。ここでは `DemoDepthTexture` 自身。
    type Source = Self;

    // メインワールドのソース値からレンダーワールド用の値を生成。
    // `Handle<Image>` は `Clone` でハンドル（内部 ID）を複製するだけで
    // テクスチャ実体は複製されないため、軽量な操作。
    fn extract_resource(source: &Self::Source) -> Self {

        // 参照外しして `clone()`。ハンドルの複製のみで、テクスチャデータ自体は
        // 共有されるため非効率にはならない。
        (*source).clone()

    }

}
