---
title: "LinuxでRoamKeyを使う：Wayland、X11、ソースからのビルド"
description: LinuxのWaylandとX11でRoamKeyができること、まだ動作しないこと、パッケージがないためソースからビルドする方法を説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: このチュートリアルのタイトルと、RoamKeyのロゴ
topic: t005
product: 0.19.0
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKeyはLinuxで動作しますが、パッケージはまだないため、ソースからビルドします。Waylandでは、LinuxのPCはほかのPCを操作することも、操作されることもできます。X11では操作されることだけができます。クリップボードのテキストは動作します。ファイルのコピーはLinuxではまだ対応しておらず、複数のPCの配置もLinuxでは検証していません。

## Linuxで動作するもの

| 機能 | Linuxでは |
| --- | --- |
| ほかのPCを操作する | Waylandでは可、X11では不可 |
| 操作される | WaylandとX11で可 |
| クリップボードのテキスト | 対応 |
| ファイルのコピーとドラッグ | まだ非対応 |
| 複数のPCの配置 | まだ検証していません |
| インストーラーまたはパッケージ | なし。ソースからビルド |

3つのOSをまとめた同じ表は、[対応OS](/docs/os-support/)にあります。

![中央のWindowsのPCにつないだ一組のキーボードとマウスで、MacのノートPCとLinuxのPCも操作する様子。Linuxを含む複数のPCの配置はまだテストされていません](/media/three-systems.webp)

## Waylandの場合

次のデスクトップに対応しています。

- GNOME 45以降
- KDE Plasma 6.1以降
- Sway 1.8以降、Hyprland、Wayfireを含む、wlrootsベースのほとんどのコンポジター

RoamKeyは、デスクトップに応じて、入力の読み取り方と再生方法を自分で選びます。GNOMEとKDE Plasmaではlibeiを使い、入力の再生には、デスクトップの`RemoteDesktop`ポータルを使うこともできます。wlrootsのコンポジターでは、入力の読み取りにlayer-shellプロトコル、再生にwlrootsの仮想ポインタとキーボードのプロトコルを使います。

既知の問題が3つあります。

- **wlrootsのコンポジターでの修飾キー。** libeiに対応していないwlrootsのコンポジターが操作される側のPCのとき、修飾キーのCtrl、Shift、Alt、Superを処理できるのは、入力を送るPCがlayer-shellの方式を使っている場合だけです。ほかの送信側では、これらのキーは動作しません。
- **Wayfire。** 新しいバージョンを使い、Wayfireの設定のプラグインの一覧に`shortcuts-inhibit`を追加してください。追加しないと、RoamKeyは入力を読み取れません。
- **複数のPCの配置。** キャンバス、複数のPCを続けてまたぐ移動、壁紙のタイルは、Linuxでは検証していません。説明どおりに動作しない可能性があります。

## X11の場合

X11では、RoamKeyは入力を再生できますが、読み取ることはできません。実際には、X11のPCは、macOS、Windows、またはWaylandのLinuxで動作するメインPCに操作されることはできますが、自分のキーボードとマウスをほかのPCへ移すことはできません。X11での入力の読み取りはロードマップにあり、まだ完成していません。

## ソースからビルドする

RoamKeyは、Arch、Fedora、nixpkgsのパッケージリポジトリにはまだありません。Rustと、GTK 4とlibadwaitaの開発用パッケージが必要です。そのあと、1つのコマンドでビルドとインストールができます。

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

プログラムは`~/.cargo/bin`に置かれます。DebianとUbuntu、Arch、Fedora、Nixのパッケージ名は、[ソースからのビルド](/docs/building-from-source/)にあります。

## ビルドしたあと

- **起動する。** `roamkey`を実行します。ウインドウが開き、手順はほかのOSと同じです。[はじめに](/docs/getting-started/)を参照してください。
- **ファイアウォール。** `roamkey firewall`を実行します。検出したファイアウォール向けの規則が追加されます。RoamKeyは、別のポートを選んでいない限り、UDPポート4252を使います。
- **ログイン時の起動。** RoamKeyは、サインインしたときに起動するよう、`~/.config/autostart/`のファイルで自分を登録します。ソースのチェックアウトの`target`ディレクトリから動かしているものは、登録されません。
- **ウインドウなしで。** `roamkey daemon`は、RoamKeyをバックグラウンドで動かします。たとえばsystemdのユーザーサービスとして使います。[コマンドライン](/docs/command-line/)を参照してください。
- **設定とログ。** 設定ファイルは`~/.config/roamkey/config.toml`で、ログは`~/.local/state/roamkey/`にあります。[設定](/docs/configuration/)を参照してください。

![メインPCのウインドウ。真ん中にMacがあり、その周りに接続済みの四台のPC（Windowsが二台、Linuxが一台、もう一台のMac）があります](/media/window-cross.en.webp)

## まだ動作しないもの

- **ファイル。** LinuxのPCは、ファイルのコピーやドラッグに参加しません。キーボード、マウス、クリップボードのテキストは通常どおり使えます。ほかのPCの設定では、LinuxのPCに対して**ファイルを送信**と**ファイルを受信**は使えず、グレーになります。
- **X11でメインPCになること。** 上を参照してください。
- **パッケージ。** Linux用のパッケージはまだなく、RoamKeyは自動では更新されません。アップグレードするには、RoamKeyを終了し、新しいバージョンをビルドして、古いバージョンの上にインストールします。すべてのPCで同じバージョンを使ってください。
- **お使いの言語の一部のテキスト。** デスクトップエントリは、英語、ドイツ語、簡体字中国語にしかありません。

RoamKeyの一部は、Linuxではまだ検証していません。お使いのデスクトップで動作しないものがあれば、[GitHubでissueを作成](https://github.com/xanto-ai/roamkey/issues)し、ディストリビューション、デスクトップ、セッションがWaylandかX11かを伝えてください。現時点では、Linuxのデスクトップからの報告がいちばん役に立ちます。
