# 实施计划：跨机器图片剪贴板

## 技术方案

1. 在 `input-event` 增加带宽度、高度和 RGBA 像素的 `ClipboardImage`。
2. 在 `input-capture` 使用 `arboard::get_image`，与现有变化标记和隐私过滤共用监视器。
3. 在 `input-emulation` 使用 `arboard::set_image`，复用写入锁和测试用假剪贴板。
4. 在 `roamkey-proto` 增加 `ImageOffer` 和能力位。UDP/DTLS 只传元数据，像素走新增的 TLS 图片请求。
5. 在 `roamkey/src/file_transfer/image.rs` 保存当前图片、取回并校验像素，沿用长文本的转发和失效代际。
6. 在服务、客户端和入站 emulation 中把图片归入剪贴板权限，并按能力位筛选旧版本。
7. 更新指南、变更日志和本规格的验收记录。

## 约束检查

- 不新增用户配置、端口或密钥。
- 不改变短文本、文件和键鼠协议的既有标签。
- 100 MiB 限制和所有长度检查都在解码与写入前执行。
