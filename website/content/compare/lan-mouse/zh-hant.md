---
title: 漫鍵與 Lan Mouse 比較
description: 漫鍵是 Mousehop 的修改版，而 Mousehop 是 Lan Mouse 的衍生版本。兩個程式有哪些共通點、哪裡不同，以及哪一個適合哪種桌面。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份比較的標題，旁邊是漫鍵標誌
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

漫鍵和 Lan Mouse 有共同的根源：漫鍵是 Mousehop 的修改版，而 Mousehop 本身是 lan-mouse 的衍生版本[^roamkey]。漫鍵與這兩個專案沒有隸屬關係，也未獲其背書，且無法與它們連線。主要的差別在於在那之上加了什麼。漫鍵會自己找到電腦、讓任意數量的電腦排列在畫布上，並同步剪貼簿文字和檔案；Lan Mouse 則有數個 Linux 發行版的套件，目前還不支援剪貼簿[^lmreadme]。Lan Mouse 適合想用原始專案的人，尤其是在 Linux 上。漫鍵適合 Mac 與 Windows PC 混用、又需要複製貼上的桌面。

## 兩者的共通點

兩者都是依 GPL 第 3 版授權的自由軟體[^lmlicense]。兩者都以 DTLS 加密鍵盤和滑鼠操作，Lan Mouse 的 README 也附有和漫鍵使用指南相同的說明：目前還沒有針對時間旁路攻擊的防護措施[^lmreadme]。兩者列出相同的 Linux 桌面環境，而且在兩者中，X11 下的 Linux 電腦都只能當接收端[^lmreadme]。兩者都有命令列介面和背景模式[^lmreadme]。

## 並排比較

| | 漫鍵 | Lan Mouse |
| --- | --- | --- |
| 價格與授權 | 免費。GPL-3.0-or-later。 | 免費且開放原始碼。授權檔案是 GNU GPL 第 3 版[^lmlicense]，`Cargo.toml` 寫明 `GPL-3.0-or-later`[^lmcargo]。 |
| 作業系統 | macOS 15 或更新版本（Apple 晶片）和 64 位元 Windows 10 或更新版本有安裝程式。Linux 需從原始碼建置：GNOME 45 或更新版本、KDE Plasma 6.1 或更新版本，以及多數以 wlroots 為基礎的合成器。在 X11 下，Linux 電腦可以被控制，但不能控制其他電腦。 | GNOME >= 45；KDE Plasma >= 6.1；多數以 wlroots 為基礎的合成器，包括 Sway (>= 1.8)、Hyprland 和 Wayfire；Windows；macOS。X11 只有輸入模擬，所以只能當接收端。README 指出 macOS 版 App 沒有經過 Apple 公證。它也提到另一位作者做的、適用於 Android 和 iOS 的概念驗證 App，可以當作遙控器使用[^lmreadme]。Windows 和 macOS 的最低版本：尚未查證。 |
| 帳號或特殊硬體 | 不需要帳號。主控端是接著鍵盤和滑鼠的電腦。 | 是否需要帳號：尚未查證。設定連線的方式，是在介面中用 **Authorize** 授權另一台電腦的憑證指紋[^lmreadme]。 |
| 剪貼簿與檔案 | 單次最多 4 KiB 的純文字。macOS 和 Windows 上的檔案和資料夾（Windows 上是新功能，還需要更多測試；Linux 尚未支援）。圖片和格式化文字不會同步。 | 尚不支援剪貼簿："Clipboard support" 是 README 路線圖上尚未完成的項目[^lmreadme]。檔案傳輸：尚未查證；README 沒有提到。 |
| 加密 | 一律開啟：鍵盤和滑鼠操作使用 DTLS，檔案使用 TLS。 | 所有網路流量都經過加密，使用 WebRTC.rs 的 DTLS 實作[^lmreadme]。 |
| 設定 | 在接著鍵盤和滑鼠的電腦上點選**設為主控端**。其他電腦會自己被找到；對每一台點選**允許**。把圖塊拖到任何一側，數量不限。以 IP 位址新增電腦是備用方式。 | 在介面中點選 **Add**，輸入另一台電腦的主機名稱；接收的電腦授權指紋。設定檔 `$XDG_CONFIG_HOME/lan-mouse/config.toml` 有左、右、上、下四個位置。有命令列介面和背景模式 `lan-mouse daemon`。防火牆必須開放 UDP 連接埠 4242，或你選擇的連接埠[^lmreadme]。自動探索：尚未查證。 |
| 維護 | 0.19.0 版於 2026-12-22 發布，是第一個公開版本。 | 在 2026-12-24 的 15:23 UTC，GitHub 上的最新版本是 v0.11.0，發布於 2026-06-12[^lmlatest]；再之前的 v0.10.0 則是 2024-11-07 的版本[^lmreleases]。儲存庫還有一個標籤 v0.12.0[^lmtags]，它位於一個 2026-12-24、12:48 UTC 的提交上，提交訊息是 "chore: Release"[^lmcommits]，而 crates.io 顯示 0.12.0 是最新的穩定版本[^lmcrates]。當時 GitHub 上的版本清單中沒有 v0.12.0[^lmreleases]。儲存庫沒有封存，最後一次推送是 2026-12-24[^lmrepo]。 |

