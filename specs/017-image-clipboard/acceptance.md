# 验收记录：跨机器图片剪贴板

## 自动化验收

- `cargo check -p roamkey --all-targets`：通过。
- `cargo test -p roamkey-proto -p roamkey-input-event -p roamkey-input-capture -p roamkey-input-emulation`：输入事件、协议、剪贴板监视器和写入测试通过。协议现有标签测试已更新为图片通告占用 43。
- `cargo test -p roamkey --lib`：通过，`roamkey` 的 1122 个单元测试全部通过。
- `cargo test --workspace`：通过，包含工作区单元测试和文档测试。
- `cargo fmt --all` 和 `cargo clippy --workspace --all-targets --all-features -- -D warnings`：通过。
- 图片测试覆盖 2×1 RGBA 事件只报告一次、假剪贴板维度与像素写回、图片通告往返和错误尺寸拒绝。

## 未完成的实机验收

当前环境没有两台已配对的目标电脑，因此微信截图、macOS Universal Clipboard、Windows DIB 和 Linux Wayland/X11 的真实跨机粘贴尚未验证。交付前应在至少一台 macOS 和一台 Windows 之间各做一次双向截图粘贴。
