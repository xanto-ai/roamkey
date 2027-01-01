---
title: PC間のクリップボード同期のしくみ
description: RoamKeyのクリップボード同期が送る内容、方向ごと・PCごとのスイッチ、パスワード管理アプリを同期から外す方法、制限事項を説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: クリップボード同期についてのこのページのタイトルと、暗い背景に置いたRoamKeyのロゴ
product: 0.19.5
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

1台のPCでテキストをコピーして、別のPCでペーストできます。RoamKeyは、接続しているPCの間で、クリップボードを双方向に同期します。対象は、1回のコピーにつき100 MiBまでのプレーンテキストと、macOSとWindowsではファイルとフォルダです。新しい接続ではオンになっていて、PCの組ごとに、方向別にオフにできます。

![Macでコピーしたテキストを、WindowsのPCのウインドウにペーストしている様子](/media/clipboard.en.webp)

## 同期されるもの

- **テキスト**：macOS、Windows、Linux。コピーするとすぐに送られます。
- **ファイルとフォルダ**：macOSとWindows。ペーストしたときにだけ送られます。[ファイルをコピー、ドラッグする](/docs/copying-files/)を参照してください。

クリップボードのテキストは、並びの中でメインPCの隣にないPCにも届きます。まだ追加を待っているPCには何も届きません。[PCを追加する](/docs/adding-a-computer/)を参照してください。

## 方向ごとに1つのスイッチ

方向ごとに別々に制御され、その方向にクリップボードのテキストが流れるには、両方のPCが許可している必要があります。

| 方向 | `config.toml`のキー | 場所 | 設定ウインドウ |
| --- | --- | --- | --- |
| 送信 | `clipboard_send` | `[[clients]]`の各エントリ | **相手のPCとクリップボードを共有** |
| 受信 | `clipboard_receive` | `[authorized_fingerprints]`の各エントリ | **相手のPCからクリップボードを受け取る** |

`clipboard_send`がオンなら、このPCでコピーしたものがその相手のPCへ送られます。`clipboard_receive`がオンなら、その相手のPCからのクリップボードのテキストが、このPCのクリップボードに反映されます。

![クリップボードは方向ごとに専用のスイッチがあります。片方をオフにすると、その方向ではコピーが届かなくなり、もう一方の方向では届き続けます](/media/clipboard-direction.webp)

ファイルには、同じ2か所に専用のスイッチ`file_send`と`file_receive`があります。テキストは`clipboard_*`のキー、ファイルは`file_*`のキーで判断されるため、ファイルをオフにしてもテキストの同期は続き、その逆も同じです。各方向で、両方のPCが確認されます。

