---
title: MacとWindows PCの間で使える無料のソフトウェアKVM
description: MacとWindows PCの間で1組のキーボードとマウスを共有できる無料のプログラムを紹介します。それぞれが何をコピーし何を暗号化するか、対象外の名前も、出典付きで説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey、Deskflow[^dreadme]、Lan Mouse[^lmreadme]は、無料のオープンソースで、macOSとWindowsの両方で動きます。ShareMouseにも、この組み合わせで使える個人向けの無料エディションがありますが、クリップボードの共有はありません[^smshop]。RoamKeyは、2台のPCの間でプレーンテキストとファイルをコピーできます。MacのインストーラーにはApple siliconとmacOS 15以降が必要です。Deskflowもクリップボードを共有し、IntelのMacにも対応しています[^dreadme]。Lan Mouseは、クリップボードの共有にまだ対応していません[^lmreadme]。

![RoamKey：ポインタがMacからWindowsのPCへ移動し、同じキーボードでそこにテキストを入力して、ポインタが戻ってきます](/media/mac-windows.webp)

## この組み合わせで使える無料のプログラム

表では、同じ机の上にMac 1台とWindows PC 1台を置く場合に大事な点だけを見ています。「未確認」は、2026-12-24に読んだページがその質問に答えていないことを表します。

