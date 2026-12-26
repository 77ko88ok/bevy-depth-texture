// ============================================================================
// assets/shaders/show_depth_texture_material_annotated_2.wesl
// made for learning Bevy 0.20 depth-to-texture example
//
// Bevy 0.20 対応。WESL (WebGPU ES-like Language) シェーダー
// `show_depth_texture_material.wesl` を、BevyのRust側APIとの関連を
// 詳しく解説した注釈付きファイルです。
//
// このファイルは既存の `show_depth_texture_material_annotated.wesl` と
// 同一のシェーダー処理（動作）を持ちます。コメント量を増やし、
// 「WESLのどの構文が、Rust側のどのBevy API／マクロに対応するか」を
// 重点的に解説しています。
//
// ビルドには `render_annotated.rs` 内の `SHADER_ASSET_PATH` で参照される
// ため、実際に使用する場合はそちらのパスをこのファイルに差し替えて
// ください。元の `.wesl` はそのまま残し、比較・参照用として保持します。
//
// 関連ドキュメント:
//   - docs/doc-md/wesl/wesl.md              (WESL の概要・インポート・パッケージ)
//   - docs/doc-md/wesl_core/wesl_core.md    (wesl_core マクロ・パッケージ仕組み)
//   - docs/doc-md/bevy_shader/shader.md     (bevy_shader::Shader, ShaderRef 等)
//   - docs/doc-md/wgsl_types/wgsl_types.md  (WGSL の型・ビルトイン関数)
//   - src/render_annotated.rs               (ShowDepthTextureMaterial の AsBindGroup 定義)
// ============================================================================

// ----------------------------------------------------------------------------
// 1. 頂点シェーダー出力構造体のインポート
// ----------------------------------------------------------------------------
//
// Bevy の PBR レンダリングパイプラインで定義されている頂点シェーダーの
// 出力構造体 `VertexOutput` をインポートします。
//
// これは Rust側では `bevy_pbr::render::forward_io::VertexOutput` に相当する
// WGSL/WESL 構造体で、頂点シェーダーからフラグメントシェーダーへ
// 補間されて渡されるデータ（UV座標 `uv`、クリップ空間座標 `clip_position` 等）を
// 定義しています。
//
// このサンプルではフラグメントシェーダーで `input.uv`（UV座標）を使用して
// 深度テクスチャ上のサンプリング位置を計算するため、このインポートが
// 必要です。
import bevy_pbr::render::forward_io::VertexOutput;

// ----------------------------------------------------------------------------
// 2. マテリアルのバインドグループ定義 (group 2)
// ----------------------------------------------------------------------------
//
// Bevy のカスタムマテリアル (`AsBindGroup` 派生マクロ) は、マテリアルの
// リソース（テクスチャ・サンプラー・ユニフォームなど）を「バインドグループ 2」
// に配置します。WESL側ではこれを `constants::MATERIAL_BIND_GROUP` で参照します。
//
// `constants::MATERIAL_BIND_GROUP` は Bevy 内部で定義された定数で、
// 通常は数値 `2` に展開されます。これは Rust側の `show_depth_texture_material_annotated.rs`
// で `#[derive(AsBindGroup)]` をつけた `ShowDepthTextureMaterial` が、
// 内部的に `@group(2)` バインドグループを使用することに対応します。
//
// つまり:
//   Rust側: #[derive(AsBindGroup)] on ShowDepthTextureMaterial
//   WESL側: @group(constants::MATERIAL_BIND_GROUP)  (@group(2) と同等)
//   の対応関係になります。

// --- バインドスロット 0: 深度テクスチャ ---
//
// @group(constants::MATERIAL_BIND_GROUP) @binding(0)
//   → バインドグループ 2、スロット 0 にテクスチャリソースをバインド。
//   → Rust側 `ShowDepthTextureMaterial.depth_texture` の
//     `#[texture(0, sample_type = "depth")]` と対応。
//
// `texture_depth_2d` は WGSL の「2D 深度テクスチャ」型。
// 深度値（0.0〜1.0 の浮動小数点）を格納したテクスチャを参照する。
// 色テクスチャ (`texture_2d<f32>`) とは別の型であり、
// `sample_type = "depth"` (比較サンプリング用) や `textureLoad` (直接ロード)
// でアクセスする。
//
// Rust側: #[texture(0, sample_type = "depth")] depth_texture: Option<Handle<Image>>
//   → WESL側: @group(2) @binding(0) var depth_texture: texture_depth_2d;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var depth_texture: texture_depth_2d;

// --- バインドスロット 1: 比較サンプラー ---
//
// @group(constants::MATERIAL_BIND_GROUP) @binding(1)
//   → バインドグループ 2、スロット 1 にサンプラーリソースをバインド。
//   → Rust側 `ShowDepthTextureMaterial.depth_texture` の
//     `#[sampler(1, sampler_type = "comparison")]` と対応。
//
// `sampler_comparison` は「比較サンプラー」型。深度テクスチャを
// `textureSampleCompare` (深度比較サンプリング) で読む際に使用する。
//
// ※本シェーダーでは実際には `textureLoad` (サンプラーを介さない直接ロード)
// を使用しているため、`depth_sampler` 変数はコード上で参照されません
// (未使用)。しかし WESL/WGSL ではバインドグループに登録するリソースを
// すべて宣言する必要があるため、Rust側の `#[sampler(1, ...)]` と
// 対応付けて宣言しておく必要があります。
//
// Rust側: #[sampler(1, sampler_type = "comparison")] (同一フィールドの sampler)
//   → WESL側: @group(2) @binding(1) var depth_sampler: sampler_comparison;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var depth_sampler: sampler_comparison;

