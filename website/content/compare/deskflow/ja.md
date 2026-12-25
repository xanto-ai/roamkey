---
title: RoamKeyとDeskflowの比較
description: RoamKeyとDeskflowは、どちらも無料のオープンソースです。対応OS、クリップボード、暗号化、セットアップ、メンテナンスを、Deskflowについては出典付きで比較します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKeyとDeskflowは、どちらも1組のキーボードとマウスを共有する無料のオープンソースのプログラムで、DeskflowもRoamKeyと同じく、接続を既定で暗号化します[^dreadme]。主な違いは、対応範囲とセットアップの手間です。DeskflowはFreeBSDやIntel Macを含むより多くのOSを挙げており、Input Leap、Barrier、Synergy 1とのネットワーク互換性を明記しています[^dreadme]。RoamKeyはほかのPCを自分で見つけ、macOSとWindows用の署名付きインストーラーがあります。Deskflowは、そうしたOSや互換性が必要な人向けです。RoamKeyは、Mac、Windows PC、WaylandのLinuxデスクトップを使っていて、アドレスを入力したくない人向けです。

![RoamKey：ポインタがMacからWindowsのPCへ移動し、同じキーボードでそこにテキストを入力して、ポインタが戻ってきます](/media/mac-windows.webp)

## 比較表

| | RoamKey | Deskflow |
| --- | --- | --- |
| 価格とライセンス | 無料。GPL-3.0-or-later。有料プランなし。 | 無料のオープンソース。OpenSSLの例外付きのGPL-2.0[^dreadme]。 |
| 対応OS | Apple silicon搭載のmacOS 15以降と、64ビット版Windows 10以降のインストーラー。Linuxはソースからビルドします。GNOME 45以降、KDE Plasma 6.1以降、wlrootsベースのほとんどのコンポジター。X11では、LinuxのPCは操作されることはできますが、ほかのPCを操作することはできません。 | Windows 10 v1809以降。macOS 13以降（Apple silicon向けの、このプロジェクトのビルド）、macOS 12以降（Intel Macまたはローカルでのビルド）。Linuxでは、サーバーとクライアントにlibei 1.3+とlibportal 0.8+、画面にQt 6.7+が必要で、これを満たさないシステムには、READMEがFlatpakを勧めています。FreeBSDは公式に対応しています。Waylandには対応していますが、「Some features may be unavailable or broken on Wayland」という注記があります[^dreadme]。 |
| アカウントや特別なハードウェア | アカウントは不要。メインPCは、キーボードとマウスをつないでいるPCです。 | 未確認。私たちが読んだページには、アカウントも特別なハードウェアも記載がありません。 |
| クリップボードとファイル | プレーンテキスト（1回のコピーにつき100 MiBまで）。macOSとWindowsでのファイルとフォルダ（Windowsでは新機能でさらなる検証が必要、Linuxはまだ非対応）。画像とリッチテキストは同期されません。 | クリップボードの共有に対応しています[^dreadme]。クリップボードのサイズをメガバイトで制限する設定と、クリップボードの共有をオフにする設定があります[^dconfig]。v1.27.0のリリースノートには、Waylandでのクリップボード対応が載っています[^d127]。対応する形式（テキストや画像など）：未確認。ファイルのコピーやドラッグ：未確認。 |
| 暗号化 | 常にオン：キーボードとマウスの入力はDTLS、ファイルはTLS。PCごとに専用の証明書があります。 | TLSによる暗号化が既定で有効です[^dreadme]。設定`tlsEnabled`の既定値は`true`です[^dconfig]。 |
| セットアップ | すべてのPCでRoamKeyを開き、キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。ほかのPCは自動的に見つかるので、それぞれを並びにドラッグします。インストーラーは署名されており、macOSのアプリはAppleによる公証を受けています。 | 画面とプレーンテキストの設定ファイル。クライアントには、サーバーのIPアドレスまたはホスト名を指定します[^dconfig]。自動検出はなく、プロジェクトには開発する予定もないと、2024年10月時点で正確と記されたwikiのページにあります[^forks]。画面なしで、コマンドラインから実行できます[^dwiki]。READMEには、プロジェクトが公証用のAppleの証明書を使っていないため、macOSが署名のないアプリを破損していると報告すること、WindowsではMicrosoft Visual C++ Redistributableを別にインストールする必要があることが書かれています[^dreadme]。ドラッグでPCを並べること：未確認。 |
| メンテナンス | バージョン0.19.2は2026-12-25にリリースされました。最初の公開リリースは0.19.0で、2026-12-22にリリースされました。RoamKeyは自動では更新されません。 | 最新のリリースはv1.27.0で、2026-10-01に公開されました[^dlatest]。継続的なプレリリースビルド「Continuous v1.27.0.38」の日付は2026-12-23です[^dreleases]。リポジトリはアーカイブされておらず、最後のプッシュは2026-12-23です[^drepo]。 |

