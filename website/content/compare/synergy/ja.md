---
title: RoamKeyとSynergyの比較
description: RoamKeyとSynergyの、価格、ライセンス、対応OS、クリップボード、ファイル、暗号化、セットアップの違いを、Synergyに関するすべての記述に出典を付けて説明します。
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergyは、複数のPCの間で1組のキーボードとマウスを共有する商用プログラムです。Synergy 1、Synergy 3、Synergy 4 Dragonの3つの製品として販売されており、それぞれに、PCの台数と一部の機能を決めるティアがあります[^features]。RoamKeyは、ダウンロードが1つでティアのない、フリーソフトウェアです。Synergyは、各リリースをテストし、カスタマーサポートを提供する会社を求める人や、長期サポートのLinuxディストリビューションを使う人向けです[^sdeskflow]。RoamKeyは、Mac、Windows PC、WaylandのLinuxデスクトップで、常にオンの暗号化を備えた無料のオープンソースのプログラムを使いたい人向けです。

名前についての注記：この会社は数年間Symlessという名前でしたが、2026年7月にSynergyという名前に戻しました[^about]。ウェブサイトは今もsymless.comにあり、フッターにはSynergy App Ltdとあります[^shome]。ダウンロードページでは、3つ目の製品が「Synergy 4 Dragon Beta」と表示されています[^sdownload]。

![RoamKey：三台のPCに三組のキーボードとマウス。そのうち二組が机から外れ、一組だけで三台すべてを操作できます](/media/one-desk.webp)

## 比較表

