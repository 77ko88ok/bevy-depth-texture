use depth_texture_original::*;

use crate::world::DEPTH_TEXTURE_SIZE;

static SHADER_ASSET_PATH: &str = "shaders/show_depth_texture_material_annotated.wesl";


#[derive(Clone, Debug, Asset, TypePath, AsBindGroup)]
pub struct ShowDepthTextureMaterial {
    #[texture(0, sample_type = "depth")]
    #[sampler(1, sampler_type = "comparison")]
    depth_texture: Option<Handle<Image>>,
}

impl Material for ShowDepthTextureMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}

#[derive(Clone, Resource)]
pub struct DemoDepthTexture(Handle<Image>);

pub fn copy_depth_texture_system(

    // ExtractedCamera (メインアプリ・サブアプリの間で同期されたカメラ情報)
    // viewDepthStencilTexutre カメラ固有の深度バッファ
    view: ViewQuery<(&ExtractedCamera, &ViewDepthStencilTexture)>,

    // ユーザー定義の深度テクスチャーハンドル
    demo_depth_texture: Option<Res<DemoDepthTexture>>,

    // GPU上のストレージにアクセス
    image_assets: Res<RenderAssets<GpuImage>>,

    // wgpuのデバイス、キュー、コマンドエンコーダーにアクセス
    mut ctx: RenderContext,

) {

    let Some(demo_depth_texture) = demo_depth_texture else {
        return;
    };

    // Query, ViewQueryのラッパーから内部の参照タプルを取り出す
    let (camera, depth_texture) = view.into_inner();

    // カメラ判定ロジック
    // 深度専用カメラには負の値を設定
    if camera.order >= 0 {
        return;
    }

    // ハンドルID demo_depth_texture.0.id()をキーにしてGPUアセットストレージから実態のGpuImageを取得する
    let Some(demo_depth_image) = image_assets.get(demo_depth_texture.0.id()) else {
        return;
    };

    // wgpuのCommandEncoder (gpuに実行させる命令リストを記録するビルダオブジェクトを参照
    let command_encoder = ctx.command_encoder();

    // wgpu DeBugGroup API
    // GPUプロファイラーやグラフィックスデバッガーのランタイム上にデバッグ用のグループ名を挿入
    // pop_debug_groupが後で必要！！
    command_encoder.push_debug_group("copy depth to demotexture");

    // wgpu copy_texture_to_texture API
    // GPUメモリ間であるテクスチャから別のテクスチャへ直接ピクセルデータを高速コピーBlit
    command_encoder.copy_texture_to_texture(

        // コピー元の情報
        TexelCopyTextureInfo {

            // bevyのカメラビューが自動生成・管理している内部の深度テクスチャを参照
            texture: depth_texture.texture(),

            // コピー対象のミップマッピレベル
            // 基本は一番詳細なレベル0
            mip_level: 0,

            // コピー元の開始オフセットの位置
            origin: Origin3d::default(),

            // textureのどの側面（カラー・深度、ステンシルなど）を対象にするか
            // ここではすべての面を指定
            aspect: TextureAspect::All,
        },

        // コピー先の設定
        TexelCopyTextureInfo {

            texture: &demo_depth_image.texture,
            mip_level: 0,
            origin: Origin3d::default(),
            aspect: TextureAspect::All,

        },

        // コピーする領域の大きさ
        Extent3d {
            width: DEPTH_TEXTURE_SIZE,
            height: DEPTH_TEXTURE_SIZE,
            depth_or_array_layers: 1,
        },
    );

    // コピー抜けでエラー　重要！！
    // push_debug_groupで開始したデバッググループのスコープを閉じる
    command_encoder.pop_debug_group();

}

pub fn spawn_plane(

    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    show_depth_texture_materials: &mut Assets<ShowDepthTextureMaterial>,
    demo_depth_texture: &DemoDepthTexture,

) {

    let plane_handle = meshes.add(
        Plane3d::new(
            Vec3::Z,
            Vec2::splat(2.0)
        )
    );

    let show_depth_texture_material = show_depth_texture_materials.add(
        ShowDepthTextureMaterial {
            depth_texture: Some(demo_depth_texture.0.clone())
        }
    );

    commands.spawn(
        (
            Mesh3d(plane_handle),
            MeshMaterial3d(show_depth_texture_material),
            Transform::from_xyz(10.0, 4.0, 0.0).with_scale(Vec3::splat(2.5))

        )
    );

}




// リソース初期化
impl FromWorld for DemoDepthTexture {

    fn from_world(world: &mut World) -> Self {

        // メインワールドからアセットを取得
        let mut images = world.resource_mut::<Assets<Image>>();

        // レンダリングワールド用のアセットを作成
        let mut depth_image = Image::new_uninit(

            Extent3d {
                width: DEPTH_TEXTURE_SIZE,
                height: DEPTH_TEXTURE_SIZE,
                depth_or_array_layers: 1,
            },

            TextureDimension::D2,

            TextureFormat::Depth32Float,

            RenderAssetUsages::default(),

        );

        // 深度テクスチャのサンプリング設定
        depth_image.sampler = ImageSampler::Descriptor(
            ImageSamplerDescriptor {
                compare: Some(
                    ImageCompareFunction::Always
                ),
                ..ImageSamplerDescriptor::default()
            }
        );

        // 作成した深度テクスチャをアセットサーバーに登録・GPUアップロード
        // ハンドルを作成
        // let depth_image_handle = images.add(depth_image);

        // ハンドルを追加
        // DemoDepthTexture(depth_image_handle)

        // 最後の処理は次ではだめだろうか？
        // いけたっぽい：変数削減 コンパイルするから一緒か？
        DemoDepthTexture(
            images.add(depth_image)
        )

        // 課題：つまりこの処理はCPU→GPU？
        // GPU内で転送して完結できないだろうか？

    }
}

impl ExtractResource<RenderApp> for DemoDepthTexture {
    
    type Source = Self;
    
    fn extract_resource(source: &Self::Source) -> Self {

        // 参照外してcloneするのは非効率的なようにみえるが、この処理が必須なのはなぜか
        (*source).clone()

    }

}