---
title: Waylandで動作するソフトウェアKVMはどれ？
description: WaylandでのRoamKey、Deskflow、Lan Mouse、Input Leap、Barrierを、コンポジター要件と注意点とともに比較します。
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: ホストの周囲にLinux、macOS、Windowsのコンピューターを配置したRoamKey
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Waylandは複数のコンポジターセッションの総称なので、「Waylandをサポート」と書かれていても、すべてのデスクトップで同じ結果になるとは限りません。公開版RoamKey 0.19.2のガイドでは、GNOME 45以降、KDE Plasma 6.1以降、およびSway 1.8以降、Hyprland、Wayfireを含む多くのwlrootsコンポジターを挙げています。X11、Sway、Wayfireの制限も記載されています[^rk]。

![RoamKeyで、Studio Macホストの上にLinux Desk、左右にWindowsコンピューター、下にMac miniが表示されています](/media/window-cross.en.webp)

## 現在の比較

この表は、各プロジェクトの公式ページに2027-01-01時点で書かれている内容を記録したものです。「未確認」は、確認したページがその列について明確に説明していなかったことを示します。その機能が動作しないという意味ではありません。

| プログラム | Wayland入力 | 条件または注意点 | Waylandでのクリップボード |
| --- | --- | --- | --- |
| RoamKey[^rk] | 対応 | GNOME 45以降、KDE Plasma 6.1以降、およびSway 1.8以降、Hyprland、Wayfireを含む多くのwlrootsコンポジター。X11は受信専用です。Swayや一部のwlrootsセッションでは修飾キーのイベントを取りこぼすことがあります。Wayfireでは新しいバージョンと`shortcuts-inhibit`が必要です。 | 未確認 |
| Deskflow[^deskflow] | 対応 | READMEでは、Waylandを`libei`と`libportal`で有効にすると説明しています。Linuxパッケージには`libei` 1.3以降と`libportal` 0.8以降が必要です。一部の機能は利用できないか、正常に動作しない場合があります。 | 未確認 |
| Lan Mouse[^lan] | 対応 | 対応表にはwlroots、KDE、GNOMEのバックエンドが載っています。X11は受信専用です。Wayfireでは新しいバージョンと`shortcuts-inhibit`が必要です。必要なバックエンドがないwlrootsセッションでは修飾キーのイベントを取りこぼすことがあります。 | 未確認 |
| Input Leap[^input] | v3.0.0で追加 | リリースノートではWaylandサポートの追加と、XWaylandが正常に動作しないという注意を示しています。リポジトリはアーカイブされています[^inputarchive]。 | 未確認 |
| Barrier[^barrier] | 未確認 | READMEではWaylandを将来の関心事として説明し、2021年後半の時点で完成予定日はないとしています。 | 未確認 |

## RoamKeyのWaylandサポートが意味すること

RoamKeyはX11で入力を受信できますが、公開ガイドではX11を送信側のセッションとして説明していません。Waylandデスクトップについては、GNOME 45以降、KDE Plasma 6.1以降、多くのwlrootsコンポジターをサポート対象として挙げています。受信側のSwayまたは別のwlrootsセッションに必要な`libei`サポートがなく、送信側デバイスが`layer-shell`バックエンドを使っていない場合、Control、Shift、Alt、Superのイベントを取りこぼすことがあります。Wayfireでは新しいバージョンを使い、設定に`shortcuts-inhibit`プラグインを追加する必要があります[^rk]。

同じガイドでは、キャンバス、複数のコンピューター間の移動、壁紙タイルはLinuxでまだテストしていないとしています。ポインターとキーボードの転送が動作していても、これらの部分は自分のデスクトップで確認してください。この比較では、Waylandでのクリップボードの動作も**未確認**です。

![1台のキーボードとマウスで、Macノート、Windowsディスプレイ、Linuxターミナルを操作しています](/media/three-systems.webp)

## 他の選択肢との違い

- **Deskflow**は`libei`と`libportal`によるWaylandサポートを文書化し、Linuxライブラリのバージョンも示しています。READMEでは、一部のWayland機能が利用できないか、正常に動作しない可能性があるとも注意しています[^deskflow]。
- **Lan Mouse**はバックエンドの対応表を公開しています。wlrootsの入力キャプチャ、GNOMEとKDE向けの`libei`、入力エミュレーション向けのリモートデスクトップポータルを載せています。X11バックエンドは受信専用と記載され、Wayfireについては`shortcuts-inhibit`の案内があります[^lan]。
- **Input Leap**はv3.0.0でWaylandサポートを発表し、XWaylandへの注意を添えています。リポジトリは現在アーカイブされているため、インストールするリリースを確認し、今後修正が届くとは想定しないでください[^input][^inputarchive]。
- **Barrier**はREADMEでWaylandを引き続き将来の作業として説明しています。現在サポートされるコンポジターの一覧はページにないため、この比較ではWayland入力を**未確認**としています[^barrier]。

## 最初に試すならどれ？

- デスクトップがGNOME 45以降、KDE Plasma 6.1以降、または一覧にあるwlrootsコンポジターなら、RoamKeyの注意点とLan Mouseのバックエンド対応表を比べてください。両方のプロジェクトがWaylandの経路とコンポジター固有の条件を文書化しています[^rk][^lan]。
- `libei`と`libportal`を中心に構成されたセットアップを求めるなら、Deskflowが依存関係と既知のWayland問題を文書化しています[^deskflow]。
- Input Leap v3.0.0のビルドをすでに使っているなら、リリースノートにXWaylandへの注意とともにWaylandの説明があります。リポジトリがアーカイブされているため、継続的なメンテナンスを前提にせず、正確なビルドを確認する理由になります[^input][^inputarchive]。
- Waylandが必須なら、Barrier自身のREADMEには現在頼れるサポート経路が示されていません[^barrier]。

この表のどのプログラムも、もう一方のコンピューターの画面を転送するものではありません。ネットワーク経由で入力を共有するため、各コンピューターのコンポジターと入力キャプチャの権限によって動作が決まります。RoamKeyでは、すべてのコンピューターに同じ公開版をインストールし、まず[Linuxガイド](/guides/roamkey-on-linux/)を確認してください。[MacとWindowsの比較](/compare/free-software-kvm-for-mac-and-windows/)では別の組み合わせを扱っています。

[^rk]: RoamKey 0.19.2の公開ガイド、OSサポートと注意点、<https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#os-support>。
[^deskflow]: Deskflow README、Wayland FAQとLinux要件、<https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>。
[^lan]: Lan Mouse README、OSサポートと詳細なバックエンド対応表、<https://github.com/feschber/lan-mouse#detailed-os-support>。
[^input]: Input Leap v3.0.0リリースノート、<https://github.com/input-leap/input-leap/releases/tag/v3.0.0>。
[^inputarchive]: Input Leapリポジトリのアーカイブ告知、<https://github.com/input-leap/input-leap>。
[^barrier]: Barrier README、Wayland FAQ、<https://github.com/debauchee/barrier#faq---frequently-asked-questions>。
