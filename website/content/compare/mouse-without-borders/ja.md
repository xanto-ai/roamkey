---
title: "Mouse Without BordersとMac：RoamKeyとの比較"
description: Mouse Without BordersはPowerToysの一部で、動作要件にはWindowsしか載っていません。macOS、Windows、LinuxのRoamKeyとの違いを、出典付きで説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: この比較のタイトルと、RoamKeyのロゴ
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Bordersは、Microsoftが提供する無料のオープンソースのユーティリティ集、Microsoft PowerToysの中にあるツールです[^pt]。1組のキーボードとマウスで、最大4台のPCを操作でき[^mwb]、PowerToysのシステム要件に載っているのはWindowsだけです[^ptinstall]。RoamKeyは、macOS、Windows、Linuxで動作します。机のすべてのPCがWindowsで、4台以下なら、Mouse Without Bordersは適した選択です[^mwb]。RoamKeyは、MacやLinuxのPCもある机や、4台を超えるPCがある場合向けです。

![RoamKey：ポインタがMacからWindowsのPCへ移動し、同じキーボードでそこにテキストを入力して、ポインタが戻ってきます](/media/mac-windows.webp)

## 比較表

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| 価格とライセンス | 無料。GPL-3.0-or-later。 | Microsoft PowerToysの一部として、無料のオープンソースです[^pt]。PowerToysはMIT Licenseです[^ptlicense]。 |
| 対応OS | Apple silicon搭載のmacOS 15以降と、64ビット版Windows 10以降のインストーラー。Linuxはソースからビルドし、Waylandのデスクトップが対象です。X11では、LinuxのPCは操作されることはできますが、ほかのPCを操作することはできません。 | Windows 11、またはWindows 10 バージョン2004（20H1、ビルド19041）以降で、x64またはARM64プロセッサ。要件に載っているのはWindowsだけで、ページにはmacOSもLinuxも書かれていません[^ptinstall]。 |
| アカウントや特別なハードウェア | アカウントは不要。メインPCは、キーボードとマウスをつないでいるPCです。PCの台数に上限はありません。 | アカウントが必要かどうか：未確認。ページには記載がありません。2台のPCは、セキュリティキーでつなぎます。一方のPCで生成し、最初のPCの名前とともに、もう一方で入力します。最大4台のPC[^mwb]。 |
| クリップボードとファイル | プレーンテキスト（1回のコピーにつき100 MiBまで）。macOSとWindowsでの、どんなサイズのファイルとフォルダも（Windowsでは新機能でさらなる検証が必要、Linuxはまだ非対応）。画像とリッチテキストは同期されません。 | クリップボードが共有され、ファイルがマシンの間で転送されます。ファイルはクリップボードを通じてコピーされ、上限は100 MBです。コピー＆ペーストは1つのファイルで動作し、ドラッグ＆ドロップも同様ですが、ネットワーク上のファイルでは動作しません。フォルダや複数のファイルは、先にzipファイルにする必要があります[^mwb]。クリップボードを通じた画像：未確認。 |
| 暗号化 | 常にオン：キーボードとマウスの入力はDTLS、ファイルはTLS。 | 未確認。ドキュメントにはセキュリティキーの説明があり、接続が暗号化されているかどうかは書かれていません[^mwb]。 |
| セットアップ | すべてのPCでRoamKeyを開き、キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックします。ほかのPCは自動的に見つかるので、それぞれを並びにドラッグし、机の上での位置に合わせて置きます。 | PowerToysの設定で行います。ほかのPCの名前とセキュリティキーを手動で入力し、デバイスのアイコンを順にドラッグします。配置は1列、または2×2の格子です。サービスとしてインストールすると、ロック画面や、昇格した権限で動作するプログラムも操作できます。Microsoftは、これにより追加のセキュリティリスクが生じると警告しています[^mwb]。自動検出：未確認。 |
| メンテナンス | バージョン0.19.2は2026-12-25にリリースされました。最初の公開リリースは0.19.0で、2026-12-22にリリースされました。RoamKeyは自動では更新されません。 | PowerToysの最新のリリースは「Release v0.103.3551」で、2026-12-22に公開されました[^ptlatest]。リポジトリはアーカイブされておらず、最後のプッシュは2026-12-24です[^ptrepo]。ドキュメントのページは、2026-06-13に最後に更新されました[^mwb]。 |

