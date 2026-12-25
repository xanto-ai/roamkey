---
title: RoamKeyとAppleのユニバーサルコントロールの比較
description: ユニバーサルコントロールは、同じApple Accountの1台のMacとほかのMacやiPadをつなぎます。RoamKeyはMacとWindowsやLinuxのPCをつなぎます。出典付きで比較します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Controlは、macOSとiPadOSに組み込まれた設定です。これを使うと、Macのキーボード、マウス、トラックパッドで、同じApple Accountでサインインしている、近くにある最大2台のほかのMacやiPadを操作できます[^uc]。RoamKeyは、MacとWindowsやLinuxのPCをつなぐ別のプログラムで、アカウントは不要です。Universal Controlは、MacとiPadだけを使う人向けです。RoamKeyは、MacがWindows PCやLinuxのPCの隣にある机や、Macのアカウントがそれぞれ別の場合向けです。

![RoamKey：ポインタがMacからWindowsのPCへ移動し、同じキーボードでそこにテキストを入力して、ポインタが戻ってきます](/media/mac-windows.webp)

## 比較表

| | RoamKey | Universal Control |
| --- | --- | --- |
| 価格とライセンス | 無料。GPL-3.0-or-later。 | システムの一部：システム設定 > ディスプレイでオンにします。サポートページの設定手順にインストールは含まれていません。サポートページには価格の記載がありません[^uc]。ライセンスの条件：未確認。 |
| 対応OS | Apple silicon搭載のmacOS 15以降と、64ビット版Windows 10以降のインストーラー。Linuxはソースからビルドし、Waylandのデスクトップが対象です。X11では、LinuxのPCは操作されることはできますが、ほかのPCを操作することはできません。スマートフォンやタブレット向けのバージョンはありません。 | macOS Monterey 12.4以降とiPadOS 15.4以降。Mac：2017年以降のiMacとiMac Pro、およびiMac (Retina 5K, 27-inch, Late 2015)。それ以外のMacは2016年以降のもの。ただしMacBook Air (13-inch, 2017)を除く。iPad：すべてのiPad Pro、iPad (第6世代)以降、iPad Air (第3世代)以降、iPad mini (第5世代)以降。ページに載っているのはMacとiPadだけで、WindowsやLinuxは載っていません[^uc]。 |
| アカウントや特別なハードウェア | アカウントは不要。メインPCは、キーボードとマウスをつないでいるPCです。PCは同じローカルネットワーク（有線でもWi-Fiでも）にあります。PCの台数に上限はありません。 | すべてのデバイスが、同じApple Accountで、2ファクタ認証を使ってサインインしています。デバイスどうしが10メートル（30フィート）以内にあり、Bluetooth、Wi-Fi、Handoffがオンです。iPadはモバイルデータ通信を共有しておらず、Macはインターネット接続を共有していません。1台のMacと、最大2台のほかのMacまたはiPad、合計3台のデバイスです[^uc]。 |
| クリップボードとファイル | プレーンテキスト（1回のコピーにつき100 MiBまで）。macOSとWindowsでのファイルとフォルダ（Windowsでは新機能でさらなる検証が必要、Linuxはまだ非対応）。画像とリッチテキストは同期されません。 | デバイスの間でコンテンツをコピーできます。デバイス間のドラッグ＆ドロップに対応しています。たとえばMac間でファイルを、またはiPadの「ファイル」アプリにファイルを入れられます。ドラッグが動作しないときは、Command-CとCommand-Vを使えます[^uc]。クリップボードが運ぶものの正確な内容（画像やファイルなど）：未確認。 |
| 暗号化 | 常にオン：キーボードとマウスの入力はDTLS、ファイルはTLS。 | 未確認。サポートページには暗号化の記載がありません[^uc]。 |
| セットアップ | すべてのPCにRoamKeyをインストールし、キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。ほかのPCは自動的に見つかるので、それぞれを並びにドラッグし、机の上での位置に合わせて置きます。 | ポインタを画面の端の外へ動かして近くのデバイスに接続します。あとから自動的に再接続できます。ディスプレイの設定で、デバイスの絵をドラッグして並べます。iPadやほかのMacは、左、右、下に置けるほか、Macのディスプレイは上にも置けます[^uc]。 |
| メンテナンス | バージョン0.19.2は2026-12-25にリリースされました。最初の公開リリースは0.19.0で、2026-12-22にリリースされました。RoamKeyは自動では更新されません。 | macOSとiPadOSの機能です。サポートページには独自のバージョン番号がなく、公開日は2026年7月15日と表示されています[^uc]。 |