手書きの`config.toml`では、クリップボードのキーがなければオフとして扱われ、ファイルのキーがなければクリップボードのキーに従います。新しい接続の既定値は、[共有の既定値](/docs/configuration/#sharing-defaults)にあります。

## 操作される側のPCからのクリップボード

操作されるだけのPCには、自分を操作するPCに対応する`[[clients]]`エントリがありません。それでもクリップボードを送ることはできます。コピーした内容は、操作するPCがすでに持っている受信用の接続を通って戻ります。そのため、中央の1台がほかのPCを動かすことができ、すべてのPCを、ほかのすべてのPCのクライアントとして設定する必要はありません。両方のPCが許可します。

- **操作される側のPC**：操作するPCの`[authorized_fingerprints]`エントリで`clipboard_send = true`（設定ウインドウでは**相手のPCにクリップボードを送り返す**）。
- **操作する側のPC**：そのPCの`[[clients]]`エントリで`clipboard_receive = true`（設定ウインドウでは**相手のPCからクリップボードを受け取る**）。

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

操作する側のPCは、テキストを反映したうえで、ほかのクリップボードの相手にも転送するため、すべてのPCのクリップボードが同じ内容になります。操作される側のPCでのコピーは、操作する側のPCが接続している間だけ送られます。切断中に行ったコピーは、キューに入りません。

## アプリをクリップボードの同期から外す

共有しないアプリのリストでは、クリップボードの内容を決してほかへ送らないアプリを指定します。パスワード管理アプリ、機密性の高いエディタ、Appleのメッセージなどが対象です。RoamKeyは、コピーした瞬間に最前面にあったアプリを確認します。

設定ウインドウで、**クリップボードのプライバシー → 管理**を開きます。このPCで起動中のアプリを名前とアイコン付きで検索して選べる画面と、現在共有しないアプリの一覧があり、ワンクリックで削除できます。

![「クリップボードのプライバシー」ウインドウ。共有しないアプリが二つあり、さらに追加するための選択欄があります](/media/window-clipboard-privacy.en.webp)

`config.toml`では、このリストは`clipboard_suppress_apps`で、OSごとに1つの枠があります。

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

各PCは、自分のOSの枠だけを読み書きし、ほかの枠には触れません。そのため、たとえばdotfilesのリポジトリを使って、1つの設定ファイルを複数のPCで使っても、あるPCが自分の識別子を別のOSの枠に書き込んでしまうことはありません。

## macOSでの自動的な除外

macOSのRoamKeyは、リストに加えて、型[`org.nspasteboard.ConcealedType`](https://nspasteboard.org/)を持つクリップボードの内容も除外します。これは、1Password、Bitwarden、KeePassXC、そして最近のほとんどのパスワード管理アプリが使っているコミュニティの慣例で、リストに登録しなくてもコピーが除外されます。

## 3台以上のPC

RoamKeyが送るコピーには、すべて送信元のPCの証明書のフィンガープリントが付いています。RoamKeyは、各コピーの送信元と内容を1秒間記憶し、同じものを再び転送しません。そのため、3台以上のPCでも、コピーが出発点に戻ることはありません。AからB、Cへと送られても、Aには戻りません。

## 長いテキスト

長いテキストのコピーは新しい機能です。これまでに検証したのはmacOSだけで、WindowsとLinuxではまだ検証していません。

短いテキストは、コピーの告知と一緒に送られます。数キロバイトより長いテキストは、ファイルと同じ暗号化されたTCP接続を通じて、相手のPCがすぐに取得します。次の条件で動作します。

- **両方のPCに、長いテキストに対応したバージョンが必要です。** 古いバージョンのPCにも、短いテキストは引き続き届きます。
- **TCPポートに接続できる必要があります。** 番号は入力用のUDPポートと同じで、既定は`4252`です。[ファイアウォールとポート](/docs/command-line/#firewall-and-ports)を参照してください。
- **関係するのはクリップボードのスイッチだけです。** 長いテキストは、ファイル用のスイッチではなく、`clipboard_send`と`clipboard_receive`に従います。

テキストが上限を超えたとき、接続しているPCのバージョンが古くて長いテキストに対応していないとき、長いテキストが届かなかったときは、通知が表示されます。転送に時間がかかっている間は、テキストを受信しているという通知が1つ表示され、次に、ペーストできるようになったという通知が表示されます。WindowsとLinuxでは、これらの通知を表示するには、RoamKeyのウインドウのプロセスが動作している必要があります。バックグラウンドサービスだけが動作しているときは表示されず、ログには、通知が表示されなかったことだけが、その文面なしで記録されます。

Linuxでは、長いテキストに固有の制限もあります。

- クリップボードに長いテキストが入っている間は、その全体が1秒に2回読み取られます。Linuxには、変化に気づくための負荷の軽い方法がないためです。
- 同じ長いテキストをもう一度コピーしても、再び送られることはありません。間に別のものをコピーしてください。
- 除外リストは、テキストを読み取ったあとに確認されます。そのため、リストにあるアプリで長いテキストをコピーした直後に、ほかのアプリへ切り替えないでください。
- X11では、非常に長いテキストをペーストできないプログラムがある場合があります。決め手になるのはXサーバーの最大リクエストサイズで、多くの場合は16 MiB前後です。

## 制限事項

- **テキストとファイルだけ**で、ファイルはmacOSとWindowsだけです。画像やリッチテキスト（RTF、HTML）は同期されません。複数の形式が同時に入っているクリップボードも同期されません。
- **テキストは1回のコピーにつき100 MiBまで。** それより長いテキストは送られず、そのことが通知されます。コピーしたPCのクリップボードには影響しません。
- **UTF-8のみ。** 不正なバイト列は拒否されます。
- **ごく短い間隔のコピーは、1回とみなされることがあります。** macOSにはクリップボードの変化を知らせるネイティブのイベントがないため、RoamKeyは一定の間隔でクリップボードを確認して変化に気づきます。1回の確認の間に行った、ごく短い間隔の2回のコピーは、まとめられることがあります。
- **以前のバージョンからの接続。** 新しいPCについてまだ確認しなかったバージョンでメインPCが自動的に作った接続は、一度そのPCにポインタを移すまで、クリップボードのテキストを受け取りません。[RoamKeyが接続を暗号化するしくみ](/docs/encryption/#connections-from-earlier-versions)を参照してください。
