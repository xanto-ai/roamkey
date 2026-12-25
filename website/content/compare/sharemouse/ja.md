---
title: RoamKeyとShareMouseの比較
description: ShareMouseは、個人向けの無料版がある、WindowsとmacOS向けの商用ソフトウェアです。各エディションとRoamKeyとの違いを、出典付きで説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouseは、WindowsとmacOS向けの商用ソフトウェアで、Free、Standard、Professionalのエディションがあります[^shop][^dl]。RoamKeyは、macOS、Windows、Linux向けの無料のオープンソースのソフトウェアで、エディションは1つだけです。ShareMouseは、WindowsとmacOSを使っていて、より多機能なクリップボード、モニターの機能、メインPCのないセットアップがほしく、そのために有料のエディションを受け入れる人向けです。RoamKeyは、常にオンの暗号化を備えた無料のプログラムを1つだけ使いたい人、仕事で使う人、Linuxで使う人向けです。

![RoamKey：三台のPCに三組のキーボードとマウス。そのうち二組が机から外れ、一組だけで三台すべてを操作できます](/media/one-desk.webp)

## 比較表

| | RoamKey | ShareMouse |
| --- | --- | --- |
| 価格とライセンス | 無料。GPL-3.0-or-later。有料プランも、PCの台数の制限もありません。 | Free、Standard、Professionalの3つのエディションがある商用ソフトウェア。有料のエディションは、買い切りで、永続のライセンスと12か月のメンテナンスが含まれ、返金の方針はありません[^shop]。StandardとProfessionalの価格：未確認。Freeエディションは個人利用向けです[^home]。PCの台数：Freeは2台、Standardは2台、Professionalは最大9台[^shop]。ダウンロードしたものは、30分間すべての機能を試せ、再起動後にさらに30分試せます[^dl]。 |
| 対応OS | Apple silicon搭載のmacOS 15以降と、64ビット版Windows 10以降のインストーラー。Linuxはソースからビルドし、Waylandのデスクトップが対象です。X11では、LinuxのPCは操作されることはできますが、ほかのPCを操作することはできません。 | 「ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27」[^dl]。Linuxには対応しておらず、現時点で予定もありません。iPhone、iPad、Androidにも対応していません[^faq]。 |
| アカウントや特別なハードウェア | アカウントもライセンスキーも不要。メインPCは、キーボードとマウスをつないでいるPCです。 | アカウントが必要かどうか：未確認。私たちが読んだページには記載がありません。有料のエディションは、ライセンスの認証時に、短時間のインターネット接続が必要です。ShareMouseはローカルネットワーク向けで、インターネットを越えては使えません[^faq]。 |
| クリップボードとファイル | プレーンテキスト（1回のコピーにつき100 MiBまで）。macOSとWindowsでのファイルとフォルダ（Windowsでは新機能でさらなる検証が必要、Linuxはまだ非対応）。画像とリッチテキストは同期されません。 | 有料のエディションでは、クリップボードが「formatted text, bitmaps, files and folders containing multiple files」を運びます[^features]。ファイルとフォルダはドラッグ＆ドロップでき[^drag]、MacとWindowsの間でもできます[^shop]。クリップボードは、コピーした瞬間ではなく、受け取る側のPCで専用のペーストのホットキーを押したときに転送されます[^clip]。Freeエディションには、クリップボードの共有も、ファイルのドラッグ＆ドロップもありません[^shop]。 |
| 暗号化 | 常にオン：キーボードとマウスの入力はDTLS、ファイルはTLS。 | 暗号化は、任意のパスワード保護とともに提供されます[^features]。パスワードを設定すると、ネットワークのデータ（キーボード入力、マウスの座標、クリップボードの転送、ファイルの送信）がAES 128（CBCモード）で暗号化されます[^net]。パスワード保護があるのは、StandardとProfessionalだけです[^shop]。 |
| セットアップ | すべてのPCでRoamKeyを開き、キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。ほかのPCは自動的に見つかるので、それぞれを並びにドラッグし、机の上での位置に合わせて置きます。 | 既定では、ShareMouseは、ローカルネットワーク上のほかのShareMouseのインストールをすべて、自動的にセットアップに加えます[^net]。自らを「Zero configuration」と説明し、モニターの位置も自分で判断します。固定のメインPCはなく、どのPCでもほかのPCを操作できます[^features]。モニターを手動で並べること：未確認。 |
| メンテナンス | バージョン0.19.2は2026-12-25にリリースされました。最初の公開リリースは0.19.0で、2026-12-22にリリースされました。RoamKeyは自動では更新されません。 | ダウンロードページには、WindowsとMacのどちらもバージョン7.0.33が、12/15/2026にリリースされたと表示されています[^dl]。 |

## ShareMouseのほうが向いている場合

