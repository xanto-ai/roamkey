---
title: RoamKeyとLogitech Flowの比較
description: Logitech Flowは、WindowsとmacOSでFlow対応のLogicoolマウスと組み合わせて使います。1台のPCのキーボードとマウスを共有するRoamKeyとの違いを説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flowは、Logi Options+アプリの機能です。Flow対応のLogitechのマウスと、それに付いていくFlow対応のLogitechのキーボードを、WindowsまたはmacOSが動作するPCの間で移します[^flow]。RoamKeyは、1台のPC（メインPC）につないだキーボードとマウスを共有する無料のプログラムで、Linuxでも動作します。Logitech Flowは、対応するLogitechのデバイスをすでに持っていて、PCが2台か3台の人向けです[^lplus]。RoamKeyは、Flow対応のデバイスを持っていない人、LinuxのPCがある人、PCの台数がもっと多い人向けです。

![RoamKey：普通のマウス、縦型マウス、タッチパッドを順に使っても、どれでもポインタがもう一台のPCへ移ります](/media/any-mouse.webp)

## 比較表

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| 価格とライセンス | 無料。GPL-3.0-or-later。 | 価格：未確認。製品ページにはダウンロードがあり、価格の記載はありません。Flow対応のLogitechのマウスが必要です[^flow]。ライセンスの条件：未確認。 |
| 対応OS | Apple silicon搭載のmacOS 15以降と、64ビット版Windows 10以降のインストーラー。Linuxはソースからビルドし、Waylandのデスクトップが対象です。X11では、LinuxのPCは操作されることはできますが、ほかのPCを操作することはできません。 | Flowのページには、Windows 10以降とmacOS 14以降が載っています[^flow]。Logi Options+にはLinux用のビルドがありません：「There is currently no native Linux build.」[^lplus] |
| アカウントや特別なハードウェア | アカウントは不要。RoamKeyは、メインPCにつないだキーボードとマウスを共有します。PCの台数に上限はありません。 | Flow対応のLogitechのマウスを、PCごとに別々のチャンネルでペアリングします。キーボードもついてくるようにするには、Flow対応のLogitechのキーボードも必要です。すべてのPCにLogi Options+が必要で、すべて同じネットワークにある必要があります[^flow]。最大3台のPC[^lplus]：2台か3台で、マウスが対応するEasy-Switchデバイスの数によります[^lold]。製品ページでは2台と書かれています[^flow]。設定のバックアップにはLogi IDでのサインインが推奨されており、オフラインのインストーラーにはFlowが含まれません。LogitechはFlowを、クラウドに依存する機能に数えています[^lplus]。Flowの利用にサインインが必要かどうか：未確認。 |
| クリップボードとファイル | プレーンテキスト（1回のコピーにつき100 MiBまで）。macOSとWindowsでのファイルとフォルダ（Windowsでは新機能でさらなる検証が必要、Linuxはまだ非対応）。画像とリッチテキストは同期されません。 | テキスト、画像、ファイルを、コピー＆ペーストでPCの間に転送できます[^flow]。あるPCから別のPCへのファイルのドラッグには、対応していません。これは、以前のLogitech Optionsソフトウェアについての、2022年10月に最後に編集された記事によります[^lold]。Logi Options+でも今も同じかどうか：未確認。 |
| 暗号化 | 常にオン：キーボードとマウスの入力はDTLS、ファイルはTLS。 | 以前のLogitech Optionsソフトウェアについての記事には、PCどうしがTCPポート59866でセキュアなピアネットワークを作り、そこを流れるすべての通信が暗号化されると書かれています[^lold]。この記述がLogi Options+にも当てはまるかどうか：未確認。 |
| セットアップ | すべてのPCでRoamKeyを開き、キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。ほかのPCは自動的に見つかるので、それぞれを並びにドラッグし、机の上での位置に合わせて置きます。 | 以前のLogitech Optionsソフトウェアについての記事によると、同じマウスとペアリングしたPCは自動的に見つかり、Logitechのクラウドサービスが、ルーターやファイアウォールの内側のPCを見つけるのを助け、最初の接続にはインターネットが必要で、PCは画面上でドラッグして位置を決めます[^lold]。Logi Options+の記事は、Wi-Fiまたは有線ネットワークのサブネットがまったく同じであることを求め、PCがスリープしている間やロック画面の間は、Flowが一時停止すると書いています[^lplus]。 |
| メンテナンス | バージョン0.19.2は2026-12-25にリリースされました。最初の公開リリースは0.19.0で、2026-12-22にリリースされました。 | Logi Options+のサポート記事は、2026-11-26に最後に編集されました[^lplusapi]。Logi Options+の現行バージョンとリリース日：未確認。 |

