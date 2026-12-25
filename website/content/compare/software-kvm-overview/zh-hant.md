---
title: "軟體 KVM 程式比較：漫鍵與其他九個"
description: 一張表格比較漫鍵、Synergy、Deskflow、Input Leap、Barrier、Lan Mouse、Mouse Without Borders、Logitech Flow、Universal Control 和 ShareMouse。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 這份總覽的標題，旁邊是漫鍵標誌
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

這一頁涵蓋十種讓一套鍵盤滑鼠在多台電腦上運作的方式。它們的差別在於可以在哪些系統上執行、價格多少，以及如何設定。表格把它們並排比較，後面的段落則說明哪一個適合哪種桌面。關於漫鍵以外的每個程式，每項說明在註腳中都有出處，資料讀取於 2026-12-24。當廠商頁面沒有回答某個問題時，表格會寫「尚未查證」。

![漫鍵：三台電腦配三個鍵盤和三個滑鼠；其中兩組離開了桌面，剩下的一組就足以供三台電腦使用](/media/one-desk.webp)

## 所有程式一覽表

每個名稱都連到一頁完整的比較。

| 程式 | 價格與授權 | 作業系統 | 帳號或特殊硬體 | 剪貼簿與檔案 | 加密 | 設定 | 維護 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 漫鍵 | 免費；GPL-3.0-or-later | macOS、Windows、Linux（Wayland；X11 下只能被控制） | 不需要帳號 | 單次最多 100 MiB 的文字；macOS 和 Windows 上的檔案；沒有圖片 | 一律開啟 | 自動找到，再拖到對應的位置 | 0.19.2，2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | 付費，依產品和方案而定；Synergy 3 從 $49 到 $69，一次付費，為 2026-12-24 顯示的美元價格；2026-12-25 也向部分訪客提供每月 $5 的訂閱[^spurchase] | Windows、macOS、Linux[^sfeatures] | 個人授權在程式第一次啟動時啟用[^spurchase]；Synergy 4 Dragon 在搶先體驗期間不需要啟用[^sfeatures] | 文字和圖片；只有 Synergy 4 Dragon 的 Plus 和 Max 有檔案傳輸[^sfeatures] | TLS 視方案而定；Synergy 1 Basic 和 Synergy 3 Lite 沒有[^sfeatures] | Synergy 3 和 Synergy 4 Dragon 有自動探索；Synergy 1 要輸入 IP 位址[^sfeatures] | Synergy 1 v1.22.5、Synergy 3 v3.9.1、Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | 免費；GPL-2.0 附 OpenSSL 例外條款[^dreadme] | Windows、macOS、Linux、FreeBSD[^dreadme] | 尚未查證 | 剪貼簿共用[^dreadme]；檔案：尚未查證 | TLS，預設開啟[^dreadme] | 在用戶端輸入伺服器的位址[^dconfig]；沒有自動探索[^dforks] | v1.27.0，2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | 免費；GNU GPL 第 2 版，附 OpenSSL 例外[^illicense] | Windows 10 和 11、macOS 10.12 和更新版本、Linux、FreeBSD、OpenBSD[^ilreadme] | 尚未查證 | 剪貼簿共用，在 Linux 的 Wayland 下不行[^ilreadme] | 尚未查證 | 把螢幕拖到網格上；在用戶端輸入伺服器的位址[^ilreadme] | 儲存庫已於 2026 年 7 月 26 日封存[^ilreadme]；v3.0.3，2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | 免費；GNU GPL 第 2 版，附 OpenSSL 例外條款[^blicense] | Windows 7、8、8.1、10 和 11、macOS、Linux、FreeBSD、OpenBSD；不支援 Wayland[^breadme] | 尚未查證 | 剪貼簿共用[^breadme] | 自 v2.4.0 起為命令列上的預設值[^b240] | 把螢幕拖到網格上；在用戶端輸入伺服器的位址[^breadme] | v2.4.0 的發行說明指出已不再維護[^b240]；v2.4.0，2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | 免費；GNU GPL 第 3 版[^lmlicense] | Linux（GNOME、KDE Plasma、以 wlroots 為基礎的合成器）、Windows、macOS；X11 只能當接收端[^lmreadme] | 帳號：尚未查證 | 尚不支援剪貼簿[^lmreadme] | 所有流量，使用 DTLS[^lmreadme] | 輸入主機名稱，授權指紋[^lmreadme] | v0.12.0，2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | 免費，屬於 Microsoft PowerToys 的一部分[^pt]；MIT 授權[^ptlicense] | Windows 11，或 Windows 10 2004 版或更新版本；需求只列出 Windows[^ptinstall] | 帳號：尚未查證；最多 4 台電腦[^mwb] | 剪貼簿；一次一個檔案，最大 100 MB[^mwb] | 尚未查證 | 手動輸入電腦名稱和安全金鑰[^mwb] | PowerToys v0.103.3551，2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | 價格：尚未查證；需要相容 Flow 的 Logitech 滑鼠[^flow] | Windows 10 和更高版本、macOS 14 和更高版本[^flow]；沒有 Linux[^lplus] | 支援 Flow 的 Logitech 滑鼠[^flow]；最多 3 台電腦[^lplus] | 以複製與貼上傳輸文字、圖片和檔案[^flow] | 依一篇關於早期 Logitech Options 軟體的文章，有加密[^lold]；Logi Options+：尚未查證 | 同一篇文章指出，與同一支滑鼠配對的電腦會被自動找到[^lold] | 版本：尚未查證；支援文章編輯於 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | 屬於 macOS 和 iPadOS 的一部分；支援頁面沒有提到價格[^uc] | macOS Monterey 12.4 或更新版本、iPadOS 15.4 或更新版本；只有 Mac 和 iPad[^uc] | 每台裝置都使用同一個 Apple 帳號；最多 3 台裝置[^uc] | 複製內容；在裝置之間拖放[^uc] | 尚未查證 | 把游標推過螢幕邊緣[^uc] | 系統功能；支援頁面沒有給它自己的版本號碼[^uc] |
| [ShareMouse](/compare/sharemouse/) | 供個人使用的免費版[^smhome]；付費版 Standard 和 Professional[^smshop]，價格：尚未查證 | Windows 10/11、macOS 14-15、26-27[^smdl]；沒有 Linux[^smfaq] | 帳號：尚未查證；2 台電腦，Professional 最多 9 台[^smshop] | 付費版：格式化文字、點陣圖、檔案和資料夾[^smfeatures]；Free 版：沒有[^smshop] | 設定密碼後使用 AES 128[^smnet]；只有付費版[^smshop] | 區域網路上的其他安裝會被自動加入[^smnet] | 7.0.33，發布於 12/15/2026[^smdl] |