## Universal Controlのほうが向いている場合

- **MacとiPadだけを使っている。** Universal ControlはmacOSとiPadOSの一部で、各デバイスの設定でオンにします[^uc]。
- **デバイスの1台がiPadである。** Universal ControlはiPadに対応しています[^uc]。RoamKeyはデスクトップ向けのソフトウェアで、タブレットやスマートフォン向けのバージョンはありません。
- **デバイスの間でファイルや写真をドラッグしている。** Universal Controlは、マウスやトラックパッドでデバイス間のドラッグ＆ドロップに対応しています。たとえば、iPadの「ファイル」アプリにファイルを入れられます[^uc]。RoamKeyがファイルをドラッグできるのは、macOSまたはWindowsが動作するPCの間だけで、操作される側のPCから別の操作される側のPCへはできません。
- **Macが古い。** Universal Controlは、Appleが挙げているMacで、macOS Monterey 12.4から動作します[^uc]。RoamKeyのインストーラーには、Apple siliconとmacOS 15以降が必要です。
- **どのキーボードでも使いたい。** デバイスをつないだあとは、どのデバイスのキーボード、マウス、トラックパッドも、すべてのデバイスで使えます[^uc]。RoamKeyでは、ほかのPCへ移るのはメインPCのキーボードとマウスだけです。
- **デバイスが3台以下である。** Universal Controlが扱えるのは、1台のMacと、最大2台のほかのデバイスです[^uc]。

## RoamKeyのほうが向いている場合

- **机にWindows PCやLinuxのPCがある。** RoamKeyには、macOSとWindows用のインストーラーがあり、Linuxではソースからビルドするため、これらのOSの間で1組のキーボードとマウスが使えます。設定は、チュートリアル[MacとWindowsでキーボードとマウスを共有する](/guides/share-keyboard-and-mouse-between-mac-and-windows/)で説明しています。
- **Macのアカウントがそれぞれ別である。** たとえば、仕事用のMacと自分のMacです。RoamKeyにはアカウントがなく、PCが同じローカルネットワークにあればかまいません。
- **PCが3台を超える。** RoamKeyには、PCの台数の上限がありません。キャンバスの上で、どの側にも置け、ポインタは複数のPCを続けてまたげます。
- **Bluetoothに頼りたくない。** Universal Controlでは、Bluetooth、Wi-Fi、Handoffをオンにして、デバイスを10メートル以内に置く必要があります[^uc]。RoamKeyは、有線でもWi-Fiでも、どのローカルネットワークでも動作します。
- **WindowsでMacのキーボードを使う。** WindowsまたはLinuxのPCに対して**CommandをControlとして使う**をオンにすると、Command+C、V、A、Zが、そちらではCtrl+C、V、A、Zとして届きます。

![RoamKey：メインPCのウインドウ。真ん中にMacがあり、その周りに接続済みの四台のPC（Windowsが二台、Linuxが一台、もう一台のMac）があります](/media/window-cross.en.webp)

RoamKeyにも制限があります。画像と書式付きのテキストは同期されず、アプリをすべてのPCにインストールする必要があります。

## 乗り換えるには

Universal Controlはシステムの設定で、システム設定 > ディスプレイにあります[^uc]。

1. [ダウンロードページ](/download/)から、すべてのPCにRoamKeyをインストールします。各Macでは、初回の起動時にmacOSが「アクセシビリティ」と「入力監視」の許可を求め、**RoamKeyのセットアップ**ウインドウが手順を案内します。
2. キーボードとマウスがあるPCで、**このPCをメインPCにする**をクリックします。
3. 見覚えのあるPCをそれぞれ並びにドラッグし、机の上での位置に合わせて置きます。

詳細は[はじめに](/docs/getting-started/)に、各OSで何が動作するかは[対応OS](/docs/os-support/)にあります。ほかのプログラムは、[概要](/compare/software-kvm-overview/)にあります。

[^uc]: Appleサポート、Universal Controlに関する記事102459、<https://support.apple.com/en-us/102459>。
