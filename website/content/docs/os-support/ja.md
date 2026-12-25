---
title: "macOS・Windows・LinuxでのRoamKey：何がどこで動くか"
description: RoamKeyが対応するOSとLinuxのデスクトップ、それぞれでできること、既知の問題、デスクトップごとにRoamKeyが使うバックエンドを説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 対応OSについてのこのページのタイトルと、暗い背景に置いたRoamKeyのロゴ
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKeyは、macOS、Windows、Linuxで動作します。macOSとWindowsにはインストーラーがあり、Linuxはソースからビルドします。Linuxでは、対応しているWaylandのデスクトップならメインPCになれますが、X11では操作されることしかできません。ファイルのコピーはmacOSとWindowsで使え、Linuxではまだ対応していません。スマートフォンやタブレット向けのバージョンはありません。

## 何がどこで動くか

| 機能 | macOS | Windows | Linux |
| --- | --- | --- | --- |
| ほかのPCを操作する | 対応 | 対応 | Waylandのみ（X11は不可） |
| 操作される | 対応 | 対応 | WaylandとX11 |
| クリップボードのテキスト | 対応 | 対応 | 対応 |
| ファイルのコピーとドラッグ | 対応 | 新機能、検証が必要 | まだ非対応 |
| 複数のPCの配置 | 対応 | 対応 | まだ検証していません |

クリップボードの同期の対象は、1回のコピーにつき100 MiBまでのプレーンテキストと、ファイルです。画像とリッチテキストは同期されません。

![中央のWindowsのPCにつないだ一組のキーボードとマウスで、MacのノートPCとLinuxのPCも操作する様子。Linuxを含む複数のPCの配置はまだテストされていません](/media/three-systems.webp)

## 対応するOSとデスクトップ

- **macOS**：インストーラーにはApple siliconとmacOS 15以降が必要です。Intel Macでは、RoamKeyをソースからビルドしてください。
- **Windows**：インストーラーには64ビット版Windows 10以降が必要です。
- **Linux**：GNOME 45以降、KDE Plasma 6.1以降、およびSway 1.8以降、Hyprland、Wayfireを含むwlrootsベースのほとんどのコンポジター。Linux用のパッケージはまだありません。[ソースからRoamKeyをビルドする](/docs/building-from-source/)を参照してください。

インストールについては、[RoamKeyをインストールする](/docs/installation/)で説明しています。

## 既知の問題

- **X11**は、現時点では入力のエミュレーションだけに対応しています。X11のPCは、受ける側としてだけ使えます。操作されることはできますが、ほかのPCを操作することはできません。
- **Swayとwlrootsベースのそのほかのコンポジター。** 受け取る側にlibeiがないコンポジターは、現時点では、クライアント側で修飾キーのイベントを処理しません。そのため、送る側のPCが`layer-shell`バックエンドを使っていない場合、Ctrl、Shift、Alt、Superキーが動作しません。
- **Wayfire。** 新しいバージョンの[Wayfire](https://github.com/WayfireWM/wayfire)（10月23日より新しいものである必要があります）を使い、Wayfireの設定のプラグインの一覧に`shortcuts-inhibit`を追加してください。そうしないと、入力のキャプチャが動作しません。
- **Windows。** 実際のマウスが接続されていないWindowsに入力を送ると、マウスカーソルが表示されません。
- **PCの配置。** キャンバス、複数のPCをまたぐ移動、壁紙のタイルは、Linuxではまだ検証していないため、説明どおりに動作しない可能性があります。配置のそのほかの制限は、[PCを並べる](/docs/arranging-computers/#limits)にあります。
- **長いテキスト。** 数キロバイトより長いテキストのコピーは新しい機能です。これまでに検証したのはmacOSだけで、WindowsとLinuxではまだ検証していません。Linuxには固有の制限もあります。[長いテキスト](/docs/clipboard-sync/#long-text)を参照してください。
- **ファイル。** ファイルのコピーとドラッグの制限は、[ファイルをコピー、ドラッグする](/docs/copying-files/)にあります。

## スマートフォンとタブレット

RoamKeyは、macOS、Windows、Linux向けのデスクトップソフトウェアです。スマートフォンやタブレット向けのバージョンはありません。

## キャプチャとエミュレーションのバックエンド

イベントを送るには、PCに入力キャプチャのバックエンドが必要です。イベントを受けるには、入力エミュレーションのバックエンドと、入力キャプチャのバックエンドが必要です。RoamKeyは、使用中のデスクトップ環境またはコンポジターに基づいて、適切なバックエンドを自動的に選びます。

### 入力エミュレーション

| デスクトップ | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | 対応 | | | | | |
| Wayland (KDE) | | 対応 | 対応 | | | |
| Wayland (GNOME) | | 対応 | 対応 | | | |
| Windows | | | | 対応 | | |
| macOS | | | | | 対応 | |
| X11 | | | | | | 対応 |

- `wlroots`は、プロトコル[wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1)と[virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1)を使います。wlrootsベースのほとんどのコンポジターが対応しています。
- `libei`は[libei](https://gitlab.freedesktop.org/libinput/libei)を使います。GNOME 45以降とKDE Plasma 6.1以降で利用できます。
- `xdp`は[freedesktopのremote-desktop portal](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop)を使います。GNOMEとPlasmaで利用できます。
- `x11`、`windows`、`macos`は、それぞれX11のセッション、Windows、macOS用のバックエンドです。

### 入力キャプチャ

| デスクトップ | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | 対応 | | | | |
| Wayland (KDE) | 対応 | 対応 | | | |
| Wayland (GNOME) | | 対応 | | | |
| Windows | | | 対応 | | |
| macOS | | | | 対応 | |
| X11 | | | | | まだ非対応 |

- `layer-shell`は、[layer-shellプロトコル](https://wayland.app/protocols/wlr-layer-shell-unstable-v1)を使って、ディスプレイの端に幅1ピクセルのウインドウを作り、カーソルを捕捉します。
- `libei`は[libei](https://gitlab.freedesktop.org/libinput/libei)を使います。GNOME 45以降とKDE Plasma 6.1以降で利用できます。
- `windows`と`macos`は、WindowsとmacOSでの入力キャプチャのバックエンドです。
- `x11`のキャプチャはまだ利用できません。現在開発中です。
- Hyprlandでは、RoamKeyは自動的に`layer-shell`のキャプチャを優先します。モニターのホットプラグが、ポータル経由のキャプチャを妨げることがあるためです。バックエンドを明示的に選んだ場合は、そちらが優先されます。
- 現在のバージョンを実行しているPCどうしは、モニターの完全な配置を交換します。そのため、画面への進入、画面からの復帰、カーソルの配置は、モニターが段差状に並んでいたり、負の座標にあったりする場合でも、実際の外側の端に従います。古い相手のPCに対しては、引き続き、すべてのディスプレイを囲む長方形を使います。
- `layer-shell`では、RoamKeyがローカルの代替としてポインタをこのPCに戻すとき、コンポジターが仮想ポインタの入力に対応していれば、ポインタのロックを解除したあとに、カーソルを現在のディスプレイの端に置きます。ほかのコンポジターは、ポインタのロックの位置のヒントを使います。
