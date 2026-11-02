**頂点シェーダー（`@vertex`）を使ってカメラと各頂点の距離を計算し、それをフラグメントシェーダーに渡して可視化する手法**は、まさに次のWESL学習ステップとして**最高のアイデア**です！

深度テクスチャのバッファサンプリングを経由せず、頂点シェーダーから直接ワールド空間の物理距離（メートル単位）を渡すことで、GPUのデータフロー（頂点からピクセルへの値の自動補間）を体感しながら直感的に色分けや等高線を表現できます。

---

### なぜこのアプローチ（頂点シェーダーでの距離計算）が優れているのか？

1. **GPUの自動線形補間（Varying / Interpolation）の体感**
   `@vertex` 関数で各頂点（立方体の8つの角・24頂点）で計算した距離（例: 5.0m〜8.0m）は、ポリゴン（面）を描画する際、**GPUのラスタライザによってピクセル間で滑らかなグラデーション状に補間されて** `@fragment` に届きます。
2. **Reversed-Zの非線形性に悩まされない**
   計算される数値が最初から「ワールド空間の物理距離（メートル）」であるため、`cutoff_depth = 6.5`（6.5m）などの指定がそのまま直感通りに機能します。
3. **頂点シェーダー（`@vertex`）とフラグメントシェーダー（`@fragment`）のデータ連携が学べる**
   `VertexOutput` 構造体を介して独自データを渡すWESLの基本構文が身につきます。

---

### WESLシェーダーの具体的な実装コード案

`assets/shaders/show_depth_texture_material.wesl`（または新規作成するカスタムシェーダー）を以下のように記述してみてください。

```wesl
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
@group(0) @binding(0) var<uniform> view: View;

// Group 2 (マテリアル設定)
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> cutoff_depth: f32;

// -----------------------------------------------------------------------------
// 頂点入力構造体
// -----------------------------------------------------------------------------
struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
};

// -----------------------------------------------------------------------------
// 頂点出力 / フラグメント入力構造体
// 頂点シェーダーからフラグメントシェーダーへ渡すデータを定義します
// -----------------------------------------------------------------------------
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    // 【重要】頂点からカメラまでの線形距離（メートル）
    // @location(1) を付与することで、頂点間の値が面上で自動補間されます！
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
```

---

### Rust側（`main.rs`）での設定値の目安

カメラが原点（0.0, 0.0, 0.0）付近にある立方体を数メートル離れた場所から見ている場合、`cutoff_depth` には実際のカメラからの距離（例: **`5.0` 〜 `7.0`** 付近の数値）を渡してあげると、回転する立方体の表面の真ん中にシアンとオレンジの境界線が通り、ハッキリとした等高線が現れます。

```rust
let material = materials.add(ShowDepthTextureMaterial {
    depth_texture: None, // 今回はテクスチャを使わず頂点計算で描画
    cutoff_depth: 6.0,  // 6.0m を境界線に指定
});
```

---
2026-11-02T14:44:23.286549Z ERROR bevy_render::error_handler: Caught rendering error: Validation Error

Caused by:
  In Device::create_bind_group, label = 'ShowDepthTextureMaterial'
    Sampler binding 1 expects comparison = true, but given a sampler with comparison = false

2026-11-02T14:44:23.292814Z ERROR bevy_render::error_handler: Quitting the application due to Validation RenderError

---

このエラーは、GPU（WGPU Validation Layer）が**「パイプライン側が要求しているサンプラーの種類」**と**「実際にアタッチされた画像（Image）のサンプラーの設定」**の間で不一致を検出したために発生しています。

---

### 1. エラーの原因解説

```text
Sampler binding 1 expects comparison = true, but given a sampler with comparison = false
```

* **期待値 (`expects comparison = true`)**:
  Rust側の `ShowDepthTextureMaterial` 構造体で `#[sampler(1, sampler_type = "comparison")]` と宣言されているため、GPUパイプライン（WESL側）は **「深度比較用サンプラー（Comparison Sampler / `sampler_comparison`）」** を期待しています。