## Logitech Flowのほうが向いている場合

- **Flow対応のLogitechのデバイスをすでに使っている。** 製品ページが紹介しているMXシリーズのような、Flow対応のマウスがあれば、Logitech Flowの設定は3つの手順で済みます。各PCにLogi Options+をインストールし、マウスをそれぞれにペアリングし、同じネットワークにつなぎます[^flow]。
- **PCの間で画像をコピーする。** Logitech Flowは、コピー＆ペーストで、テキスト、画像、ファイルを転送します[^flow]。RoamKeyが同期するのはプレーンテキストとファイルで、画像は同期しません。
- **PCがWindowsとmacOSだけで、2台か3台である。** Logitechは、Flowを、同じローカルネットワーク上の最大3台のWindowsとmacOSのPCを操作するものと説明しています[^lplus]。
- **MacがmacOS 14である。** Logitech Flowのページには、macOS 14以降が載っています[^flow]。RoamKeyのインストーラーには、Apple siliconのmacOS 15以降が必要です。

## RoamKeyのほうが向いている場合

- **Flow対応のデバイスを持っていない。** RoamKeyは、メインPCにつないだキーボードとマウスを共有し、それらは、そのPCにつながったままです。
- **机にLinuxのPCがある。** RoamKeyはLinuxではソースからビルドし、Waylandのデスクトップに対応しています。Logi Options+にはLinux用のビルドがありません[^lplus]。
- **PCが3台を超える。** RoamKeyには、PCの台数の上限がありません。キャンバスの上で、どの側にも置け、ポインタは複数のPCを続けてまたげます。
- **すべてをローカルネットワークの中にとどめたい。** RoamKeyにはアカウントがなく、ローカルネットワークでだけ動作し、間にサーバーもありません。
- **ソースコードを読みたい。** RoamKeyはGPL-3.0-or-laterライセンスのフリーソフトウェアで、コードは公開されています。

RoamKeyにも制限があります。画像と書式付きのテキストは同期されず、Windowsとの間のファイルのコピーは新しい機能です。

## 乗り換えるには

RoamKeyでは、キーボードとマウスは1台のPC（メインPC）につないだままで、RoamKeyがその入力を、ローカルネットワークを通じてほかのPCへ運びます。

1. [ダウンロードページ](/download/)から、すべてのPCにRoamKeyをインストールします。
2. キーボードとマウスは、いちばんよく座るPCにつないだままにします。そこで**このPCをメインPCにする**をクリックします。
3. ほかのPCをそれぞれ並びにドラッグし、机の上での位置に合わせて置きます。

![何も接続していない状態のRoamKeyのウインドウ。PCの名前とアドレス、そして「このPCをメインPCにする」ボタンが表示されています](/media/window-home.en.webp)

各手順は[はじめに](/docs/getting-started/)で説明しており、別のPCがその役割を引き継ぐ方法は[メインPCの変更](/docs/changing-the-host/)にあります。ほかのプログラムは、[概要](/compare/software-kvm-overview/)にあります。

[^flow]: Logitech、Flowの製品ページ、<https://www.logitech.com/en-us/software/flow.html>。
[^lplus]: Logitechサポート、Logi Options+についての記事、<https://support.logi.com/hc/en-us/articles/1500006416522>。
[^lold]: Logitechサポート、以前のLogitech Optionsソフトウェアについての記事「Logitech Flow」、<https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>。最後に編集された日付は、ヘルプセンターのインターフェースにあります、<https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>。
[^lplusapi]: Logitechサポート、ヘルプセンターのインターフェースを通じた同じLogi Options+の記事、<https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>。
