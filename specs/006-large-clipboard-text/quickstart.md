# Quickstart / 验证指南

1. 单元与集成测试：`cargo test -p roamkey-proto -p input-capture -p input-emulation -p roamkey-i18n -p roamkey`
   - 含真实 TLS 连接上恰好 100 MiB 的双向传输、超 1 字节被拒、三节点转发。
2. 格式与静态检查：`cargo fmt --check`；`cargo clippy --workspace --all-targets --all-features`。
3. 本机多实例联测：`scripts/dev-instance.sh`，独立 HOME、非 4252 端口、dummy 键鼠、`ROAMKEY_FAKE_CLIPBOARD` 假剪贴板。不碰正在使用的漫键和真实剪贴板。
   - 主控 + 两个被控，三者用不同本机地址（同一地址会被当成同一台电脑排除）。
   - 对照 spec 的场景逐条核对 SHA-256、`ROAMKEY_TEST_FILE_LOG` 里的提示类别、日志里没有内容。