* **実際の値 (`given comparison = false`)**:
  しかし、実際に `depth_texture` として渡された `Image` アセット（あるいは `None` の場合にBevyが自動割り当てするフォールバックテクスチャ）のサンプラー設定が **「通常のサンプラー（Standard Filtering Sampler）」** になっています。

そのため、GPUバインドグループ作成時に「比較機能を持つサンプラーを要求されたのに、渡されたのは比較機能がない普通のサンプラーです」と判定され、検証エラーで落ちてしまいます。

---

### 2. 主な発生パターン（どれに該当するかチェック）

今回の頂点距離計算のコード変更に伴い、以下のいずれかが原因となっています。

#### パターンA: `depth_texture` に `None` を渡した場合
`depth_texture: None` とした場合、Bevyは内部でダミーのフォールバックテクスチャを自動割り当てします。しかし、このフォールバックテクスチャのサンプラーは**標準のサンプラー (`comparison = false`)** であるため、`#[sampler(1, sampler_type = "comparison")]` と不一致を起こします。

#### パターンB: `Image` 作成時に比較サンプラーを設定し忘れている場合
独自に `Image` を作成して渡している場合、その `Image` の `sampler` フィールドに `ImageCompareFunction`（比較関数）が明示的に設定されていないと、デフォルトの標準サンプラーとして扱われてエラーになります。

---

### 3. 解決方法（目的別の修正策）

目的に応じて以下のいずれかの修正を行ってください。

---

#### 解決策1：頂点計算メインでサンプラーを使わない場合（一番手軽）
テクスチャサンプリングや深度比較サンプラーを使わず、頂点シェーダーでの距離計算を主目的とする場合は、Rust側とWESL側のサンプラー指定を **通常のサンプラー（`filtering` または `non_filtering`）** に変更するか、不要な属性を削除します。

**1. Rust側 (`src/main.rs`)**:
```rust
#[derive(Clone, Debug, Asset, TypePath, AsBindGroup)]
struct ShowDepthTextureMaterial {
    #[texture(0, sample_type = "depth")]
    // sampler_type を "comparison" から "filtering" (または non_filtering) に変更
    #[sampler(1, sampler_type = "filtering")]
    depth_texture: Option<Handle<Image>>,

    #[uniform(2)]
    cutoff_depth: f32,
}
```

**2. WESLシェーダー側 (`assets/shaders/show_depth_texture_material.wesl`)**:
```wesl
// sampler_comparison から通常の sampler に変更
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var depth_sampler: sampler;
```

---

#### 解決策2：深度テクスチャと比較サンプラーを正しく使いたい場合
深度比較機能（`sampler_comparison`）をそのまま使用したい場合は、生成する `Image` アセットの定義時に **`ImageCompareFunction` を明示的に設定** します。

```rust
// 画像アセット生成時の設定例
let mut image = Image::new_fill(
    Extent3d {
        width: 512,
        height: 512,
        depth_or_array_layers: 1,
    },
    TextureDimension::D2,
    &[0; 4],
    TextureFormat::Depth32Float,
    RenderAssetUsages::default(),
);

// 【重要】比較サンプラーの設定（GreaterEqual や LessEqual など）を付与
image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
    compare: Some(ImageCompareFunction::GreaterEqual),
    ..default()
});

let depth_texture_handle = images.add(image);
```

---

### まとめ

1. **`#[sampler(1, sampler_type = "comparison")]`** は、`Image` 側に `compare: Some(...)` が設定された特別な深度比較用サンプラーを要求します。
2. 頂点距離の可視化実験を行う際は、**`sampler_type = "filtering"`**（通常サンプラー）に切り替えるか、`Image` 生成時に比較関数を設定してあげることでこのエラーが解消します。

発生した新しい検証エラー（Validation Error）の原因と、その解決手順について解説します。

サンプラーのエラーをクリアしたことで、今度は**「テクスチャの型（フォーマット）」の不一致**をGPUが正しく検出してくれた状態です。デバッグが着実に前進しています！

---
2026-11-02T14:57:12.965682Z ERROR bevy_render::error_handler: Caught rendering error: Validation Error

Caused by:
  In Device::create_bind_group, label = 'ShowDepthTextureMaterial'
    Texture binding 0 expects sample type Depth, but was given a view with format Rgba8UnormSrgb (sample type Float { filterable: true })

