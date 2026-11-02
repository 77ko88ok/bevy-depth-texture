CPU側（Rust/Bevy ECS）で頂点座標を直接計算・更新するアプローチと、GPU側（WESL `@vertex` シェーダー）で計算するアプローチには、**性能・メモリ転送・ゲームロジックとの連携面でそれぞれ全く異なるメリット・デメリット**があります。

開発するゲームやエフェクトの目的に応じて使い分けるための比較とガイドラインを整理して解説します。

---

### 1. GPUシェーダー（WESL `@vertex`）でアニメーションさせる場合

CPUからは「`time`（経過時間）」や「波の高さ・速度（Uniform）」といった最小限の数値だけを毎フレームGPUに送信し、各頂点（`Vertex`）の位置計算はGPUの並列コアで処理します。

#### **利点（メリット）**
1. **圧倒的な高パフォーマンス（CPU負荷がほぼゼロ）**:
   - 頂点数が数万〜数十万個あっても、GPUの何千もの超並列演算器が一瞬で計算します。
2. **VRAM転送の帯域幅（バス帯域）を消費しない**:
   - CPUからGPUへ重いメッシュデータ（全頂点座標の配列）を毎フレーム送信し直す必要がなく、転送するのは `time: f32` などの数バイトだけです。
3. **パラメータ変更が超高速**:
   - 波の速度や振幅のパラメータを1つ書き換えるだけで、一瞬で全頂点の挙動や見た目を変更できます。

#### **欠点（デメリット）**
1. **CPU側（物理・当たり判定・ECS）が変形後の形状を知ることができない**:
   - 頂点の変形はGPUの描画パイプライン内部だけで完結するため、CPU側の物理エンジンやレイキャスト（Raycast）、AABB（バウンディングボックス）は**変形前の元の形状しか認識できません**。
   - *例*: 波打つ水面の上にキャラクターを浮かべたい場合、物理エンジン側では「波の高さ」がわからないため、足場として判定できません。
2. **デバッグの難しさ**:
   - シェーダーコード内では `println!` やブレークポイントによる数値確認ができないため、色や画面の視覚変化でデバッグする必要があります。

---

### 2. CPU側（Rust / Bevy ECSシステム）で頂点を動かす場合

毎フレーム `Update` スケジュールなどのシステムで `Res<Time>` を参照し、`Assets<Mesh>` 内の頂点配列（`vec![Vec3]`）をRustのループ処理で書き換え、VRAMへ再送信します。

#### **利点（メリット）**
1. **CPU側の全システム（物理演算・ゲームロジック・コライダー）と完璧に連動**:
   - 頂点データそのものがRust上で書き換わっているため、変形したメッシュに対して正確な当たり判定、キャラクターの接地計算、レイキャスト判定が行えます。
2. **高度なロジック記述とデバッグの容易さ**:
   - Rustの豊富な標準機能、外部演算ライブラリ、`println!`、VS Codeのデバッガーがそのまま使えます。

#### **欠点（デメリット）**
1. **CPUとGPU転送の強力なボトルネック**:
   - 毎フレーム全頂点をCPUで計算し、さらにその大きなバッファをGPUへアップロード（VRAM書き換え）するため、頂点数が増えると劇的にフレームレートが低下します。

---

### 3. 実践での使い分けガイドライン

| 用途・表現 | 推奨アプローチ | 理由 |
| :--- | :--- | :--- |
| **視覚効果・背景表現**<br>（風に揺れる木や草、布の揺れ、ホログラム、背景の装飾波） | **GPUシェーダー（WESL）** | 当たり判定が不要で、圧倒的な描画パフォーマンスと軽さが求められるため。 |
| **物理やゲームプレイに影響する変化**<br>（プレイヤーが踏んで窪む地形、破壊・変形する壁、地形生成） | **CPU処理（またはGPU+CPUハイブリッド）** | キャラクターの足場や衝突判定に正確な座標情報が必要なため。 |