## Mouse Without Bordersのほうが向いている場合

- **すべてのPCがWindowsである。** Mouse Without BordersはMicrosoftが提供し、無料で、PowerToysの一部です[^pt]。
- **すべてのPCで同時に入力したい。** ショートカットで、すべてのPCに同じ入力を送れ、別のショートカットで、すべてをロックできます[^mwb]。
- **ロック画面や昇格したプログラムが必要。** サービスとしてインストールすると、Mouse Without Bordersは、ロック画面と、昇格した権限で動作するプログラムを操作できます[^mwb]。
- **ARM64プロセッサのWindows PCがある。** PowerToysはx64とARM64を挙げています[^ptinstall]。RoamKeyのWindows用のインストーラーはx64のビルドです。
- **4台以内で、一度に1つのファイルで足りる。** その範囲なら、クリップボードと、100 MBまでの単一のファイルに対応しています[^mwb]。

## RoamKeyのほうが向いている場合

- **机にMacやLinuxのPCがある。** RoamKeyには、macOSとWindows用のインストーラーがあり、Linuxではソースからビルドします。1組のキーボードとマウスが、3つのOSの間で使えます。設定は、チュートリアル[MacとWindowsでキーボードとマウスを共有する](/guides/share-keyboard-and-mouse-between-mac-and-windows/)で説明しています。
- **PCが4台を超える。** RoamKeyには、PCの台数の上限がありません。キャンバスの上で、どの側にも置け、ポインタは複数のPCを続けてまたげます。
- **フォルダや多数のファイルをコピーする。** macOSとWindowsの間で、RoamKeyは、1つでも複数でも、フォルダ全体でも、どんなサイズでもコピーでき、ペーストしたときに送られます。Windowsでは新しい機能で、さらなる検証が必要です。[ファイルのコピー](/docs/copying-files/)を参照してください。
- **接続が暗号化されていると分かっていたい。** RoamKeyは、キーボードとマウスの入力をDTLS、ファイルをTLSで、常に暗号化し、PCごとに専用の証明書があります。
- **名前やキーを入力したくない。** メインPCがローカルネットワーク上のほかのPCを自分で見つけ、新しいPCには、並びにドラッグするまで何も送られません。

RoamKeyにも制限があります。画像と書式付きのテキストは同期されず、Windowsとの間のファイルのコピーは新しい機能です。

## 乗り換えるには

すべてのPCがWindowsで、今の環境で必要なことができているなら、変更する必要はありません。Macが机に加わったときは、Windows PCも含めて、すべてのPCにRoamKeyを入れます。

1. [ダウンロードページ](/download/)からインストーラーを入手します。Windowsのインストーラーに、管理者権限は不要です。初回の起動時に、Windowsファイアウォールにまだ規則がなければ、RoamKeyは管理者の確認を一度だけ求め、規則を追加します。
2. キーボードとマウスがあるPCで**このPCをメインPCにする**をクリックし、ほかのPCをそれぞれ並びにドラッグします。Macでは、先にmacOSが「アクセシビリティ」と「入力監視」の許可を求めます。

![RoamKey：メインPCのウインドウ。キャンバスに接続済みのPCが一台あり、その下に、追加を待つ新しいPCのカードが二枚並んでいます](/media/window-allow.en.webp)

すべての手順は[はじめに](/docs/getting-started/)にあり、ほかのプログラムは[概要](/compare/software-kvm-overview/)にあります。

[^pt]: Microsoft Learn、Microsoft PowerToys、<https://learn.microsoft.com/en-us/windows/powertoys/>。
[^mwb]: Microsoft Learn、Mouse Without Borders、<https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>。
[^ptinstall]: Microsoft Learn、PowerToysのインストール、<https://learn.microsoft.com/en-us/windows/powertoys/install>。
[^ptlicense]: PowerToysのリポジトリ、ライセンスファイル、<https://github.com/microsoft/PowerToys/blob/main/LICENSE>。
[^ptlatest]: GitHubのインターフェース、PowerToysの最新のリリース、<https://api.github.com/repos/microsoft/PowerToys/releases/latest>。
[^ptrepo]: GitHubのインターフェース、PowerToysのリポジトリ、<https://api.github.com/repos/microsoft/PowerToys>。
