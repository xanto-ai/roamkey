---
title: "RoamKeyの設定ファイル：config.tomlの解説"
description: config.tomlの場所、コピーして使える例、4つの共有スイッチ、CommandをControlとして使う設定、修飾キーで端をまたぐ設定、接続先アドレスを説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: 設定ファイルについてのこのページのタイトルと、暗い背景に置いたRoamKeyのロゴ
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKeyは、起動時にファイル`$XDG_CONFIG_HOME/roamkey/config.toml`を読み込み、そこに記載されたPCを読み込みます。`$XDG_CONFIG_HOME`の既定は`~/.config/`で、Windowsでは設定が`%LOCALAPPDATA%\RoamKey\`にあります。ファイルを作るには、下の例をコピーしてください。接続のオプションは、設定ウインドウでも指定できます。

## 設定例

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position`には`left`、`right`、`top`、`bottom`を指定できます。

![config.tomlのpositionは、PCがメインPCのどちら側にあるかを示します。rightをleftにすると、タイルは反対側になります](/media/config-file.webp)

`release_bind`のキーの記号は、[input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs)の名前に従います。これらの名前は変更される可能性があります。

## RoamKeyが自分で書き込むキー

キャンバスで作った並びは、`[arrangement]`テーブルに保存され、PCごとに`[[arrangement.cell]]`が1つ作られます（`fp`、`x`、`y`、`name`、`os`）。メインPCは`x = 0, y = 0`にあります。RoamKeyは、並びが変わるたびにこのテーブルを書き直し、各PCがそれぞれ自分のコピーを持ち、メインPCがそれを更新します。RoamKeyの動作中は編集しないでください。その変更は反映されず、上書きされます。

メインPCと参加の機能を使うと、RoamKeyはほかにもいくつかのキーを自分で書き込みます。

- トップレベル：`role`、`owner`、`owner_name`、`require_join_confirm`、`suspended`、`dismissed`、`discover_round`、`declined_rounds`、`handover_to`、`handover_approved`、および`[arrangement]`テーブル。
- RoamKeyが作った接続：`fingerprint`、`managed`、`entered`、`cell`。

これらを手書きすることは、通常ありません。説明は[DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys)にあります。

## 共有の既定値

どの接続にも、4つの共有スイッチがあります。クリップボードのテキストとファイルは別で、方向ごとに、PCごとのスイッチがあります。

| キー | 場所 | 意味 |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | ここでコピーしたテキストが、このPCへ送られる |
| `clipboard_receive` | `[[clients]]` | このPCでコピーしたテキストが、ここに反映される |
| `file_send` | `[[clients]]` | ここでコピーまたはドラッグしたファイルを、このPCへ送れる |
| `file_receive` | `[[clients]]` | このPCでコピーまたはドラッグしたファイルを、ここで受け取れる |

同じ4つのキーは、`[authorized_fingerprints."<fingerprint>"]`の各エントリにもあります。そこでは、`*_send`は「相手のPCからの接続を使って、その相手に送る」、`*_receive`は「その相手から受け取る」という意味です。両方のPCがどう連携するかは、[クリップボード同期のしくみ](/docs/clipboard-sync/)で説明しています。

- **新しい接続。** 追加した接続と承認したPCは、4つのスイッチがすべてオンの状態から始まります。設定ウインドウでは、**相手のPCとクリップボードを共有**、**相手のPCからクリップボードを受け取る**、**ファイルを送信**、**ファイルを受信**として表示されます。すでに承認済みのPCをもう一度承認しても、名前が更新されるだけで、スイッチの値は変わりません。
- **既存のエントリ。** エントリは、`config.toml`にある値のままです。
- **手書きしたファイル。** クリップボードのキーがなければ、オフとして扱われます。ファイルのキーがなければ、同じエントリのクリップボードのキーに従います。`file_send`は`clipboard_send`に、`file_receive`は`clipboard_receive`に従います。RoamKeyが初めてファイルを保存するときに、2つのファイルのキーが、trueかfalseかを明示して書き出され、以降は、ファイルのキーは独立します。`authorized_fingerprints`の短い書式`"<fingerprint>" = "name"`では、すべてのスイッチがオフです。