2026-11-02T14:57:12.970903Z ERROR bevy_render::error_handler: Quitting the application due to Validation RenderError
---



### エラーの原因解説

```text
Texture binding 0 expects sample type Depth, but was given a view with format Rgba8UnormSrgb (sample type Float { filterable: true })
```

このメッセージは、以下のミスマッチを示しています。

* **期待している型 (`expects sample type Depth`)**:
  Rust側の `ShowDepthTextureMaterial` に `#[texture(0, sample_type = "depth")]` と書かれているため、GPUは **「深度専用フォーマット（`Depth32Float` など）」のテクスチャ**が渡されることを期待しています。
* **実際に渡された型 (`format Rgba8UnormSrgb`)**:
  しかし、実際に `depth_texture` フィールドに渡された画像（または `depth_texture: None` の際にBevyが自動補完するデフォルト画像）が、**「通常のカラー画像（`Rgba8UnormSrgb`）」** になっています。

> **なぜ `Rgba8UnormSrgb` になるのか？**
> `depth_texture: None` を指定した場合、Bevyは内部でフォールバック（代用）として **1×1ピクセルの通常の白画像（`Rgba8UnormSrgb`）** を割り当てます。これが `sample_type = "depth"` の期待する型と矛盾してしまうため、WGPUの検証でエラーになりました。

---

### 解決方法（目的別の2つのアプローチ）

目的（「頂点計算メインで試す」か「本物の深度テクスチャを渡す」か）に合わせて修正を行ってください。

---

#### 解決案A：頂点計算（`@vertex`）をメインで試したい場合（推奨）

今回はテクスチャサンプリングを行わず、頂点シェーダーでの距離計算メインで動作確認したい場合は、**Rust側とWESL側のテクスチャ宣言を「通常のカラー画像（`float`）」へ変更**します。これにより、`None` のデフォルト画像が渡されてもエラーにならなくなります。

**1. Rust側 (`src/main.rs`) の修正**:
`sample_type = "depth"` を **`"float"`**（または `"unfilterable_float"`）に変更します。

```rust
#[derive(Clone, Debug, Asset, TypePath, AsBindGroup)]
struct ShowDepthTextureMaterial {
    // sample_type を "depth" から "float" に変更
    #[texture(0, sample_type = "float")]
    #[sampler(1, sampler_type = "filtering")]
    depth_texture: Option<Handle<Image>>,

    #[uniform(2)]
    cutoff_depth: f32,
}
```

**2. WESLシェーダー側 (`assets/shaders/show_depth_texture_material.wesl`) の修正**:
`texture_depth_2d` を通常の **`texture_2d<f32>`** に変更します。

```wesl
// texture_depth_2d から texture_2d<f32> に変更
@group(constants::MATERIAL_BIND_GROUP) @binding(0) 
var depth_texture: texture_2d<f32>;

@group(constants::MATERIAL_BIND_GROUP) @binding(1) 
var depth_sampler: sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(2) 
var<uniform> cutoff_depth: f32;
```

---

#### 解決案B：深度カメラが生成した本物の深度テクスチャを渡す場合

`#[texture(0, sample_type = "depth")]` と `texture_depth_2d` の設定を維持したい場合は、マテリアル生成時に `None` ではなく、**`Depth32Float` フォーマットで作成された本物の深度テクスチャのハンドル** を渡す必要があります。

```rust
// setup関数などでのマテリアル生成時
let show_depth_texture_material = show_depth_texture_materials.add(ShowDepthTextureMaterial {
    // None ではなく、深度カメラの出力用テクスチャハンドルを渡す
    depth_texture: Some(demo_depth_texture.0.clone()), 
    cutoff_depth: 6.0,
});
```

---

### まとめ

* 頂点シェーダー（`@vertex`）での距離計算実験を先に行う場合は、**解決案A（`sample_type = "float"` と `texture_2d<f32>` への変更）** を適用していただくのが最もスムーズです。
* これによりGPUの型バリデーションがすべて通過し、ウィンドウに頂点計算に基づく色分けと等高線が表示されるようになります！