## Deskflowのほうが向いている場合

- **RoamKeyが対応していないOSが必要である。** Deskflowは、Windows、macOS、Linux、BSD系のOSを挙げ、FreeBSDに公式に対応し、macOS 12からのIntel Macに対応しています[^dreadme]。RoamKeyのインストーラーは、Apple silicon搭載のMacと64ビット版Windowsだけです。
- **一部のPCがすでに関連プログラムを使っている。** Deskflowは、v1.17.0.96以降、Input Leap、Barrier、Synergy 1とネットワーク互換性があります。Synergy 3とは、まだ互換性がありません[^dreadme]。RoamKeyでは、すべてのPCでRoamKeyを動かす必要があります。
- **Linuxでソースからビルドしたくない。** ライブラリの要件を満たさないLinuxのシステムには、DeskflowのREADMEがFlatpakを勧めています[^dreadme]。RoamKeyには、Linux用のパッケージがまだありません。
- **クリップボードの上限を自分で決めたい。** Deskflowには、クリップボードのサイズの上限（メガバイト単位）を決める設定があります[^dconfig]。RoamKeyでは、テキストの上限は1回のコピーにつき100 MiBに固定されていて、それより長いテキストは送られません。
- **長い歴史を重視する。** Deskflowは、2001年にChris SchoenemanがSynergyとして最初に作りました[^dreadme]。Synergyの公式のアップストリームのプロジェクトで、Synergyはコードの提供と資金面の支援によってこれを支援しています[^drel]。

## RoamKeyのほうが向いている場合

- **アドレスを入力したくない。** RoamKeyでは、メインPCがローカルネットワーク上のほかのPCを自分で見つけ、新しいPCには、並びにドラッグするまで何も送られません。Deskflowには、そのwikiによれば、自動検出がありません[^forks]。
- **余分な手順なしで開けるインストーラーがほしい。** macOS用のRoamKeyのアプリは、Developer IDで署名され、Appleによる公証を受けています。Windowsのインストーラーは署名されていて、管理者権限は不要です。Deskflowについては、READMEの、公証とVisual C++ Redistributableに関する注記を参照してください[^dreadme]。
- **LinuxのデスクトップがWaylandである。** RoamKeyは、GNOME 45以降、KDE Plasma 6.1以降、wlrootsベースのほとんどのコンポジターのWaylandで、操作することも、操作されることもでき、クリップボードのテキストも動作します。DeskflowのREADMEには、Waylandには対応していますが、Waylandでは一部の機能が使えなかったり動作しなかったりする場合があると書かれています[^dreadme]。RoamKeyにも、Linuxでの制限があります。ファイルのコピーにはまだ対応しておらず、長いテキストも、複数のPCの配置も、まだ検証していません。

![RoamKey：メインPCのウインドウ。キャンバスに接続済みのPCが一台あり、その下に、追加を待つ新しいPCのカードが二枚並んでいます](/media/window-allow.en.webp)

## 乗り換えるには

Deskflowは、サーバーとクライアントで設定し、各クライアントにはサーバーのアドレスを指定します[^dconfig]。RoamKeyでは、入力するアドレスはありません。メインPC（キーボードとマウスがあるPC）を選ぶと、RoamKeyがほかのPCを見つけます。

1. [ダウンロードページ](/download/)から、またはLinuxでは[ソースからビルド](/docs/building-from-source/)して、すべてのPCにRoamKeyをインストールします。
2. [はじめに](/docs/getting-started/)に従います。**このPCをメインPCにする**、そのあと、ほかのPCをドラッグして入れます。

PCが見つからないときは、RoamKeyではIPアドレスで追加することもできます。[PCを追加する](/docs/adding-a-computer/)を参照してください。ほかのプログラムは、[概要](/compare/software-kvm-overview/)にあります。

[^dreadme]: Deskflowのリポジトリ、README、<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflowのリポジトリ、設定のドキュメント、<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^d127]: Deskflow、v1.27.0のリリースノート、<https://github.com/deskflow/deskflow/releases/tag/v1.27.0>。
[^forks]: Deskflowのwiki、「Project Forks」、<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
[^dwiki]: Deskflowのwiki、ホームページ、<https://github.com/deskflow/deskflow/wiki>。
[^drel]: Deskflowのwiki、「Relationship with Synergy」、<https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>。
[^dlatest]: GitHubのインターフェース、Deskflowの最新のリリース、<https://api.github.com/repos/deskflow/deskflow/releases/latest>。
[^dreleases]: GitHubのインターフェース、Deskflowのリリース、<https://api.github.com/repos/deskflow/deskflow/releases>。
[^drepo]: GitHubのインターフェース、Deskflowのリポジトリ、<https://api.github.com/repos/deskflow/deskflow>。