價格是從美國的網路讀取的，在其他地區可能不同。Synergy 有三個產品，各有不同方案[^sfeatures]，ShareMouse 有三個版本[^smshop]，所以一個儲存格無法涵蓋所有情況；連結的頁面會為每項說明標明產品、方案或版本。

## 哪一個適合誰

- **只有 Mac 和 iPad，使用同一個 Apple 帳號，三台或更少的裝置：** Universal Control。它是 macOS 和 iPadOS 的一部分，並支援 iPad[^uc]。
- **只有 Windows PC，四台或更少：** Mouse Without Borders，它是 Microsoft PowerToys 的一部分[^mwb]。
- **在 Windows 和 macOS 上，有支援 Flow 的 Logitech 滑鼠和鍵盤：** Logitech Flow，它是 Logi Options+ App 的功能[^flow]。
- **需要有客戶支援的公司，或有優先支援以及協助在許多電腦上安裝的商業授權：** Synergy[^sdeskflow]。
- **要在許多系統上使用免費、開放原始碼的程式，包括 FreeBSD 和 Intel 版 Mac，或是電腦已經在執行相關程式：** Deskflow，它與 Input Leap、Barrier 和 Synergy 1 在網路上相容[^dreadme]。
- **想要發行版提供的 Linux 套件，而且不需要共用剪貼簿：** Lan Mouse[^lmreadme]。
- **在 Windows 和 macOS 上，想在剪貼簿中放格式化文字和圖片，而且可以接受付費版：** ShareMouse[^smfeatures]。
- **已經安裝了 Input Leap 或 Barrier，而且符合你的需求：** 你可以繼續使用，但請先閱讀 Input Leap 的封存公告[^ilreadme]和 Barrier 的維護說明[^b240]。
- **Mac、Windows PC 和 Wayland Linux 桌面混用，免費、加密一律開啟、也不用輸入位址：** 漫鍵。

