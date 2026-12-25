---
title: コマンドラインとバックグラウンドサービスでRoamKeyを動かす
description: ウインドウ、コマンドラインインターフェース、デーモンモード用のroamkeyコマンド、ファイアウォールのポート、systemdサービス、ログの保存場所を説明します。
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: コマンドラインについてのこのページのタイトルと、暗い背景に置いたRoamKeyのロゴ
product: 0.19.2
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

`roamkey`を実行するとウインドウが開きます。`roamkey cli`ではコマンドラインインターフェースのコマンドを使え、`roamkey daemon`ではウインドウなしで、たとえばsystemdサービスとして、RoamKeyをバックグラウンドで動かし続けられます。RoamKeyはログを常にファイルに書き出すため、ターミナルなしで起動した場合でも記録が残ります。

## ウインドウを開く

既定では、`roamkey`を実行するとGTKフロントエンドが開きます。そこからの手順は、[RoamKeyの設定方法](/docs/getting-started/)にあります。すべてのPCでRoamKeyを開き、キーボードとマウスがあるPCで**このPCをメインPCにする**を押し、見覚えのあるPCをそれぞれ**追加待ちのPC**セクションから並びにドラッグします。

検出でPCが見つからないときは、**設定**でIPアドレスを指定して追加します。[IPアドレスでPCを追加する](/docs/adding-a-computer/#add-a-computer-by-ip-address)を参照してください。承認済みのフィンガープリントは、設定ファイルに保存できます。[設定ファイル](/docs/configuration/)を参照してください。

メインウインドウを出さずに起動するには、`roamkey --hidden`を実行します。[ログイン時に開く](/docs/installation/#launch-at-login)を参照してください。

## コマンドラインインターフェース

引数に`cli`を渡すと、コマンドラインインターフェースを使えます。使えるコマンドを一覧表示するには、次を実行します。

```sh
roamkey cli help
```

![ターミナルに入力する三つのコマンド：roamkey cli help、roamkey firewall、roamkey daemon](/media/terminal-commands.webp)

特定のコマンドの使い方を調べるには、次を実行します。

```sh
roamkey cli <cmd> help
```

新しいPCを追加する、または追加しない操作に相当するコマンドラインはありません。メインPCのウインドウで行います。

既知の制限：Windowsでは、`roamkey cli`で送ったコマンドが失われることがあります。

## デーモンモード

RoamKeyをデーモンモードで起動すると、たとえばsystemdサービスとして、バックグラウンドで動かし続けられます。サブコマンド`daemon`を使います。

```sh
roamkey daemon
```

## Windowsの場合

`roamkey.exe`はGUIアプリケーションのため、ターミナルに出力するのは、やることを渡したときだけです。`roamkey.exe cli list`、`roamkey.exe --help`、`roamkey.exe daemon`などです。プロンプトで`roamkey.exe`だけを入力すると、何も表示されず、ターミナルから切り離されて起動するため、そのターミナルを閉じてもアプリは終了しません。`ROAMKEY_LOG_LEVEL`（たとえば`debug`）を設定すると、GUIで起動した場合でもターミナルにログが出力されます。

ほかのWindows用GUIプログラムと同様に、プロンプトはすぐに戻り、コマンドの終了を待ちません。

`roamkey daemon`だけを動かしている場合、Windowsの通知は表示されません。通知はRoamKeyアプリのトレイのバルーンだからです。

## ファイアウォールとポート

それでもPCが表示されない場合は、ファイアウォールでUDPポート`4252`（または選んだポート）が開いていることを確認してください。PC間でファイルや長いテキストをコピーするには、同じ番号のポートをTCPでも開く必要があります。自動検出には、ローカルネットワークでマルチキャスト（mDNS）が通ることも必要です。

Windowsでは、RoamKeyがファイアウォールの規則を自分で追加します。[RoamKeyをインストールする](/docs/installation/#windows)を参照してください。Linuxでは、`sudo roamkey firewall`を実行します。ufwまたはfirewalldでは、規則が自動的に追加されます。nftablesまたはiptablesでは、コマンドが表示されるだけなので、自分で実行してください。開くのはUDPだけです。長いテキストのためには、同じ番号のポートをTCPでも自分で許可してください。

## systemdサービス

グラフィカルセッションと一緒にRoamKeyを自動的に起動するには、ソースにある[systemdのサービスファイル](https://github.com/xanto-ai/roamkey/blob/v0.19.2/service/roamkey.service)を使います。ファイルを`~/.config/systemd/user/`にコピーして、サービスを有効にします。

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

ファイル内の`ExecStart=/usr/bin/roamkey daemon`が、実際の`roamkey`バイナリを指していることを確認してください。たとえば手動でインストールしたなど、バイナリが`/usr/bin`にない場合は書き換えます。

Linuxのトレイで**RoamKeyを終了**を選ぶと、動作中のユーザーサービスは停止しますが、無効にはなりません。そのため、有効にしたサービスは、次のグラフィカルセッションで自動的にまた起動します。

## ログ

RoamKeyは、ログを常に、標準エラー出力に加えてファイルにも書き出します。Dock、Finder、ログイン項目、スタートメニューから起動した場合は標準エラー出力が破棄されますが、その場合でも確認できる記録が残ります。

| OS | ディレクトリ |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/`（既定は`~/.local/state/roamkey/`） |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

バックグラウンドサービスは`roamkey.log`、ウインドウは`roamkey-gui.log`に書き込みます。各ファイルは20 MiBでローテーションし、古い世代を3つ保持します（`roamkey.log.1`が最新です）。そのため、ログの合計は約160 MiBを超えません。クラッシュは、同じディレクトリの`panic.log`に書き込まれます。Windowsでは`%LOCALAPPDATA%\RoamKey\logs\panic.log`です。

2つの環境変数で、この動作を変えられます。

- `ROAMKEY_LOG_LEVEL`は、`env_logger`の書式でフィルターを設定します。既定は`info`で、端をまたぐ処理と引き継ぎを扱うコード（`roamkey::capture`、`roamkey::emulation`、`roamkey_input_capture`）には`debug`が加わります。
- `ROAMKEY_LOG_FILE=0`にすると、ファイルへの書き出しをやめ、標準エラー出力だけに記録します。
