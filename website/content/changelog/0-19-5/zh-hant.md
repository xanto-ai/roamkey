---
title: 漫鍵 0.19.5
description: 顯示服務重新啟動後恢復控制 Mac，並讓指標停留在真實顯示器上，不再落到看不見的虛擬螢幕。
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: 「漫鍵 0.19.5」字樣，旁邊是漫鍵圖示
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

漫鍵 0.19.5 於 2026 年 12 月 30 日發布。它修正了兩個 macOS 問題，這些問題可能讓被控制的 Mac 無法進入，或讓指標落到你看不見的顯示器上。它之前的公開版本是 0.19.2。

![被控制的 Mac 視窗顯示 Studio Mac 已連線到 MacBook，並有「中斷連線」和「改為主控端」按鈕](/media/window-member.en.webp)

## 顯示服務重新啟動後仍可控制 Mac

如果 Mac 螢幕變黑，macOS 要求輸入密碼，但 Mac 沒有重新啟動，漫鍵可能繼續執行，卻失去與這台 Mac 顯示器的有效連線。之後指標會拒絕進入它，結束漫鍵或安裝新版本也不會替換遺留的背景程序。

在 0.19.5 中，背景程序會隨啟動它的 App 一起結束，漫鍵啟動時也會替換遺留的程序。請在要讓指標移入的 Mac 上安裝此版本，尤其是那台 Mac 曾出現這個問題時。

## 指標只停留在看得見的顯示器上

有些遠端控制程式會在顯示器旁邊加入虛擬顯示器。以前的漫鍵可能把指標送到那裡，點擊有效，卻什麼也看不見。漫鍵 0.19.5 改為只使用真實顯示器和 AirPlay 顯示器。沒有顯示器的 Mac 仍會使用它的虛擬顯示器，因此仍然可以被控制。

## 升級所有電腦

請在所有電腦上安裝 0.19.5，讓它們使用同一版本。這次沒有新的 Windows 行為，但所有電腦保持同一版本可以避免主控端和被控電腦之間出現差異。

macOS 安裝包已通過 Apple 公證。Windows 安裝包、主程式和解除安裝程式均已簽名並帶有時間戳記。請從[下載頁](/download/)下載安裝包，或查看 [GitHub 上的發布頁](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]。覆蓋舊版本安裝時，漫鍵會保留設定和連線。

[^release]: 漫鍵 0.19.5 的發布說明和安裝包，<https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>。