![漫鍵主控端視窗：中間是一台 Mac，周圍連著四台電腦，其中兩台是 Windows，一台是 Linux，另一台是 Mac](/media/window-cross.en.webp)

## 漫鍵不適合的情況

漫鍵並不適合每一種桌面，最好在安裝之前就知道這一點。

- 沒有手機或平板的版本。
- 圖片和格式化文字不會同步；剪貼簿能帶的是純文字和檔案。
- 在 X11 下，Linux 電腦可以被控制，但不能當主控端。
- 目前沒有 Linux 套件，也沒有 Intel 版 Mac 的安裝程式；兩者都需要從原始碼建置。
- Linux 尚未支援複製檔案，在 Windows 上則是新功能，還需要更多測試。
- 漫鍵不會自動更新。

完整的清單見[系統支援](/docs/os-support/)。如果你對這個概念本身還很陌生，請從[什麼是軟體 KVM？](/guides/what-is-a-software-kvm/)開始。要試用漫鍵，請前往[下載頁面](/download/)。

[^rk]: 漫鍵 0.19.2 版的 README，<https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>；發布日期在版本頁面上，<https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>。
[^spurchase]: Synergy 網站，購買頁面，<https://symless.com/synergy/purchase>。
[^sfeatures]: Synergy 網站，各產品與方案的功能，<https://symless.com/synergy/features>。
[^sdownload]: Synergy 網站，下載頁面，<https://symless.com/synergy/download>。
[^sdeskflow]: Synergy 網站，關於 Synergy 與 Deskflow 的頁面，<https://symless.com/synergy/deskflow>。
[^dreadme]: Deskflow 儲存庫，README，<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflow 儲存庫，設定文件，<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^dforks]: Deskflow wiki，"Project Forks"，<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
[^dlatest]: GitHub 介面，Deskflow 的最新版本，<https://api.github.com/repos/deskflow/deskflow/releases/latest>。
[^ilreadme]: Input Leap 儲存庫，README 和封存公告，<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leap 儲存庫，授權檔案，<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^illatest]: GitHub 介面，Input Leap 的最新版本，<https://api.github.com/repos/input-leap/input-leap/releases/latest>。
[^breadme]: Barrier 儲存庫，README，<https://github.com/debauchee/barrier>。
[^blicense]: Barrier 儲存庫，授權檔案，<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier，v2.4.0 發行說明，<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^blatest]: GitHub 介面，Barrier 的最新版本，<https://api.github.com/repos/debauchee/barrier/releases/latest>。
[^lmreadme]: Lan Mouse 儲存庫，README，<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouse 儲存庫，授權檔案，<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^lmlatest]: GitHub 介面，Lan Mouse 的最新版本，<https://api.github.com/repos/feschber/lan-mouse/releases/latest>。
[^pt]: Microsoft Learn，Microsoft PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/>。
[^mwb]: Microsoft Learn，Mouse Without Borders，<https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>。
[^ptinstall]: Microsoft Learn，安裝 PowerToys，<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToys 儲存庫，授權檔案，<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^ptlatest]: GitHub 介面，PowerToys 的最新版本，<https://api.github.com/repos/microsoft/PowerToys/releases/latest>。
[^flow]: Logitech，Flow 產品頁面，<https://www.logitech.com/en-us/software/flow.html>。
[^lplus]: Logitech 支援，關於 Logi Options+ 的文章，<https://support.logi.com/hc/en-us/articles/1500006416522>。
[^lold]: Logitech 支援，關於早期 Logitech Options 軟體的文章 "Logitech Flow"，<https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>。
[^lplusapi]: Logitech 支援，透過說明中心介面取得的 Logi Options+ 文章，<https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>。
[^uc]: Apple 支援，關於 Universal Control 的文章 102459，<https://support.apple.com/en-us/102459>。
[^smhome]: ShareMouse 網站，首頁，<https://www.sharemouse.com/>。
[^smshop]: ShareMouse 網站，附有版本比較表的商店頁面，<https://www.sharemouse.com/shop/>。
[^smdl]: ShareMouse 網站，下載頁面，<https://www.sharemouse.com/download/>。
[^smfaq]: ShareMouse 網站，常見問題，<https://www.sharemouse.com/faq/>。
[^smfeatures]: ShareMouse 網站，功能，<https://www.sharemouse.com/features/>。
[^smnet]: ShareMouse 文件，網路設定，<https://www.sharemouse.com/doc/settings/network/>。