※**ハイブリッド手法（開発でよく使われるテクニック）**:
水面に浮かぶ船などのゲームでは、「画面上のリアルな波の描画はGPUシェーダー（WESL）で高速に処理し、船が浮かぶための波の高さ判定だけは、CPU側でシェーダーと同じ正弦波（`sin`）計算を行って船の位置を合わせる」という両取りの手法がよく用いられます。

---
ご提示いただいたエラーメッセージについて解説します。

```text
error: cannot find declaration of `VertexOutput`
 |
 = note: in declaration of `vertex` in unknown module
```

---

### エラーの原因

このエラーは、WESL/WGSLシェーダー内で **`VertexOutput` という型（構造体）の宣言またはインポートが見つからない** ことが原因です。

`fn vertex(...) -> VertexOutput` や `fn fragment(in: VertexOutput)` のように、関数の戻り値や引数として `VertexOutput` という名前を使おうとしたものの、以下のいずれかの状態になっているためにGPUシェーダーコンパイラがエラーを出しています。

1. **独自構造体の定義漏れ**:
   頂点シェーダーから距離データ（`distance: f32`）を渡すためにカスタムの `struct VertexOutput { ... }` を作成する際、その構造体の定義を書いていない（あるいはコメントアウトされている）。
2. **Bevy標準インポートの漏れ**:
   Bevy標準の `VertexOutput` を利用しようとしているのに、ファイルの先頭で `import bevy_pbr::render::forward_io::VertexOutput;` を宣言していない。

---

### 修正方法

今回の「頂点シェーダーで距離を計算して渡す」アプローチでは、独自の `distance` フィールドを含める必要があるため、**WESLファイル内に `struct VertexOutput` を明示的に定義する**のが正しい修正方法です。

`assets/shaders/show_depth_texture_material.wesl` を開き、`fn vertex(...)` の**手前**に `struct VertexOutput` の定義を追加してください。

#### 修正コード（全記述例）

```wesl
import bevy_pbr::render::{
    mesh_functions,
    view_transformations::position_world_to_clip,
};
import bevy_pbr::render::view::View;

@group(0) @binding(0) var<uniform> view: View;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> cutoff_depth: f32;

// -----------------------------------------------------------------------------
// 頂点入力構造体
// -----------------------------------------------------------------------------
struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
};

// -----------------------------------------------------------------------------
// 【★ここが不足していました】
// 頂点シェーダーからフラグメントシェーダーへ渡す構造体の定義
// -----------------------------------------------------------------------------
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    // 頂点からカメラまでの距離（メートル）
    @location(1) distance: f32,
};

// -----------------------------------------------------------------------------
// 頂点シェーダー
// -----------------------------------------------------------------------------
@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;

    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    out.world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local, 
        vec4<f32>(vertex.position, 1.0)
    );

    out.clip_position = position_world_to_clip(out.world_position.xyz);

    // カメラと頂点位置の距離計算
    out.distance = length(out.world_position.xyz - view.world_position.xyz);

    return out;
}

// -----------------------------------------------------------------------------
// フラグメントシェーダー
// -----------------------------------------------------------------------------
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dist = in.distance;

    var base_color: vec3<f32>;
    if (dist < cutoff_depth) {
        base_color = vec3<f32>(0.1, 0.7, 1.0); // シアン
    } else {
        base_color = vec3<f32>(1.0, 0.3, 0.1); // オレンジ
    }

    let line_pattern = fract(dist * 1.0);
    if (line_pattern < 0.05) {
        base_color = vec3<f32>(0.0, 0.0, 0.0); // 等高線
    }

    return vec4<f32>(base_color, 1.0);
}
```

---

### チェックポイント
* `struct VertexOutput { ... }` のスペルが、`fn vertex(...) -> VertexOutput` や `fn fragment(in: VertexOutput)` と完全に一致しているか確認してください。
* `struct` の末尾にセミコロン `;` がついていることを確認してください。

この定義を補うことで `VertexOutput` が正しく宣言され、シェーダーのビルドエラーが解消します！