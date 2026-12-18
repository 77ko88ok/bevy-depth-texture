use bevy_depth_texture::*;

#[derive(Clone, Debug, Asset, TypePath, AsBindGroup)]
struct ShowDepthTextureMaterial {
    #[texture(0, sample_type = "depth")]
    #[sampler(1, sampler_type = "comparison")]
    depth_texture: Option<Handle<Image>>,
}

#[derive(Clone, Resource)]
struct DemoDepthTexture(Handle<Image>);

fn copy_depth_texture_system(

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
    let Some(demo_depth_image) = image_assets.get(demo_depth_dexture.0.id()) else {
        return;
    };

    // wgpuのCommandEncoder (gpuに実行させる命令リストを記録するビルダオブジェクトを参照
    let command_encoder = ctx.command_encoder();

    // wgpu DeBugGroup API
    // GPUプロファイラーやグラフィックスデバッガーのランタイム上にデバッグ用のグループ名を挿入
    command_encoder.push_debug_group("copy depth to demotexture");

    // wgpu copy_texture_to_texture API
    // GPUメモリ間であるテクスチャから別のテクスチャへ直接ピクセルデータを高速コピーBlit
    comand_encoder.copy_texture_to_texture(

        // コピー元の情報
        TexelCopyTextureInfo {

            // bevyのカメラビューが自動生成・管理している内部の深度テクスチャを参照
            texture: depth_texuter.texture(),

            // コピー対象のミップマッピレベル
            // 基本は一番詳細なレベル0
            mip_level: 0,

            // コピー元の開始オフセットの位置
            origin: Origin3d::default(),

            // textureのどの側面（カラー・深度、ステンシルなど）を対象にするか
            // ここではすべての面を指定
            apect: TextureAspect::All,
        },

        // コピー先の設定
        TexelCopyTextureInfo {

            texture: &demo_depth_dexture.texture,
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

}