## 什麼時候 Lan Mouse 是更好的選擇

- **你想要 Linux 的套件。** Lan Mouse 在 Arch 的官方儲存庫、nixpkgs 和 Fedora 的 Terra 儲存庫中都有，在 Windows 上也可以用 winget 安裝[^lmreadme]。漫鍵目前還沒有 Linux 套件，需從原始碼建置。
- **Linux 是你的主要系統。** Lan Mouse 涵蓋許多 Linux 桌面環境，特別是 Sway 和 Hyprland 這類以 wlroots 為基礎的合成器，它的 README 也說明了 systemd 服務[^lmreadme]。漫鍵列出相同的桌面環境，但它較新的部分在那裡有限制：Linux 尚未支援複製檔案，排列多台電腦也尚未在 Linux 上測試。
- **你想要原始專案。** Lan Mouse 是這份程式碼的起點，而且它的儲存庫在我們查證的當天，有一個新標籤 v0.12.0，位於當天的一個提交上[^lmtags][^lmcommits]。漫鍵的存在，要歸功於那些成果。
- **你不需要共用剪貼簿。** 如果你只想移動游標和打字，Lan Mouse 做得到，而且所有流量都經過加密[^lmreadme]。

## 什麼時候漫鍵是更好的選擇

- **你想在電腦之間複製貼上。** 漫鍵同步剪貼簿文字（單次最多 4 KiB），並在 macOS 和 Windows 之間複製檔案和資料夾。在 Lan Mouse 中，剪貼簿支援仍是路線圖上尚未完成的項目[^lmreadme]。
- **你不想輸入主機名稱。** 在漫鍵中，主控端會自己在區域網路上找到其他電腦，而新的電腦在你點選**允許**之前什麼也收不到。
- **你想自由擺放電腦。** 漫鍵有一塊畫布，你可以把圖塊拖到任何一側，游標也可以連續越過好幾台電腦。Lan Mouse 的設定檔有四個位置：左、右、上和下[^lmreadme]。
- **你使用 Mac。** 漫鍵的 macOS App 以 Developer ID 簽署並經 Apple 公證。Lan Mouse 的 README 指出它的 macOS App 沒有公證[^lmreadme]。
- **你想要你的語言的介面。** 漫鍵有 18 種語言，切換時不需要重新啟動。

## 如何換用

漫鍵無法與 lan-mouse 連線，所以每台電腦要同時更換[^roamkey]。

1. 在所有電腦上安裝漫鍵：[下載頁面](/download/)有安裝程式，Linux 見[從原始碼建置](/docs/building-from-source/)。
2. 在接著鍵盤和滑鼠的電腦上點選**設為主控端**，再對其他每一台點選**允許**；見[開始使用](/docs/getting-started/)。

漫鍵使用它自己的連接埠，預設為 4252：UDP 用於輸入，相同編號的 TCP 用於檔案。如果你手動建立過防火牆規則，請檢查那條規則。[在 Linux 上使用漫鍵](/guides/roamkey-on-linux/)更詳細地說明 Linux，[總覽](/compare/software-kvm-overview/)則有其他程式。

[^roamkey]: 漫鍵 0.19.0 版的 README，"Credits and license" 一節，<https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>。
[^lmreadme]: Lan Mouse 儲存庫，README，<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouse 儲存庫，授權檔案，<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^lmcargo]: Lan Mouse 儲存庫，`Cargo.toml`，<https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>。
[^lmlatest]: GitHub 介面，Lan Mouse 的最新版本，<https://api.github.com/repos/feschber/lan-mouse/releases/latest>。
[^lmreleases]: GitHub 介面，Lan Mouse 的版本，<https://api.github.com/repos/feschber/lan-mouse/releases>。
[^lmtags]: GitHub 介面，Lan Mouse 的標籤，<https://api.github.com/repos/feschber/lan-mouse/tags>。
[^lmcommits]: GitHub 介面，Lan Mouse 的提交，<https://api.github.com/repos/feschber/lan-mouse/commits>。
[^lmcrates]: crates.io 介面，crate lan-mouse，<https://crates.io/api/v1/crates/lan-mouse>。
[^lmrepo]: GitHub 介面，Lan Mouse 儲存庫，<https://api.github.com/repos/feschber/lan-mouse>。
