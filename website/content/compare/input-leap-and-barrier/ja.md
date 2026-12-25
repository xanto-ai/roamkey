---
title: RoamKeyとInput Leap、Barrierの比較
description: Input Leapはアーカイブされ、Barrierはメンテナンスが終了しています。両プログラムが対応する範囲を各記述の出典付きで示し、RoamKeyとの違いを説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

BarrierとInput Leapは、同じ系統の無料のオープンソースのプログラムです。BarrierはSynergy 1.9のコードベースからフォークされ[^breadme]、Input Leapは、Barrierをメンテナンスしていた人たちによるBarrierのフォークです[^ilreadme]。現在のRoamKeyとの主な違いは、メンテナンスの状況です。Input Leapのリポジトリは2026年7月26日にアーカイブされ、読み取り専用になっています[^ilreadme]。Barrier v2.4.0のノートには、Barrierはもうメンテナンスされていないと書かれています[^b240]。すでに使っている人や、新しいプログラムが対応していないOSを使う人にとっては、どちらも選択肢のままです。RoamKeyは、最近のMac、Windows PC、WaylandのLinuxデスクトップで新しく環境を作る人向けです。

![RoamKey：三台のPCに三組のキーボードとマウス。そのうち二組が机から外れ、一組だけで三台すべてを操作できます](/media/one-desk.webp)

## 比較表

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| 価格とライセンス | 無料。GPL-3.0-or-later。 | 無料のオープンソース。ライセンスファイルは、OpenSSLを許可する例外付きのGNU GPLバージョン2です[^illicense]。 | 無料のオープンソース。ライセンスファイルは、OpenSSLの例外付きのGNU GPLバージョン2です[^blicense]。 |
| 対応OS | Apple silicon搭載のmacOS 15以降と、64ビット版Windows 10以降のインストーラー。Linuxはソースからビルドし、Waylandのデスクトップが対象です。X11では、LinuxのPCは操作されることはできますが、ほかのPCを操作することはできません。 | Windows 10と11、macOS 10.12以降、Linux、FreeBSD、OpenBSD。32ビット版Windowsは非対応[^ilreadme]。Waylandへの対応はv3.0.0で加わり、XWaylandは正しく動作しないという注記があります[^il300]。 | Windows 7、8、8.1、10、11、macOS（画面にはmacOS 10.12 Sierra以降が必要）、Linux、FreeBSD、OpenBSD。32ビット版Windowsは非対応。Waylandには非対応：「As of late 2021, there is no expected completion date for Wayland support」[^breadme]。 |
| アカウントや特別なハードウェア | アカウントは不要。メインPCは、キーボードとマウスをつないでいるPCです。 | 未確認。私たちが読んだページには、どちらも記載がありません。 | 未確認。私たちが読んだページには、どちらも記載がありません。 |
| クリップボードとファイル | プレーンテキスト（1回のコピーにつき100 MiBまで）。macOSとWindowsでのファイルとフォルダ（Windowsでは新機能でさらなる検証が必要、Linuxはまだ非対応）。画像とリッチテキストは同期されません。 | クリップボードの共有に対応していますが、WaylandのLinuxでは、現在は対応していません。ドラッグ＆ドロップはLinuxでは動作しません[^ilreadme]。v3.0.0では、クリップボードのサイズ制限が加わり、X11では、png、tiff、jpg、webpの画像をコピー＆ペーストするときの変換が加わりました[^il300]。 | クリップボードの共有に対応しています。ドラッグ＆ドロップはLinuxでは動作しません[^breadme]。v2.4.0では`--drop-target`が加わり、これは「improves drag and drop support on Windows when Barrier is being run as a portable app」とされています[^b240]。 |
| 暗号化 | 常にオン：キーボードとマウスの入力はDTLS、ファイルはTLS。 | 未確認。私たちが読んだREADMEとリリースノートには、暗号化が既定でオンかどうかが書かれていません。 | v2.4.0以降、コマンドラインでは暗号化が既定です。`--enable-crypto`が既定になり、`--disable-crypto`でオフにします。SSL接続は、SHA256のフィンガープリントで確認されます。クライアントの身元の検証は、既定ではオフです[^b240]。 |
| セットアップ | すべてのPCでRoamKeyを開き、キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。ほかのPCは自動的に見つかるので、それぞれを並びにドラッグし、机の上での位置に合わせて置きます。 | サーバーで、新しい画面を格子にドラッグします。画面名は、大文字と小文字も含めて完全に一致する必要があります。クライアントでは、サーバーのIPアドレスを入力するか、求められたときにBonjourまたは自動設定を使います。`--config`で設定ファイルを読み込みます[^ilreadme]。 | 同じ手順です。サーバーで画面を格子にドラッグし、クライアントでサーバーのIPアドレスまたはBonjourの自動設定を使い、設定ファイルには`--config`を使います[^breadme]。 |
| メンテナンス | バージョン0.19.2は2026-12-25にリリースされました。最初の公開リリースは0.19.0で、2026-12-22にリリースされました。 | リポジトリのページには、次のように書かれています。「This repository was archived by the owner on Jul 26, 2026. It is now read-only.」[^ilreadme] 最新のリリースはv3.0.3で、2025-06-13に公開されました[^illatest]。既定のブランチの最後のコミット：2025-11-27[^ilcommits]。 | v2.4.0のノートには、次のように書かれています。「Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project.」[^b240] 最新のリリースはv2.4.0で、2021-11-01に公開されました[^blatest]。既定のブランチの最後のコミット：2022-02-04[^bcommits]。リポジトリ自体はアーカイブされていません[^brepo]。 |

