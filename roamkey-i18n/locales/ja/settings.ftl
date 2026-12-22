# Japanese: settings window, release shortcut and language setting.

language-save-failed = 言語の設定を保存できませんでした
language-title = 言語
language-follow-system = システムに合わせる

## Settings window, warnings at the top
settings-capture-status-title = 操作の読み取り／実行の状態
settings-capture-disabled-title = 操作の読み取りが無効です
settings-capture-disabled-hint = このPCから操作する接続にも、操作を受ける接続にも必要です。
settings-emulation-disabled-title = 操作の実行が無効です
settings-emulation-disabled-hint = 操作を受ける接続に必要です。
settings-reenable = 有効にする
settings-relaunch-required-title = RoamKeyの再起動が必要です
settings-relaunch-required-hint = 「アクセシビリティ」を許可しました。RoamKeyを再起動すると、操作の読み取りと実行が有効になります。
settings-relaunch = RoamKeyを再起動
settings-grant-hint = 有効にするには、「アクセシビリティ」の権限を許可してください。
settings-grant = 許可
settings-relaunch-manually = RoamKeyを終了してから、もう一度開いてください。

## Settings window, "General" group
settings-general-title = 一般
settings-hostname-port-title = ホスト名とポート
settings-hostname-unknown = ホスト名を取得できませんでした
settings-fingerprint-title = 証明書のフィンガープリント
settings-launch-at-login = ログイン時に開く
settings-launch-at-login-hint = ログインしたとき、RoamKeyをバックグラウンドで起動します
settings-port-failed = ポートは変更されませんでした：{ $detail }

## Settings window, "Outgoing Auto-Release" group
settings-auto-release-title = 操作中の自動解放
settings-auto-release-hint = 相手のPCから「カーソルが端に着いた」と伝えられないとき（多くは相手の画面がロックされているとき）の予備の解放手段です。自分で解放するPCには影響しません。カーソルを解放するショートカットは、どちらの場合も使えます。
settings-release-threshold-title = 解放のしきい値
settings-release-threshold-hint = 入った端をさらに何ピクセル押し続けると、自動で解放するかを指定します。
settings-threshold-disabled = 無効
settings-threshold-px = { $n } px
settings-threshold-off = オフ

## Settings window, "Outgoing Connections" group
settings-outgoing-title = ほかのPCを操作する接続
settings-add = 追加
settings-no-connections-title = 接続がありません
settings-no-connections-hint = +ボタンで新しいPCを追加してください。

## Settings window, "Incoming Connections" group
settings-incoming-title = ほかのPCから操作される接続
settings-authorize = 承認
settings-no-devices-title = 登録されたPCはありません
settings-no-devices-hint = 「承認」ボタンから新しいPCを承認してください。

## Settings window, "Network Discovery" group
settings-discovery-title = ネットワーク探索
settings-discovery-hint = Bonjourレコードを公開および参照して、複数のネットワーク接続を持つPCで、相手のPCがOS推奨のインターフェースを選べるようにします。mDNSのマルチキャストがファイアウォールで遮断されているネットワークではオフにしてください。
settings-mdns-title = mDNS探索
settings-mdns-hint = サービスの順序のヒントに _roamkey._udp.local. を使います。

## Settings window, "Clipboard Privacy" group
settings-clipboard-privacy-title = クリップボードのプライバシー
settings-clipboard-privacy-hint = このリストのアプリは、クリップボードをほかのPCと共有しません。パスワード管理アプリなど、クリップボードを同期したくないアプリに便利です。
settings-suppressed-apps = 共有しないアプリ
settings-apps-count = { $n }個のアプリ
settings-manage = 管理

## Settings window, "Release Shortcut" group
shortcut-title = 解放ショートカット
shortcut-hint = 別のPCにカーソルが移っている間、このショートカットを押し続けると、カーソルをこのPCに解放して戻します。ボタンをクリックして新しい組み合わせを押すと変更できます。
shortcut-release-title = マウスの解放
shortcut-release-hint = 初期設定：Ctrl + Shift + Alt + Super。
shortcut-button-tooltip = クリックしてキーの組み合わせを押すと、解放ショートカットを設定できます。Escでキャンセルします。
shortcut-click-to-set = クリックして設定
shortcut-press = ショートカットを押してください…

## Settings window, "About" group
settings-about-title = 情報
settings-version-title = バージョン
settings-version-value = { $version } · ビルド { $commit }
settings-copy-version-tooltip = 詳しいバージョン情報をコピー
settings-built-title = ビルド日
settings-source-title = ソースコード

## Messages shown for a few seconds in the settings window or the main window
settings-mac-unlocked = Macのロックが解除されました。設定した画面の端をまたいで移動すると、転送を再開します。
settings-local-unsupported = 「{ $name }」がファイルをコピーしましたが、このPCはまだファイル転送に対応していません。
settings-local-unsupported-no-name = 別のPCがファイルをコピーしましたが、このPCはまだファイル転送に対応していません。
