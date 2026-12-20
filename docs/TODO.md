# TODO

- [x] モジュール分割
    - [x] cube
    - [x] camera
        - [x] draw_camera_gizmo
        - [x] move_camre
        - [x] SphericalCoordinates -> world? -> cameraしか使わないのでcameraで
    - [x] world
    - [x] render
- [x] モジュール整合性チェック
- [x] cargo run
    - [x] debug: command_encoder.pop_debug_group();が抜けていた
- [ ] DemoDepthTextureをGPUで生成する
    - [x] Nemotron相談
    - [ ] gpu_depth_textureを確認する


# TO LEARN
- show_depth_texture_materialとshow_depth_texture_materialsの単数形と複数形がわかりづらい。rustでは一般的なのだろうか。
- .into()
- Vec3::Y, Vec3::Z
- RenderTarget