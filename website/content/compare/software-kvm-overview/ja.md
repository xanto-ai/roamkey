---
title: "ソフトウェアKVMの比較：RoamKeyとほかの9つのプログラム"
description: RoamKey、Synergy、Deskflow、Input Leap、Barrier、Lan Mouse、Mouse Without Borders、Logitech Flow、Universal Control、ShareMouseを1つの表で比較します。
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: この概要のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

このページでは、1組のキーボードとマウスを複数のPCで使えるようにする10の方法を取り上げます。動作するOS、価格、セットアップの方法が異なります。表で並べて比較し、その次のセクションで、どの机にどれが向いているかを説明します。RoamKey以外のプログラムに関するすべての記述には、2026-12-24に読んだ出典が脚注に付いています。提供元のページから質問への答えが得られなかった場合、表には「未確認」と書いています。

![RoamKey：三台のPCに三組のキーボードとマウス。そのうち二組が机から外れ、一組だけで三台すべてを操作できます](/media/one-desk.webp)

## すべてのプログラムを1つの表で

名前からは、完全な比較のページに進めます。

| プログラム | 価格とライセンス | 対応OS | アカウントや特別なハードウェア | クリップボードとファイル | 暗号化 | セットアップ | メンテナンス |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | 無料。GPL-3.0-or-later | macOS、Windows、Linux（Wayland。X11では操作されるのみ） | アカウント不要 | テキストは1回のコピーにつき100 MiBまで。ファイルはmacOSとWindows。画像は非対応 | 常にオン | 自動で見つかり、そのあとドラッグで配置 | 0.19.2、2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | 有料。製品とティアによる。Synergy 3は$49から$69、買い切り、2026-12-24に表示された米ドルの価格。2026-12-25には、一部の訪問者に月額$5のサブスクリプションも提示[^spurchase] | Windows、macOS、Linux[^sfeatures] | 個人向けライセンスは、プログラムの初回起動時に認証[^spurchase]。Synergy 4 Dragonはアーリーアクセスの間は認証なし[^sfeatures] | テキストと画像。ファイル転送はSynergy 4 DragonのPlusとMaxだけ[^sfeatures] | TLSはティアによる。Synergy 1 BasicとSynergy 3 Liteにはなし[^sfeatures] | Synergy 3とSynergy 4 Dragonは自動検出。Synergy 1はIPアドレス[^sfeatures] | Synergy 1 v1.22.5、Synergy 3 v3.9.1、Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | 無料。OpenSSLの例外付きのGPL-2.0[^dreadme] | Windows、macOS、Linux、FreeBSD[^dreadme] | 未確認 | クリップボードの共有[^dreadme]。ファイル：未確認 | TLS、既定でオン[^dreadme] | クライアントでサーバーのアドレスを入力[^dconfig]。自動検出なし[^dforks] | v1.27.0、2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | 無料。OpenSSLを許可する例外付きのGNU GPLバージョン2[^illicense] | Windows 10と11、macOS 10.12以降、Linux、FreeBSD、OpenBSD[^ilreadme] | 未確認 | クリップボードの共有。WaylandのLinuxでは非対応[^ilreadme] | 未確認 | 画面を格子にドラッグ。クライアントでサーバーのアドレスを入力[^ilreadme] | リポジトリは2026年7月26日にアーカイブ[^ilreadme]。v3.0.3、2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | 無料。OpenSSLの例外付きのGNU GPLバージョン2[^blicense] | Windows 7、8、8.1、10、11、macOS、Linux、FreeBSD、OpenBSD。Waylandは非対応[^breadme] | 未確認 | クリップボードの共有[^breadme] | v2.4.0以降、コマンドラインでは既定[^b240] | 画面を格子にドラッグ。クライアントでサーバーのアドレスを入力[^breadme] | v2.4.0のノートによると、メンテナンスは終了[^b240]。v2.4.0、2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | 無料。GNU GPLバージョン3[^lmlicense] | Linux（GNOME、KDE Plasma、wlrootsベースのコンポジター）、Windows、macOS。X11は受ける側のみ[^lmreadme] | アカウント：未確認 | クリップボードはまだ非対応[^lmreadme] | すべての通信、DTLS[^lmreadme] | ホスト名を入力し、フィンガープリントを承認[^lmreadme] | v0.12.0、2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | 無料。Microsoft PowerToysの一部[^pt]。MIT License[^ptlicense] | Windows 11、またはWindows 10 バージョン2004以降。要件に載っているのはWindowsだけ[^ptinstall] | アカウント：未確認。最大4台のPC[^mwb] | クリップボード。一度に1つのファイル、100 MBまで[^mwb] | 未確認 | PCの名前とセキュリティキーを手動で入力[^mwb] | PowerToys v0.103.3551、2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | 価格：未確認。Flow対応のLogitechのマウスが必要[^flow] | Windows 10以降、macOS 14以降[^flow]。Linuxは非対応[^lplus] | Flow対応のLogitechのマウス[^flow]。最大3台のPC[^lplus] | テキスト、画像、ファイルをコピー＆ペーストで[^flow] | 以前のLogitech Optionsソフトウェアについての記事によると暗号化あり[^lold]。Logi Options+：未確認 | 同じマウスとペアリングしたPCが自動的に見つかる。同じ記事による[^lold] | バージョン：未確認。サポート記事は2026-11-26に編集[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | macOSとiPadOSの一部。サポートページには価格の記載なし[^uc] | macOS Monterey 12.4以降、iPadOS 15.4以降。MacとiPadのみ[^uc] | すべてのデバイスで同じApple Account。最大3台のデバイス[^uc] | コンテンツのコピー。デバイス間のドラッグ＆ドロップ[^uc] | 未確認 | ポインタを画面の端の外へ動かす[^uc] | システムの機能。サポートページには独自のバージョン番号なし[^uc] |
| [ShareMouse](/compare/sharemouse/) | 個人利用向けのFreeエディション[^smhome]。有料のStandardとProfessional[^smshop]。価格：未確認 | Windows 10/11、macOS 14-15、26-27[^smdl]。Linuxは非対応[^smfaq] | アカウント：未確認。2台のPC、Professionalでは最大9台[^smshop] | 有料のエディション：書式付きテキスト、ビットマップ、ファイル、フォルダ[^smfeatures]。Freeエディション：なし[^smshop] | パスワードを設定するとAES 128[^smnet]。有料のエディションのみ[^smshop] | ローカルネットワーク上のほかのインストールが自動的に加わる[^smnet] | 7.0.33、12/15/2026にリリース[^smdl] |

価格は米国のネットワークから読んだもので、ほかの地域では異なることがあります。Synergyは3つの製品とティア[^sfeatures]、ShareMouseは3つのエディション[^smshop]で提供されるため、1つのセルにすべての場合を入れることはできません。リンク先のページに、各記述の製品、ティア、エディションが示されています。

## どんな人にどれが向いているか

- **MacとiPadだけで、同じApple Accountで、3台以下：** Universal Control。macOSとiPadOSの一部で、iPadに対応しています[^uc]。
- **Windows PCだけで、4台以下：** Mouse Without Borders。Microsoft PowerToysの一部です[^mwb]。
- **Flow対応のLogitechのマウスとキーボードがあり、WindowsとmacOSを使う：** Logitech Flow。Logi Options+アプリの機能です[^flow]。
- **カスタマーサポートがある会社、または優先サポートと多数のPCへのインストールの支援が付くビジネス向けライセンスがほしい：** Synergy[^sdeskflow]。
- **多くのOS（FreeBSDやIntel Macを含む）で無料のオープンソースを使いたい、または、すでに関連プログラムを使っているPCがある：** Deskflow。Input Leap、Barrier、Synergy 1とネットワーク互換性があります[^dreadme]。
- **ディストリビューションのパッケージを使うLinuxで、共有のクリップボードは不要：** Lan Mouse[^lmreadme]。
- **WindowsとmacOSで、書式付きテキストと画像をクリップボードで扱いたく、有料のエディションでもかまわない：** ShareMouse[^smfeatures]。
- **Input LeapまたはBarrierがすでにインストールされていて、必要なことができている：** そのまま使い続けられますが、先に、Input Leapのアーカイブの通知[^ilreadme]とBarrierのメンテナンスに関する注記[^b240]を読んでください。
- **Mac、Windows PC、WaylandのLinuxデスクトップが混在し、無料で、常にオンの暗号化があり、アドレスを入力したくない：** RoamKey。

![RoamKey：メインPCのウインドウ。真ん中にMacがあり、その周りに接続済みの四台のPC（Windowsが二台、Linuxが一台、もう一台のMac）があります](/media/window-cross.en.webp)

## RoamKeyが向いていない場合

RoamKeyはどの机にも向いているわけではなく、インストールする前に知っておくほうがよいことがあります。

- スマートフォンやタブレット向けのバージョンはありません。
- 画像とリッチテキストは同期されません。クリップボードで送れるのは、プレーンテキストとファイルです。
- X11では、LinuxのPCは操作されることはできますが、メインPCにはなれません。
- Linux用のパッケージも、Intel Mac用のインストーラーもまだありません。どちらもソースからビルドします。
- ファイルのコピーは、Linuxではまだ対応しておらず、Windowsでは新しい機能で、さらなる検証が必要です。
- RoamKeyは自動では更新されません。

完全な一覧は、[対応OS](/docs/os-support/)にあります。この考え方自体が初めての方は、[ソフトウェアKVMとは](/guides/what-is-a-software-kvm/)から始めてください。RoamKeyを試すには、[ダウンロードページ](/download/)へどうぞ。

[^rk]: RoamKey 0.19.2のREADME、<https://github.com/xanto-ai/roamkey/blob/v0.19.2/README.md>。リリース日はリリースのページにあります、<https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>。
[^spurchase]: Synergyのウェブサイト、購入ページ、<https://symless.com/synergy/purchase>。
[^sfeatures]: Synergyのウェブサイト、製品とティアごとの機能、<https://symless.com/synergy/features>。
[^sdownload]: Synergyのウェブサイト、ダウンロードページ、<https://symless.com/synergy/download>。
[^sdeskflow]: Synergyのウェブサイト、SynergyとDeskflowについてのページ、<https://symless.com/synergy/deskflow>。
[^dreadme]: Deskflowのリポジトリ、README、<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflowのリポジトリ、設定のドキュメント、<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^dforks]: Deskflowのwiki、「Project Forks」、<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
[^dlatest]: GitHubのインターフェース、Deskflowの最新のリリース、<https://api.github.com/repos/deskflow/deskflow/releases/latest>。
[^ilreadme]: Input Leapのリポジトリ、READMEとアーカイブの通知、<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leapのリポジトリ、ライセンスファイル、<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^illatest]: GitHubのインターフェース、Input Leapの最新のリリース、<https://api.github.com/repos/input-leap/input-leap/releases/latest>。
[^breadme]: Barrierのリポジトリ、README、<https://github.com/debauchee/barrier>。
[^blicense]: Barrierのリポジトリ、ライセンスファイル、<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier、v2.4.0のリリースノート、<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^blatest]: GitHubのインターフェース、Barrierの最新のリリース、<https://api.github.com/repos/debauchee/barrier/releases/latest>。
[^lmreadme]: Lan Mouseのリポジトリ、README、<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouseのリポジトリ、ライセンスファイル、<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^lmlatest]: GitHubのインターフェース、Lan Mouseの最新のリリース、<https://api.github.com/repos/feschber/lan-mouse/releases/latest>。
[^pt]: Microsoft Learn、Microsoft PowerToys、<https://learn.microsoft.com/en-us/windows/powertoys/>。
[^mwb]: Microsoft Learn、Mouse Without Borders、<https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>。
[^ptinstall]: Microsoft Learn、PowerToysのインストール、<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToysのリポジトリ、ライセンスファイル、<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^ptlatest]: GitHubのインターフェース、PowerToysの最新のリリース、<https://api.github.com/repos/microsoft/PowerToys/releases/latest>。
[^flow]: Logitech、Flowの製品ページ、<https://www.logitech.com/en-us/software/flow.html>。
[^lplus]: Logitechサポート、Logi Options+についての記事、<https://support.logi.com/hc/en-us/articles/1500006416522>。
[^lold]: Logitechサポート、以前のLogitech Optionsソフトウェアについての記事「Logitech Flow」、<https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>。
[^lplusapi]: Logitechサポート、ヘルプセンターのインターフェースを通じたLogi Options+の記事、<https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>。
[^uc]: Appleサポート、Universal Controlに関する記事102459、<https://support.apple.com/en-us/102459>。
[^smhome]: ShareMouseのウェブサイト、ホームページ、<https://www.sharemouse.com/>。
[^smshop]: ShareMouseのウェブサイト、エディションの表があるショップのページ、<https://www.sharemouse.com/shop/>。
[^smdl]: ShareMouseのウェブサイト、ダウンロードページ、<https://www.sharemouse.com/download/>。
[^smfaq]: ShareMouseのウェブサイト、よくある質問、<https://www.sharemouse.com/faq/>。
[^smfeatures]: ShareMouseのウェブサイト、機能、<https://www.sharemouse.com/features/>。
[^smnet]: ShareMouseのドキュメント、ネットワークの設定、<https://www.sharemouse.com/doc/settings/network/>。
