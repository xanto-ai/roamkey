# Japanese: system notifications sent by the background service.

## While files arrive
notify-receiving =
    { $count ->
        [0] 「{ $name }」からファイルを受信しています…
        [1] 「{ $name }」から「{ $what }」を受信しています…
       *[other] 「{ $name }」からファイル{ $count }件を受信しています…
    }
notify-receiving-no-name =
    { $count ->
        [0] 別のPCからファイルを受信しています…
        [1] 別のPCから「{ $what }」を受信しています…
       *[other] 別のPCからファイル{ $count }件を受信しています…
    }
notify-receiving-sized =
    { $count ->
        [0] 「{ $name }」からファイルを受信しています ({ $size })…
        [1] 「{ $name }」から「{ $what }」を受信しています ({ $size })…
       *[other] 「{ $name }」からファイル{ $count }件を受信しています ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] 別のPCからファイルを受信しています ({ $size })…
        [1] 別のPCから「{ $what }」を受信しています ({ $size })…
       *[other] 別のPCからファイル{ $count }件を受信しています ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] ファイルの準備ができました。もう一度ペーストしてください
        [1] 「{ $what }」の準備ができました。もう一度ペーストしてください
       *[other] ファイル{ $count }件の準備ができました。もう一度ペーストしてください
    }

## Files that did not arrive
notify-failed-connection-lost =
    { $count ->
        [0] ファイルを受信できませんでした：「{ $name }」との接続が切れました
        [1] 「{ $what }」を受信できませんでした：「{ $name }」との接続が切れました
       *[other] ファイル{ $count }件を受信できませんでした：「{ $name }」との接続が切れました
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] ファイルを受信できませんでした：別のPCとの接続が切れました
        [1] 「{ $what }」を受信できませんでした：別のPCとの接続が切れました
       *[other] ファイル{ $count }件を受信できませんでした：別のPCとの接続が切れました
    }
notify-failed-no-space =
    { $count ->
        [0] ファイルを受信できませんでした：このPCの空き容量が足りません
        [1] 「{ $what }」を受信できませんでした：このPCの空き容量が足りません
       *[other] ファイル{ $count }件を受信できませんでした：このPCの空き容量が足りません
    }
notify-failed-not-writable = このフォルダにはドロップできません：書き込み権限がありません
notify-failed-path-too-long =
    { $count ->
        [0] ファイルを受信できませんでした：保存先のパスが長すぎます
        [1] 「{ $what }」を受信できませんでした：保存先のパスが長すぎます
       *[other] ファイル{ $count }件を受信できませんでした：保存先のパスが長すぎます
    }
notify-failed-contains-link =
    { $count ->
        [0] ファイルを転送できませんでした：シンボリックリンクが含まれており、ドラッグでは運べません。コピーとペーストを使ってください
        [1] 「{ $what }」を転送できませんでした：シンボリックリンクが含まれており、ドラッグでは運べません。コピーとペーストを使ってください
       *[other] ファイル{ $count }件を転送できませんでした：シンボリックリンクが含まれており、ドラッグでは運べません。コピーとペーストを使ってください
    }
notify-failed-return-lost =
    { $count ->
        [0] このPCにドラッグで戻したファイルを受信できませんでした。もう一度ドラッグするか、コピーとペーストを使ってください
        [1] このPCにドラッグで戻した「{ $what }」を受信できませんでした。もう一度ドラッグするか、コピーとペーストを使ってください
       *[other] このPCにドラッグで戻したファイル{ $count }件を受信できませんでした。もう一度ドラッグするか、コピーとペーストを使ってください
    }
notify-failed-not-sent =
    { $count ->
        [0] 「{ $name }」にファイルを送信できませんでした：そのPCが接続されていないか、そのPCへのファイル送信がオフになっています
        [1] 「{ $name }」に「{ $what }」を送信できませんでした：そのPCが接続されていないか、そのPCへのファイル送信がオフになっています
       *[other] 「{ $name }」にファイル{ $count }件を送信できませんでした：そのPCが接続されていないか、そのPCへのファイル送信がオフになっています
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] 別のPCにファイルを送信できませんでした：そのPCが接続されていないか、そのPCへのファイル送信がオフになっています
        [1] 別のPCに「{ $what }」を送信できませんでした：そのPCが接続されていないか、そのPCへのファイル送信がオフになっています
       *[other] 別のPCにファイル{ $count }件を送信できませんでした：そのPCが接続されていないか、そのPCへのファイル送信がオフになっています
    }
notify-send-failed =
    { $count ->
        [0] ファイルを送信できませんでした：読み取れないファイルがあるか、送信中にファイルが変更されました
        [1] 「{ $what }」を送信できませんでした：読み取れないか、送信中に変更されました
       *[other] ファイル{ $count }件を送信できませんでした：読み取れないファイルがあるか、送信中にファイルが変更されました
    }
notify-failed-other =
    { $count ->
        [0] ファイルを受信できませんでした：詳しくはRoamKeyのログを確認してください
        [1] 「{ $what }」を受信できませんでした：詳しくはRoamKeyのログを確認してください
       *[other] ファイル{ $count }件を受信できませんでした：詳しくはRoamKeyのログを確認してください
    }