| プログラム | 無料の範囲 | Mac | PC | コピーと貼り付け | 暗号化 |
| --- | --- | --- | --- | --- | --- |
| RoamKey | すべての機能。GPL-3.0-or-later。自宅でも仕事でも | Apple silicon搭載のmacOS 15以降。署名と公証のあるインストーラー | 64ビット版Windows 10以降。署名のあるインストーラー | 1回につき100 MiBまでのプレーンテキストと、ファイル。画像は対象外 | 常にオン[^rk] |
| [Deskflow](/compare/deskflow/) | すべての機能。OpenSSLの例外付きのGPL-2.0[^dreadme] | Apple siliconではmacOS 13以降、IntelではmacOS 12以降。アプリは公証を受けていない[^dreadme] | Windows 10 v1809以降。Visual C++ Redistributableも必要[^dreadme] | クリップボードの共有[^dreadme]。ファイル：未確認 | TLS。デフォルトでオン[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | すべての機能。GNU GPL version 3[^lmlicense] | IntelとARM向けのパッケージ。アプリは公証を受けていない[^lmreadme]。macOSの最低バージョン：未確認 | インストーラー、または`winget install lan-mouse`[^lmreadme]。Windowsの最低バージョン：未確認 | まだ非対応[^lmreadme] | すべての通信。DTLSを使用[^lmreadme] |
| [ShareMouse](/compare/sharemouse/)のFreeエディション | 個人使用。画面1つのPC 2台まで[^smshop] | macOS 14-15と26-27[^smdl] | Windows 10と11[^smdl] | Freeエディションにはない[^smshop] | Freeエディションにはない。暗号化はパスワードを設定すると有効になり[^smnet]、パスワード保護は有料のエディションだけにある[^smshop] |

Input LeapとBarrierは無料で[^illicense][^blicense]、どちらも両方のOSを挙げています[^ilreadme][^breadme]。ただし、どちらも開発が続いていません。Input Leapのリポジトリは2026年7月26日にアーカイブされ[^ilreadme]、Barrierの最後のリリースノートは、もう保守されていないと書いています[^b240]。新しい環境をこれらで始めることはおすすめしません。すでにどちらかを使っている場合は、[それぞれのページ](/compare/input-leap-and-barrier/)を見てください。

## 名前は出てくるが、当てはまらないもの

同じ検索で、次の4つの名前に出会うことがあります。どれも別の用途のもので、手持ちのどんなマウスでもMacとWindows PCをつなげる無料のプログラムではありません。

- **Mouse Without Borders**は無料ですが[^ptlicense]、システム要件に載っているのはWindowsだけです[^ptinstall]。Windows PC 2台なら、[有力な候補](/compare/mouse-without-borders/)です。
- **Universal Control**は、MacとiPadをつなぎます[^uc]。Windows PCは加われません。
- **Synergy**は両方のOSで動き、30日間は無料で試せます。その後は有料の製品です。たとえばSynergy 3 Liteは$49で、1回払いです[^spurchase]。
- **Logitech Flow**はWindowsとmacOSの間で使えますが、Flowに対応したマウスが必要です[^flow]。すでに持っているなら、まずこちらを見てください。

## 2台のPCにはどれがよいか

- **Apple siliconのMacで、2台の間でファイルをコピーする：** RoamKey。ふだんのコピーと貼り付けで、ファイルとフォルダーを双方向にコピーできます。Windowsでは新しい機能で、さらにテストが必要です。
- **IntelのMac、またはmacOS 15より古いもの：** Deskflow。IntelではmacOS 12から、Apple siliconではmacOS 13からです[^dreadme]。RoamKeyには、これらのMac向けのインストーラーがありません。Lan Mouseには、IntelのMac向けのパッケージもあります[^lmreadme]。
- **長い文章をよくコピーする：** Deskflow。クリップボードの上限はメガバイト単位の設定です[^dconfig]。RoamKeyは1回のコピーにつき100 MiBまでのプレーンテキストを扱えますが、長いテキストのコピーは新しい機能で、Windowsではまだ検証していません。
- **ポインタとキーだけが重要：** Lan Mouseならクリップボードなしでそれができます[^lmreadme]。ShareMouseのFreeエディションも、個人使用なら同じです[^smshop]。
- **仕事のPC：** RoamKey、Deskflow、Lan Mouse。無料のShareMouseは、会社での使用や、収入を得る仕事での使用を想定していません[^smfreeware]。

## ここでのRoamKeyについて

RoamKeyは、私たち自身のプログラムです。Mousehopを改変したもので、Mousehop自身がlan-mouseのフォークです[^rk]。この組み合わせでの制限は次のとおりです。画像とリッチテキストは同期されません。自動では更新されないので、新しいバージョンは自分でダウンロードします。2026-12-22のバージョン0.19.0が最初の公開リリースなので、2001年にさかのぼるDeskflowよりも、実績ははるかに短くなっています[^dreadme]。

その代わり、設定はほとんどありません。両方のPCで開き、キーボードとマウスがあるほうをメインPCに選び、もう一方を並びにドラッグします。ふつうはアドレスを入力する必要がなく、アカウントも有料のプランもありません。

![RoamKey：「このPCをメインPCにする」をクリックし、二台のPCのカードを並びにドラッグすると、接続済みのタイルになります](/media/setup.en.webp)

[MacとWindows PCの間でキーボードとマウスを共有する](/guides/share-keyboard-and-mouse-between-mac-and-windows/)では、macOSが求める権限を含め、手順を順に説明しています。インストーラーは[ダウンロードのページ](/download/)にあります。

[^rk]: RoamKey バージョン0.19.2のREADME、<https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>。暗号化はガイドに記載されています、<https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#encryption>。
[^dreadme]: Deskflowのリポジトリ、README、<https://github.com/deskflow/deskflow>。
[^dconfig]: Deskflowのリポジトリ、設定のドキュメント、<https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>。
[^lmreadme]: Lan Mouseのリポジトリ、README、<https://github.com/feschber/lan-mouse>。
[^lmlicense]: Lan Mouseのリポジトリ、ライセンスのファイル、<https://github.com/feschber/lan-mouse/blob/main/LICENSE>。
[^smshop]: ShareMouseのウェブサイト、エディションの表があるショップのページ、<https://www.sharemouse.com/shop/>。
[^smdl]: ShareMouseのウェブサイト、ダウンロードページ、<https://www.sharemouse.com/download/>。
[^smnet]: ShareMouseのドキュメント、ネットワークの設定、<https://www.sharemouse.com/doc/settings/network/>。
[^smfreeware]: ShareMouseのウェブサイト、フリーウェアの方針、<https://www.sharemouse.com/shop/freeware/>。
[^ilreadme]: Input Leapのリポジトリ、READMEとアーカイブの通知、<https://github.com/input-leap/input-leap>。
[^illicense]: Input Leapのリポジトリ、ライセンスのファイル、<https://github.com/input-leap/input-leap/blob/master/LICENSE>。
[^breadme]: Barrierのリポジトリ、README、<https://github.com/debauchee/barrier>。
[^blicense]: Barrierのリポジトリ、ライセンスのファイル、<https://github.com/debauchee/barrier/blob/master/LICENSE>。
[^b240]: Barrier、v2.4.0のリリースノート、<https://github.com/debauchee/barrier/releases/tag/v2.4.0>。
[^ptinstall]: Microsoft Learn、PowerToysのインストール、<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToysのリポジトリ、ライセンスのファイル、<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^uc]: Appleサポート、Universal Controlに関する記事102459、<https://support.apple.com/en-us/102459>。
[^spurchase]: Synergyのウェブサイト、購入ページ、<https://symless.com/synergy/purchase>。
[^flow]: Logitech、Flowの製品ページ、<https://www.logitech.com/en-us/software/flow.html>。