## Input LeapやBarrierのほうが向いている場合

- **すでに問題なく動いている。** 今の環境が動いているなら、変更を迫られることはありません。今後何年も頼る前に、表に引用した、Input Leapのアーカイブの通知[^ilreadme]とBarrierのメンテナンスに関する注記[^b240]を読んでください。
- **古いOSを使っている。** BarrierはWindows 7、8、8.1を挙げており[^breadme]、Input LeapはmacOS 10.12以降を挙げています[^ilreadme]。RoamKeyのインストーラーには、64ビット版Windows 10以降、またはApple siliconのmacOS 15以降が必要です。
- **FreeBSDやOpenBSDを使っている。** どちらのプログラムも対応しています[^ilreadme][^breadme]。RoamKeyが対象とするのは、macOS、Windows、Linuxです。
- **ディストリビューションのパッケージがほしい。** BarrierのREADMEは、多くのディストリビューションにあるパッケージの一覧を案内しています[^breadme]。RoamKeyには、Linux用のパッケージがまだなく、ソースからビルドします。
- **X11で画像をコピーする。** Input Leap v3.0.0は、X11でのクリップボード内のpng、tiff、jpg、webpの画像の変換を加えました[^il300]。RoamKeyが同期するのはプレーンテキストとファイルで、画像は同期しません。

## RoamKeyのほうが向いている場合

- **現在リリースされているプログラムがほしい。** RoamKey 0.19.2は2026-12-25にリリースされました。Input LeapとBarrierの状況は、上のメンテナンスの行を参照してください[^ilreadme][^b240]。
- **LinuxのデスクトップがWaylandである。** RoamKeyは、GNOME 45以降、KDE Plasma 6.1以降、wlrootsベースのほとんどのコンポジターのWaylandで、操作することも、操作されることもでき、Linuxでもクリップボードのテキストが動作します。BarrierはWaylandに対応しておらず[^breadme]、Input Leapは、現在、WaylandのLinuxでクリップボードを共有しません[^ilreadme]。
- **画面名やアドレスを入力したくない。** RoamKeyでは、メインPCがローカルネットワーク上のほかのPCを自分で見つけます。新しいPCには、並びにドラッグするまで何も送られません。
- **MacとWindows PCの間でファイルをコピーする。** RoamKeyは、macOSとWindowsの間でファイルとフォルダをコピーします。Windowsでは新しい機能で、さらなる検証が必要です。[ファイルのコピー](/docs/copying-files/)を参照してください。
- **スイッチなしで暗号化したい。** RoamKeyは、キーボードとマウスの入力をDTLS、ファイルをTLSで、常に暗号化します。何から守られるかは、[暗号化](/docs/encryption/)で説明しています。

## 乗り換えるには

今の環境にできるだけ近いままにしたい場合は、先にDeskflowを見てください。DeskflowのREADMEには、v1.17.0.96以降のDeskflowは、Input LeapおよびBarrierとネットワーク互換性があると書かれています[^dreadme]。[RoamKeyとDeskflowの比較](/compare/deskflow/)を参照してください。

RoamKeyでは、すべてのPCでRoamKeyを動かす必要があるため、すべてのPCを同時に切り替えます。

1. [ダウンロードページ](/download/)から、すべてのPCにRoamKeyをインストールします。
2. キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックし、ほかのPCをそれぞれ並びにドラッグします。詳細は[はじめに](/docs/getting-started/)にあります。

画面名は不要です。各PCは、それぞれの名前で表示されます。すべてのプログラムは、[概要](/compare/software-kvm-overview/)にあります。

![RoamKey：キャンバス上に並んだ三台のPC。それぞれ名前が付いていて、メインPCが真ん中にあります](/media/window-three.en.webp)

[^ilreadme]: Input Leapのリポジトリ、READMEとアーカイブの通知、<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leapのリポジトリ、ライセンスファイル、<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^il300]: Input Leap、v3.0.0のリリースノート、<https://github.com/input-leap/input-leap/releases/tag/v3.0.0>。
[^illatest]: GitHubのインターフェース、Input Leapの最新のリリース、<https://api.github.com/repos/input-leap/input-leap/releases/latest>。
[^ilcommits]: GitHubのインターフェース、Input Leapのコミット、<https://api.github.com/repos/input-leap/input-leap/commits>。
[^breadme]: Barrierのリポジトリ、README、<https://github.com/debauchee/barrier>。
[^blicense]: Barrierのリポジトリ、ライセンスファイル、<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier、v2.4.0のリリースノート、<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^blatest]: GitHubのインターフェース、Barrierの最新のリリース、<https://api.github.com/repos/debauchee/barrier/releases/latest>。
[^bcommits]: GitHubのインターフェース、Barrierのコミット、<https://api.github.com/repos/debauchee/barrier/commits>。
[^brepo]: GitHubのインターフェース、Barrierのリポジトリ、<https://api.github.com/repos/debauchee/barrier>。
[^dreadme]: Deskflowのリポジトリ、README、<https://github.com/deskflow/deskflow>。