| | RoamKey | Synergy |
| --- | --- | --- |
| 価格とライセンス | 無料。GPL-3.0-or-later。有料プランも、PCの台数の制限もありません。 | 有料。個人向けライセンスは買い切りです[^purchase]。2026-12-24に米国の訪問者に表示された、米ドルの価格：Synergy 3はLiteが$49、Plusが$59、Maxが$69。Synergy 1はBasicが$29、Proが$39[^purchase]。2026-12-25には、すべてのSynergy製品を対象とする月額$5のサブスクリプションも、一部の訪問者に提示されていました[^purchase]。Synergy 4 Dragonの価格：未確認。ページは訪問者の国から通貨を選ぶため、価格は地域によって異なります[^purchase]。ティアでPCの台数が決まります。Synergy 1はBasicが3台、Proが15台。Synergy 3はLiteが3台、Plusが5台、Maxが15台。Synergy 4 DragonはLiteが2台、Plusが5台、Maxが15台[^features]。ライセンス：Synergyは、Synergy 1と、Synergy 3およびSynergy 4の中のCoreが、GPL 2.0であると述べています[^sdeskflow]。Deskflowのwikiは、2024年10月時点で正確と記された一覧で、Synergy 3をプロプライエタリとしています[^forks]。 |
| 対応OS | Apple silicon搭載のmacOS 15以降と、64ビット版Windows 10以降のインストーラー。Linuxはソースからビルドします。GNOME 45以降、KDE Plasma 6.1以降、wlrootsベースのほとんどのコンポジター。X11では、LinuxのPCは操作されることはできますが、ほかのPCを操作することはできません。 | Windows 10以降：Synergy 1はx64とArm、Synergy 3とSynergy 4 Dragonはx64。macOS 12以降：3つとも、Apple siliconとIntel。Linux：Synergy 1がもっとも幅広く、Rocky 8とUbuntu 22.04を含み、x64とArm。Synergy 3はdeb、rpm、Arch、Flatpakで、x64とArm。Synergy 4 DragonはDebian 13、Fedora 43以降、Ubuntu 26.04、Archで、x64[^features]。3つとも、WaylandとX11で動作します[^sdeskflow]。購入ページには、Raspberry Pi OSも挙げられています[^purchase]。 |
| アカウントや特別なハードウェア | アカウントもライセンスキーも不要。メインPCは、キーボードとマウスをつないでいるPCで、PCは同じローカルネットワークにあります。 | 購入ページのシステム要件：PCが同じネットワークにあり、それぞれが自分の画面を持っていること。使用にインターネット接続は不要です。個人向けライセンスは、プログラムをサーバーまたはクライアントとして初めて起動したときに認証されます。オフラインのネットワーク向けには、アカウントでオフラインのシリアルキーが得られます[^purchase]。Synergy 4 Dragonはアーリーアクセス中で、その間は認証がありません[^features]。ダウンロードページには、どの製品を所有しているかを調べるためのログインがあります[^sdownload]。プログラムの実行にサインインが必要かどうか：未確認。 |
| クリップボードとファイル | プレーンテキスト（1回のコピーにつき100 MiBまで）。macOSとWindowsでのファイルとフォルダ（Windowsでは新機能でさらなる検証が必要、Linuxはまだ非対応）。画像とリッチテキストは同期されません。 | 3つの製品のすべてのティアで、テキストと画像をコピー＆ペーストできます。ファイル転送：Synergy 1とSynergy 3にはなく、Synergy 4 DragonではPlusとMaxのティアだけです[^features]。 |
| 暗号化 | 常にオン：キーボードとマウスの入力はDTLS、ファイルはTLS。PCごとに専用の証明書があります。 | 製品とティアによります。TLSは、Synergy 1 Pro、Synergy 3のPlusとMax、Synergy 4 Dragonのすべてのティアにあり、Synergy 4 Dragonでは既定でオンです。Synergy 1 BasicとSynergy 3 Liteには含まれません[^features]。 |
| セットアップ | すべてのPCでRoamKeyを開き、キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。ほかのPCは自動的に見つかるので、それぞれを並びにドラッグし、机の上での位置に合わせて置きます。 | Synergy 1には自動検出がなく、IPアドレスを入力します。Synergy 3とSynergy 4 Dragonは、PCを自動的に見つけます[^features]。画面上でドラッグしてPCを並べるかどうか：未確認。 |
| メンテナンス | バージョン0.19.2は2026-12-25にリリースされました。最初の公開リリースは0.19.0で、2026-12-22にリリースされました。RoamKeyは自動では更新されません。新しいバージョンは手動でインストールします。 | 2026-12-24のダウンロードページには、Synergy 1 v1.22.5（2026年12月16日）、Synergy 3 v3.9.1（2026年10月29日）、Synergy 4 Dragon Beta v4.2.0（2026年12月21日）と表示されていました[^sdownload]。Synergyは、3つとも開発が続けられ、新機能と修正が加わっていると述べています[^sdeskflow]。 |

## Synergyのほうが向いている場合

- **プログラムの背後に会社がほしい。** Synergyは、自らを、オープンソースのプロジェクトであるDeskflowをもとにした商用製品と説明しています。会社はリリースの公開前にテストし、カスタマーサポートを提供し、ビジネス向けのライセンスには、優先サポート、設定のロック、多数のPCへのインストールの支援が加わります[^sdeskflow]。RoamKeyでは、バグや質問はGitHubのissueの一覧に寄せます。
- **長期サポートのLinuxディストリビューションを使っている。** Synergy 1は、Ubuntu 22.04やRocky Linux 8など、そうしたディストリビューションに対応しています[^sdeskflow]。RoamKeyには、Linux用のパッケージがまだなく、ソースからビルドします。
- **LinuxのPCがX11で動いている。** Synergyは、3つの製品すべてが、WaylandだけでなくX11でも動作すると述べています[^sdeskflow]。RoamKeyでは、X11のLinuxのPCは操作されることしかできません。
- **Intel Macや古いmacOSがある。** Synergyは、macOS 12以降を、Apple siliconとIntelの両方で挙げています[^features]。RoamKeyのインストーラーには、Apple siliconとmacOS 15以降が必要で、Intel Macでは、RoamKeyをソースからビルドします。
- **PCの間で画像をコピーする。** Synergyのどのティアも、テキストと画像をコピー＆ペーストします[^features]。RoamKeyが同期するのはプレーンテキストとファイルで、画像は同期しません。
- **先に試して、1回だけ支払いたい。** 個人向けライセンスは買い切りで、カード不要の30日間の無料試用と、30日以内の返金があります[^purchase]。
- **長い歴史を重視する。** Synergyは2001年に最初にリリースされ、2008年に会社が引き継ぎました[^about]。