// ----------------------------------------------------------------------------
// 3. フラグメントシェーダーエントリポイント
// ----------------------------------------------------------------------------
//
// `@fragment` 属性は、この関数が「フラグメントシェーダー」(ピクセルシェーダー)
// のエントリポイントであることを宣言します。
//
// これは Rust側 `Material::fragment_shader() -> ShaderRef` が返すシェーダーの
// フラグメントエントリポイントに対応します。Bevy はこの関数を
// フラグメントシェーダーとしてパイプラインに組み込みます。
//
// `input: VertexOutput`
//   → 頂点シェーダーから補間されて渡された入力データ。`input.uv` に
//     0.0〜1.0 の正規化UV座標が含まれます。
//
// `-> @location(0) vec4<f32>`
//   → 戻り値は `vec4<f32>` (RGBA)。`@location(0)` はレンダーターゲットの
//     カラーアタッチメント 0 番 (通常はスワップチェーン/ウィンドウ出力)
//     に色を書き出すことを指定します。
@fragment
fn fragment(input: VertexOutput) -> @location(0) vec4<f32> {
    // ------------------------------------------------------------------------
    // 4. テクセル座標（整数ピクセル位置）の計算
    // ------------------------------------------------------------------------
    //
    // `textureDimensions(depth_texture)`
    //   → WGSL ビルトイン関数。バインドされた `depth_texture` の解像度を
    //     `vec2<u32>` (幅, 高さ) で返します。
    //   → `.xy` で幅・高さのコンポーネントを取り出し、`vec2<f32>` にキャスト。
    //
    // `input.uv * ...`
    //   → UV座標 (0.0〜1.0) にテクスチャ解像度を掛け合わせることで、
    //     「何ピクセル目か」という実座標 (テクセル座標) を浮動小数点で計算。
    //
    // `vec2<i32>(...)`
    //   → `textureLoad` は整数座標 (`i32`) を要求するため、浮動小数点座標を
    //     `i32` の2次元整数ベクトルに変換 (小数部分は切り捨て)。
    //
    // 結果として `st` は深度テクスチャ上の整数ピクセル座標になります。
    let st = vec2<i32>(input.uv * vec2<f32>(textureDimensions(depth_texture).xy));

    // ------------------------------------------------------------------------
    // 5. 深度値の読み込みとカラー化
    // ------------------------------------------------------------------------
    //
    // `textureLoad(depth_texture, st, 0)`
    //   → WGSL ビルトイン関数。サンプラー (フィルタリング/比較ロジック) を
    //     介さずに、指定した整数ピクセル座標 `st` とミップレベル `0` の
    //     テクセル値を直接フェッチ (ロード) します。
    //   → `texture_depth_2d` に対しては `vec4<f32>` を返し、`.x` に深度値
    //     (0.0〜1.0) が格納されています (`.y`, `.z`, `.w` は 0 または未定義)。
    //
    // 重要: ここでは `depth_sampler` (比較サンプラー) は使わず、
    //       `textureLoad` で直接生の深度値を取得しています。
    //       そのため `sampler_comparison` は宣言のみで未使用となります。
    //
    // `vec3(textureLoad(depth_texture, st, 0))`
    //   → `vec4<f32>` (深度値を x に持つ) を `vec3<f32>` に変換。
    //     WGSL のベクトル縮小変換により、最初の3要素 (x, y, z) が取り出され、
    //     深度値が R, G, B のすべてに複製されるのでグレースケールになります。
    //
    // `vec4(..., 1.0)`
    //   → RGB にアルファ値 1.0 (不透明) を付与し、最終的な `vec4<f32>` (RGBA)
    //     を構築してフラグメント出力として返します。
    return vec4(vec3(textureLoad(depth_texture, st, 0)), 1.0);
}

// ============================================================================
// 補足: Rust側との対応表 (ShowDepthTextureMaterial)
// ============================================================================
//
// Rust側 (render_annotated.rs)                      WESL側 (本ファイル)
// -------------------------------------------------- ------------------------
// #[derive(AsBindGroup)]                             @group(2) ... @binding(...)
// #[texture(0, sample_type = "depth")]               @binding(0) var depth_texture: texture_depth_2d;
// #[sampler(1, sampler_type = "comparison")]         @binding(1) var depth_sampler: sampler_comparison;
// Material::fragment_shader()                        @fragment fn fragment(...)
// SHADER_ASSET_PATH ("..._annotated.wesl")           ファイル本体
//
// コンパイルパイプライン:
//   WESL ソース → (wesl コンパイラ) → WGSL → (naga) → wgpu シェーダーモジュール
//   → Bevy レンダーパイプラインに組み込まれ、MaterialPlugin により適用される。
// ============================================================================
