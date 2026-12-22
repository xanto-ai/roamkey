# Japanese: main window, arrangement canvas, choosing and joining a host.

## Home screen
home-make-host = このPCをメインPCにする
home-hint = メインPCはキーボードとマウスがあるPCです
home-status-waiting = メインPCを待っています…
home-no-network = ネットワークに接続していません
home-discovering = 近くのPCを探しています…
home-found-count = { $n }台のPCが見つかりました
home-found-awaiting = 許可待ちの新しいPCが{ $n }台見つかりました
home-found-some-awaiting = 新しいPCが{ $n }台見つかり、うち{ $m }台が許可待ちです
home-none-new = 近くに新しいPCはありません
home-troubleshoot-title = ほかのPCが見つかりません
home-troubleshoot-1 = このPCと同じネットワークにつながっているか確認してください
home-troubleshoot-2 = ほかのPCでRoamKeyを開いているか確認してください
home-troubleshoot-3 = IPアドレスで追加することもできます
home-discover-button = 検出

## Host screen
host-approval-title = 新しいPCが見つかりました
host-approval-explain = 許可すると、そのPCにこのPCのキーボードとマウスの入力が送られ、クリップボードとファイルも共有されます。見覚えのあるPCだけを許可してください。
host-approval-allow = 許可
host-approval-ignore = 無視
host-connected-count = { $n }台が接続済み
host-stop = メインPCをやめる
host-badge = メインPC
host-owner-line = { $name } · { $addr }
host-details = 詳細…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen
controlled-status = メインPCに接続しました
controlled-hint = キーボード、マウス、クリップボード、ファイルを共有しています
controlled-host-offline = メインPCがオフラインです
controlled-disconnect = 切断

## Choosing and joining a host
choose-host-prompt = 近くに複数のメインPCがあります。1台選んでください
choose-join = 接続
stranger-host-prompt = 「{ $name }」がこのPCを操作しようとしています。代わりにそちらに接続しますか？
stranger-host-decline = 接続しない
reconnect-host = 「{ $name }」に再接続

## Settings
settings-open = 設定
settings-ask-before-join = メインPCへの接続前に確認する
settings-ask-before-join-hint = オンにすると、メインPCがこのPCを操作する前に確認します

## Main window and computer status
app-title = RoamKey
device-status-connected = 接続済み
device-status-connecting = 接続中…
device-status-offline = オフライン
device-status-disconnected = 接続解除済み
device-status-waiting-confirm = 相手の許可待ち
controlled-connecting = メインPCからの接続を待っています
controlled-approve-hint = 「{ $name }」に確認が表示されたら、そちらで「許可」をクリックしてください
device-status-waiting-approval = 許可待ち
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas
arrange-hint = 机の上の並びに合わせてPCをドラッグしてください
arrange-step-left = 左に移動
arrange-step-right = 右に移動
arrange-step-up = 上に移動
arrange-step-down = 下に移動
arrange-identify = 識別
arrange-remove = 削除
arrange-no-room = その側には空きがありません
arrange-fit = ウインドウに合わせる
arrange-remove-title = 「{ $name }」を削除しますか？
arrange-remove-explain = そのPCは最初の画面に戻ります。「検出」をクリックするとまた表示されるので、「許可」をクリックすれば追加し直せます。
arrange-remove-cancel = キャンセル
device-unreachable = 途中のPCがオフラインのため、今はカーソルが届きません

## Canvas tiles, for screen readers
tile-label = { $name }、{ $position }、{ $status }
tile-label-no-position = { $name }、{ $status }
tile-label-host = { $name }、メインPC
tile-position-right-below = メインPCから右に{ $n }マス、下に{ $m }マス
tile-position-right-above = メインPCから右に{ $n }マス、上に{ $m }マス
tile-position-left-below = メインPCから左に{ $n }マス、下に{ $m }マス
tile-position-left-above = メインPCから左に{ $n }マス、上に{ $m }マス
tile-position-right =
    { $n ->
        [1] メインPCのすぐ右
       *[other] メインPCの右に{ $n }マス
    }
tile-position-left =
    { $n ->
        [1] メインPCのすぐ左
       *[other] メインPCの左に{ $n }マス
    }
tile-position-below =
    { $n ->
        [1] メインPCのすぐ下
       *[other] メインPCの下に{ $n }マス
    }
tile-position-above =
    { $n ->
        [1] メインPCのすぐ上
       *[other] メインPCの上に{ $n }マス
    }

## Taking over as host
takeover-button = 代わりにこのPCをメインPCにする
takeover-in-progress = 引き継いでいます…
takeover-failed-no-answer = 引き継げませんでした：メインPCから応答がありません
takeover-failed-denied = 引き継げませんでした：メインPCが断りました
takeover-host-offline = メインPCがオフラインです。先に切断してから、このPCをメインPCにしてください
takeover-host-too-old = メインPCのRoamKeyが古く、引き継ぎに対応していません
takeover-busy = メインPCは別のPCへ引き継ぎ中です
follow-host-prompt = メインPCが「{ $name }」に替わりました。接続しますか？