## RoamKeyのほうが向いている場合

- **支払いやティアの選択をしたくない。** RoamKeyは無料で、すべての機能が1つのダウンロードに入っています。暗号化、クリップボードの同期、ファイルのコピー、任意の台数のPCです。Synergyでは、ティアがPCの台数を決め、Synergy 1とSynergy 3では、TLSが含まれるかどうかも決めます[^features]。
- **MacとWindows PCの間でファイルをコピーする。** RoamKeyは、macOSとWindowsの間で、コピー＆ペーストでファイルとフォルダをコピーします。Windowsでは新しい機能で、さらなる検証が必要です。Synergy 1とSynergy 3には、ファイル転送が載っていません[^features]。[ファイルのコピー](/docs/copying-files/)を参照してください。
- **アカウントも認証もいらない。** RoamKeyには、サインインするものも、認証するものもありません。Synergy 1またはSynergy 3の個人向けライセンスは、プログラムの初回起動時に認証されます[^purchase]。Synergy 4 Dragonには、アーリーアクセスの間、認証がありません[^features]。
- **会社がソフトウェアの費用を支払う。** RoamKeyのライセンスは、誰にでも1つで、別のビジネス向けのエディションはありません。Synergyでは、会社がSynergyの費用を支払う、払い戻す、展開する、管理する場合には、Businessライセンスが必要で、自分のお金で支払う場合は、仕事で使うとしても、個人向けライセンスが適切だと、購入ページに書かれています[^purchase]。

RoamKeyには、ここで重要な制限もあります。バージョン0.19.0は最初の公開リリースで、画像とリッチテキストは同期されず、Linuxにはパッケージもファイルのコピーもまだありません。完全な一覧は、[対応OS](/docs/os-support/)にあります。

## 乗り換えるには

1. キーボードとマウスを共有するすべてのPCに、RoamKeyをインストールします。インストーラーは[ダウンロードページ](/download/)にあり、詳細は[インストール](/docs/installation/)にあります。
2. すべてのPCでRoamKeyを開き、キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。見覚えのあるPCをそれぞれ並びにドラッグします。各手順は[はじめに](/docs/getting-started/)にあります。
3. 机に合うように、タイルをドラッグします。

![RoamKey：「このPCをメインPCにする」をクリックし、二台のPCのカードを並びにドラッグすると、接続済みのタイルになります](/media/setup.en.webp)

RoamKeyには、ライセンスキーもアカウントもいらないため、ほかに設定するものはありません。ほかのプログラムと比べるには、[ソフトウェアKVMプログラムの概要](/compare/software-kvm-overview/)を参照してください。

[^features]: Synergyのウェブサイト、製品とティアごとの機能、<https://symless.com/synergy/features>。
[^purchase]: Synergyのウェブサイト、購入ページ、<https://symless.com/synergy/purchase>。
[^sdownload]: Synergyのウェブサイト、ダウンロードページ、<https://symless.com/synergy/download>。
[^sdeskflow]: Synergyのウェブサイト、SynergyとDeskflowについてのページ、<https://symless.com/synergy/deskflow>。
[^about]: Synergyのウェブサイト、会社概要のページ、<https://symless.com/synergy/about>。
[^shome]: Synergyのウェブサイト、ホームページ、<https://symless.com/synergy>。
[^forks]: Deskflowのwiki、「Project Forks」、<https://github.com/deskflow/deskflow/wiki/Project-Forks>。
