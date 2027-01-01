---
title: RoamKey 0.19.5
description: ディスプレイサービスの再起動後もMacを操作でき、見えない仮想ディスプレイにポインターが移動しないようにします。
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: RoamKey 0.19.5の文字とRoamKeyのロゴ
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5は2026年12月30日にリリースされました。操作中のMacに入れなくなったり、見えないディスプレイへポインターが移動したりするmacOSの問題を2つ修正しています。直前の公開版は0.19.2です。

![操作されているMacのウィンドウで、Studio MacがMacBookに接続され、「Disconnect」と「Make This the Host Instead」ボタンが表示されている](/media/window-member.en.webp)

## ディスプレイサービスの再起動後もMacを操作できる

Macの画面が黒くなり、Macを再起動していないのにmacOSがパスワードを求めた場合、RoamKeyが動作し続けても、そのMacのディスプレイとの有効な接続が失われることがありました。その後ポインターはMacに入れず、RoamKeyを終了したり新しい版をインストールしたりしても、残ったバックグラウンドプロセスは置き換わりませんでした。

0.19.5では、バックグラウンドプロセスは起動元のアプリと一緒に終了し、起動時に残っていたプロセスをRoamKeyが置き換えます。ポインターを移動するMacにこの版をインストールしてください。特にそのMacでこの問題が起きていた場合は必ず行ってください。

## ポインターを見えるディスプレイにとどめる

リモート操作プログラムによっては、モニターの隣に仮想ディスプレイを追加します。以前のRoamKeyでは、クリックは効くのに何も見えないそこへポインターが移動することがありました。RoamKey 0.19.5は、実ディスプレイとAirPlayディスプレイだけを使います。モニターのないMacでは、引き続き仮想ディスプレイを使うため操作できます。

## すべてのコンピューターをアップグレードする

すべてのコンピューターに0.19.5をインストールし、同じ版で動かしてください。このリリースでWindowsの動作は変わりませんが、すべてを同じ版にするとホストと操作されるコンピューターの違いを避けられます。

macOSインストーラーはAppleの公証を受けています。Windowsのインストーラー、メインプログラム、アンインストーラーには署名とタイムスタンプがあります。[ダウンロードページ](/download/)からインストーラーを取得するか、[GitHubのリリース](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]を確認してください。以前の版に上書きしても設定と接続は保持されます。

[^release]: RoamKey 0.19.5のリリースノートと配布物、<https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>。
