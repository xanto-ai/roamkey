# Research（技术）: 大段文字剪贴板同步

产品与行业研究见 `.specify/discovery/large-clipboard-text/discovery.md`。

- **R1 通道**：用 `roamkey/src/file_transfer/` 的 TLS/TCP。证书互认、撤销时中断、双向发起、空闲超时都已具备，壁纸（`REQ_WALLPAPER_V1`）是同样的扩展方式。放弃：调大 UDP 单包（IP 分片丢一片全丢）、UDP 上自建分块。
- **R2 在服务里怎么表示**：长文字在服务层只以 `ClipboardPayload::TextOffer` 流动，正文以 `Arc` 存在文件通道模块里，与现有 `FileOffer` 对称。这样目标选择、去重、转发、首次进入补发都能沿用，主循环不接触正文。放弃：把 `Text` 改成共享指针后照旧传递，那样每处哈希、比较仍会在主循环上扫 100 MiB。
- **R3 摘要**：SHA-256（`sha2` 已是依赖）。用于校验、去重、避免重复取。标准库 `DefaultHasher` 不保证跨版本稳定，不能上网络。
- **R4 立即取**：接收端收到通告就取，不等粘贴。粘贴键拦截在菜单粘贴和 Linux 上无效，Windows 延迟提供有 30 秒上限。
- **R5 通告可靠性**：DTLS 会丢包，照 `FileDrop` 的做法重复发送、按编号去重。
- **R6 不压缩**：见研究记录 C5。
- **R7 旧版本**：旧版本的能力位没有 L6-01；即使误收到事件号 37 也只会当未知帧忽略。