## Files dropped on an app that did not take them; they are kept
notify-failed-cannot-drop = ここにはファイルをドロップできません。ファイルは受信フォルダに保存しました
notify-failed-moved-away = カーソルがドロップ位置から離れたため、アプリには何も渡していません。ファイルは受信フォルダに保存しました
notify-failed-input-changed = 転送中にクリック、キー入力、ウインドウの切り替えがあったため、アプリには何も渡していません。ファイルは受信フォルダに保存しました
notify-failed-not-accepted = アプリがファイルの受け取りを確認しませんでした。ファイルは受信フォルダに保存しました。アプリを確認し、必要ならもう一度ドラッグしてください
notify-failed-elevated = このウインドウは管理者として実行されているため、ドロップを受け付けません。ファイルは受信フォルダに保存しました
notify-failed-folder-gone = 元のフォルダがなくなったため、何も入れていません。ファイルは受信フォルダに保存しました
notify-failed-not-placed = 元のフォルダに入れられませんでした。ファイルは受信フォルダに保存しました
notify-failed-no-room = そのフォルダがあるディスクの空き容量が足りないため、入れられませんでした。ファイルは受信フォルダに保存しました

## The transfer window (macOS)
notify-window-waiting = 相手のPCからの送信を待っています…
notify-window-received = 受信済み: { $done }
notify-window-received-of = 受信済み: { $done }（全体 { $total }）
notify-window-placing = 「{ $folder }」に入れています…
notify-window-done-folder =
    { $count ->
        [0] ファイルを「{ $folder }」に入れました
        [1] 「{ $what }」を「{ $folder }」に入れました
       *[other] ファイル{ $count }件を「{ $folder }」に入れました
    }
notify-window-done-app =
    { $count ->
        [0] ファイルをアプリに渡しました
        [1] 「{ $what }」をアプリに渡しました
       *[other] ファイル{ $count }件をアプリに渡しました
    }
notify-window-pasted =
    { $count ->
        [0] ファイルを受信してペーストしました
        [1] 「{ $what }」を受信してペーストしました
       *[other] ファイル{ $count }件を受信してペーストしました
    }
notify-window-cancelled =
    { $count ->
        [0] ファイルの受信をキャンセルしました
        [1] 「{ $what }」の受信をキャンセルしました
       *[other] ファイル{ $count }件の受信をキャンセルしました
    }
notify-window-cancel = キャンセル
notify-window-reveal = Finderで表示
notify-window-close = 閉じる

## Links that were left out
notify-links-skipped = リンク{ $count }件を転送しませんでした（シンボリックリンクはWindowsに送れません）
notify-links-skipped-rest = リンク{ $count }件を転送しませんでした（シンボリックリンクはWindowsに送れません）。ほかのファイルは受信しました
notify-links-not-sent = リンク{ $count }件を送信しませんでした（シンボリックリンクとジャンクションはほかのPCに送れません）
notify-links-not-sent-rest = リンク{ $count }件を送信しませんでした（シンボリックリンクとジャンクションはほかのPCに送れません）。ほかのファイルは送信しました

## Files that were renamed
notify-renamed-head = このPCで使えない名前{ $count }件を変更しました：
notify-renamed-item = { $from } → { $to }
notify-renamed-more = ほか{ $count }件。一覧はRoamKeyのログを参照
notify-renamed-more-short = ほか{ $count }件

## Long text
notify-text-too-long = このテキストは長すぎて、ほかのPCにコピーできません（{ $size }、上限は{ $limit }）。ファイルとして保存し、そのファイルをコピーしてください。
notify-text-peer-outdated = 長いテキストを受け取るには、「{ $name }」のRoamKeyを新しいバージョンにする必要があります。短いテキストはそのまま使えます。
notify-text-peer-outdated-no-name = 長いテキストを受け取るには、相手のPCのRoamKeyを新しいバージョンにする必要があります。短いテキストはそのまま使えます。
notify-text-failed = 「{ $name }」でコピーした長いテキストが届きませんでした。もう一度コピーしてください。
notify-text-failed-no-name = 別のPCでコピーした長いテキストが届きませんでした。もう一度コピーしてください。
notify-text-receiving = 「{ $name }」から長いテキストを受信しています（{ $size }）…
notify-text-receiving-no-name = 別のPCから長いテキストを受信しています（{ $size }）…
notify-text-ready = 長いテキストを受信しました。ペーストできます。

## Other
notify-peer-unsupported = 「{ $name }」はまだファイル転送に対応していません。キーボード、マウス、テキストのクリップボードは引き続き使えます。
notify-peer-unsupported-no-name = 相手のPCはまだファイル転送に対応していません。キーボード、マウス、テキストのクリップボードは引き続き使えます。
notify-unnamed-files = ファイル

## Keys not delivered
notify-keys-undelivered = 「{ $name }」に届かなかったキー入力が{ $count }回あります。そちらの内容を確認してください。
notify-keys-undelivered-no-name = 相手のPCに届かなかったキー入力が{ $count }回あります。そちらの内容を確認してください。