スイッチをオフにすると、すぐに反映され、再起動しても保たれます。

![設定ウインドウにある一つの接続の四つの共有スイッチ。クリップボード用が二つ、ファイル用が二つで、すべてオンです](/media/window-sharing.en.webp)

## MacでCommandをControlとして使う

Macでは、ほかのPCを操作する接続ごとに、オプションの**CommandをControlとして使う**スイッチがあります。既定ではオフです。相手のPCがWindowsやLinuxのときに便利で、Command+C、V、A、Zが、相手ではCtrl+C、V、A、Zとして届きます。

これは入れ替えではなく、一方向の別名です。物理的なControlキーは引き続きControlとして働き、そのクライアントに対しては、Commandは相手のSuperキーやWindowsキーとして働かなくなります。ファイルでは、`[[clients]]`エントリに`command_as_ctrl = true`を設定します。送信側のPCがmacOSでない場合、このキーは無視されます。

## 修飾キーを押したときだけ端をまたぐ

ほかのPCを操作する接続ごとに、オプションの**修飾キーを押したときだけ移動**スイッチがあります。オンにすると、選んだ修飾キーを押していない限り、そのクライアントの端へ動かしても何も起きません。キーを押している間は、自動的にまたぐ場合とまったく同じ動作になります。左右どちらのキーでも使えます。

設定ウインドウでは、Control、Alt/Option、Shift、Super/Command/Windowsから選びます。ファイルでは、`[[clients]]`エントリの設定は`require_crossing_modifier = true`と、`crossing_modifier = "control"`、`"alt"`、`"shift"`、`"super"`のいずれかです。既定はオフなので、既存のクライアントは自動的に端をまたぎます。

端でどの修飾キーが押されているかを報告するバックエンドでは、RoamKeyはポインタをロックしたり隠したりする前に、これを確認します。そのため、ブロックされた移動では、一瞬つかんで放すことなく、ポインタがローカルの画面の端にとどまります。スイッチがオフの間は、この確認はまったく行いません。

## 複数のアドレスを持つPC

複数のアドレスを持つPC、たとえば有線とWi-Fiを同時に使っているノートPCは、すべてのインターフェースのアドレスをmDNSで告知します。RoamKeyは、設定なしですべてを見つけます。すべてを同時に試して先に接続できたものを使うと、遅いWi-Fiの経路になることがあるため、選べるようになっています。

設定ウインドウの**接続先アドレス**のドロップダウンには、候補ごとに、IPアドレス、インターフェースの種類（有線またはWi-Fi）、遅延が表示されます。インターフェースの種類は相手のPCが告知したもので、遅延は軽量なバックグラウンドの測定によるものです。ドロップダウンには次の選択肢があります。

- **自動**：mDNSで告知された主要なインターフェースを優先しながら、すべての候補を同時に試します。自分から切り替えることはありません。
- **最速**（既定）：到達できる候補のうち遅延が最も小さいものを優先し、それを使い続けます。切り替わるのは、使用中の経路が切れたときか、別の経路がしばらくのあいだ大幅に速いときだけです。切り替えは再接続を意味し、再接続するとポインタはこのPCに戻されます。そのため、RoamKeyは、ポインタが最後にその相手に入ってから1時間は切り替えを控え（接続がどのみち置き換わる場合を除きます）、切り替えは相手ごとに5分に1回までとします。このモードは、設定なしでどのネットワークでも動作します。
- **特定のアドレス**：現在のネットワークでだけ、そのIPアドレスに接続を固定します。固定は維持されます（黙ってほかへ切り替えることはありません）。固定はネットワークのフィンガープリント（デフォルトゲートウェイのMACアドレス）に結び付いているため、自宅で設定した固定が、別のネットワークでの接続を妨げることはありません。そこでは、RoamKeyは基本の`mode`に戻ります。

`mode`は`[[clients]]`エントリに保存されます。ネットワークごとの固定は、ネットワークのフィンガープリントをキーにした`network_locks`テーブルに、数値のIPアドレスだけで保存されます。検出されたアドレス、遅延、インターフェースの表示は、その時点の状態であり、保存されません。
