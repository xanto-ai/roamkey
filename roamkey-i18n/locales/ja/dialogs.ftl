# Japanese: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)
perm-title = RoamKeyのセットアップ
perm-accessibility-title = アクセシビリティ
perm-accessibility-hint = 別のPCから操作している間、RoamKeyがこのMacでポインタを動かし、文字を入力できるようにします。
perm-open-settings = 設定を開く
perm-input-monitoring-title = 入力監視
perm-input-monitoring-hint = このMacのキーボードとマウスをRoamKeyが読み取り、ほかのPCへ移せるようにします。
perm-restart-explain = 「アクセシビリティ」がオンになっています。RoamKeyの動作にはこれで十分です。RoamKeyを再起動すると使い始められます。「入力監視」は後からオンにできます。
perm-restart = RoamKeyを再起動
perm-headline-missing = RoamKeyにはあと{ $n }件の権限が必要です
perm-summary-waiting = macOSでは、これらを自分でオンにする必要があります。まだ許可されていない項目ごとに「設定を開く」をクリックし、RoamKeyをオンにしてください。
perm-footer-waiting = このウインドウは自動で更新されます。すべて許可されると、RoamKeyは自動で再起動します。
perm-headline-all-allowed = すべて許可されました
perm-summary-checking = もう一度確認しています…
perm-headline-all-set = 準備完了
perm-summary-relaunching = すべての権限が許可されました。反映のため、RoamKeyを再起動しています…
perm-headline-restarting = RoamKeyを再起動しています
perm-summary-relaunching-ax = 「アクセシビリティ」がオンです。反映のため、RoamKeyを再起動しています…
perm-summary-reopen-all = すべての権限が許可されました。反映のため、RoamKeyを終了してからもう一度開いてください。
perm-footer-cannot-restart = このRoamKeyは自分で再起動できません。
perm-headline-almost-done = あと少しです
perm-summary-reopen-ax = 「アクセシビリティ」がオンです。反映のため、RoamKeyを終了してからもう一度開いてください。
perm-allowed = 許可済み
perm-not-allowed = 未許可

## Lock recovery window (macOS only)
lock-hide = 非表示
lock-hide-tooltip = この案内を隠します。Macのロック状態は変わりません
lock-locked-title = Macはロック中です
lock-locked-instructions = RoamKeyは転送を一時停止し、キーボードをMacに戻しました。Mac本体に直接つないだキーボードを使い、Shiftキーを1回押して文字を入力せずに画面を起こし、しばらく待ってください。このウインドウがまだロック中と表示している場合は、Macのパスワードを入力してReturnキーを押してください。
lock-locked-assurance = ここには何も入力されません。RoamKeyがパスワードを読み取ったり、保存したり、送信したりすることはありません。
lock-locked-status = ロック解除の確認を待っています…
lock-unavailable-title = Macの状態を確認できません
lock-unavailable-instructions = RoamKeyはMacのロック状態を確認できなくなりました。このメッセージが表示されている間は、パスワードを入力しないでください。モニターの入力をMacに切り替えてTouch IDまたはApple Watchを使うか、ハードウェアの入力切替器を使ってください。
lock-unavailable-assurance = RoamKeyがMacのパスワードを求めたり、送信したりすることはありません。
lock-unavailable-status = Macの再接続を待っています…
lock-unlocked-title = Macはロックされていません
lock-unlocked-instructions = 設定した画面の端をまたいでポインタを動かすと、新しい転送を開始します。
lock-unlocked-assurance = 前回のキーボードとマウスの読み取りは、自動では再開されません。
lock-unlocked-status = ロック解除を確認済み
lock-peer-source = { $addr }からの認証済みの状態

## Windows for adding and confirming a computer
authorize-title = 未承認のPC
authorize-explain = 未承認のPCが接続しようとしています。そのPCを承認しますか？
fingerprint-sha256 = SHA-256フィンガープリント
fingerprint-title = 証明書のフィンガープリントを追加
fingerprint-explain = 証明書のフィンガープリントは、PCを識別するための固有のIDです。
fingerprint-where = 接続したいPCの`一般`セクションで確認できます。
fingerprint-description = 説明
fingerprint-confirm = 確定

## Clipboard privacy window
privacy-suppressed-hint = このPCの最前面のアプリが下の項目に一致している間は、そのクリップボードの内容をほかのPCに送りません。
privacy-empty = クリップボードを共有しないアプリはまだありません。下から追加してください。
privacy-add-title = アプリを追加
privacy-add-button = 共有しないアプリに追加
privacy-app-picker-title = アプリ
privacy-pick-hint = 起動中のアプリから選んでください。
privacy-remove-tooltip = 共有しないアプリから削除