- **クリップボードで書式付きテキスト、画像、フォルダを扱いたい。** ShareMouseの有料のエディションは、書式付きテキスト、ビットマップ、ファイル、フォルダを運びます[^features]。RoamKeyが同期するのはプレーンテキストとファイルで、画像とリッチテキストは同期しません。
- **どのキーボードからでも操作したい。** ShareMouseには固定のメインPCがなく、どのPCでもほかのPCを操作できます[^features]。RoamKeyでは、ほかのPCへ移るのはメインPCのキーボードとマウスだけで、別のPCに引き継ぐには、**代わりにこのPCをメインPCにする**を使います。
- **自分で設定してほしい。** ShareMouseは、ローカルネットワーク上のほかのインストールを自分で加え[^net]、モニターの位置を判断します[^features]。
- **モニターの機能が必要。** エディションの表には、Professionalエディションの機能として、1台のモニターを複数のPCで共有すること、PCをロックしてスクリーンセーバーを一緒に開始すること、リモートのWindows PCにCTRL-ALT-DELを送ることが載っています[^shop]。
- **MacがmacOS 14である。** ShareMouseは、macOS 14-15と26-27を挙げています[^dl]。RoamKeyのインストーラーには、Apple siliconのmacOS 15以降が必要です。
- **ポータブル版がほしい。** ShareMouseのダウンロードページには、WindowsとMac向けのポータブル版があります[^dl]。

## RoamKeyのほうが向いている場合

- **仕事で使う。** RoamKeyのライセンスは、誰にでも1つです。ShareMouseのFreeエディションは個人ユーザー向けで[^home]、合計で2つを超える画面がある場合、企業や組織で使う場合、有料の機能を使う場合、その作業で収入を得る場合には、有料のエディションが必要です[^freeware]。
- **常に暗号化したい。** RoamKeyは、キーボードとマウスの入力をDTLS、ファイルをTLSで、常に暗号化します。ShareMouseでは、暗号化はパスワードを設定したときに始まり[^net]、パスワード保護は有料のエディションのものです[^shop]。
- **机にLinuxのPCがある。** RoamKeyはLinuxではソースからビルドし、Waylandのデスクトップに対応しています。ShareMouseはLinuxに対応していません[^faq]。
- **PCが多い。** RoamKeyには、PCの台数の上限がありません。ShareMouse Professionalは最大9台、ほかの2つのエディションは2台です[^shop]。
- **ソースコードを読みたい。** RoamKeyはGPL-3.0-or-laterライセンスのフリーソフトウェアで、コードは公開されています。

RoamKeyにも制限があります。画像と書式付きのテキストは同期されず、Windowsとの間のファイルのコピーは新しい機能です。

## 乗り換えるには

RoamKeyにはメインPCがあるため、まずどのPCにキーボードとマウスがあるかを決めてください。

1. [ダウンロードページ](/download/)から、すべてのPCにRoamKeyをインストールします。
2. キーボードとマウスがあるPCで、**このPCをメインPCにする**をクリックします。
3. 見覚えのあるPCのカードをそれぞれ並びにドラッグします。新しいPCには、それまで何も送られません。
4. 机に合うように、タイルをドラッグします。

あとで別のキーボードから操作したいときは、そのPCで**代わりにこのPCをメインPCにする**をクリックします。並びは変わりません。[メインPCの変更](/docs/changing-the-host/)と[クリップボード同期](/docs/clipboard-sync/)を参照してください。ほかのプログラムは、[概要](/compare/software-kvm-overview/)にあります。

![RoamKey：操作される側のPCのウインドウ。メインPCに接続済みで、「切断」と「代わりにこのPCをメインPCにする」のボタンがあります](/media/window-member.en.webp)

[^home]: ShareMouseのウェブサイト、ホームページ、<https://www.sharemouse.com/>。
[^shop]: ShareMouseのウェブサイト、エディションの表があるショップのページ、<https://www.sharemouse.com/shop/>。
[^freeware]: ShareMouseのウェブサイト、Freeエディションの条件、<https://www.sharemouse.com/shop/freeware/>。
[^dl]: ShareMouseのウェブサイト、ダウンロードページ、<https://www.sharemouse.com/download/>。
[^faq]: ShareMouseのウェブサイト、よくある質問、<https://www.sharemouse.com/faq/>。
[^features]: ShareMouseのウェブサイト、機能、<https://www.sharemouse.com/features/>。
[^clip]: ShareMouseのウェブサイト、クリップボードの共有、<https://www.sharemouse.com/features/clipboard-sharing/>。
[^drag]: ShareMouseのドキュメント、ドラッグ＆ドロップ、<https://www.sharemouse.com/doc/drag-drop/>。
[^net]: ShareMouseのドキュメント、ネットワークの設定、<https://www.sharemouse.com/doc/settings/network/>。
