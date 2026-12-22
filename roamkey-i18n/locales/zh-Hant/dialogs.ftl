# Traditional Chinese: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)
perm-title = 設定漫鍵
perm-accessibility-title = 輔助使用
perm-accessibility-hint = 讓漫鍵在你從另一台電腦控制這台 Mac 時，能移動游標並輸入文字。
perm-open-settings = 打開設定
perm-input-monitoring-title = 輸入監控
perm-input-monitoring-hint = 讓漫鍵追蹤這台 Mac 的鍵盤和滑鼠，以便把它們移到你的其他電腦上。
perm-restart-explain = 「輔助使用」已開啟，漫鍵只需要這一項就能運作。重新啟動漫鍵即可開始使用；「輸入監控」可以之後再開。
perm-restart = 重新啟動漫鍵
perm-headline-missing =
    { $n ->
       *[other] 漫鍵還需要 { $n } 項權限
    }
perm-summary-waiting = macOS 只允許你自己開啟這些權限。對每一項尚未允許的權限，點選「打開設定」，然後打開漫鍵的開關。
perm-footer-waiting = 這個視窗會自動更新。全部允許後，漫鍵會自動重新啟動。
perm-headline-all-allowed = 已全部允許
perm-summary-checking = 正在再次檢查…
perm-headline-all-set = 全部就緒
perm-summary-relaunching = 所有權限都已允許。漫鍵正在重新啟動，讓它們生效…
perm-headline-restarting = 正在重新啟動漫鍵
perm-summary-relaunching-ax = 「輔助使用」已開啟。漫鍵正在重新啟動，讓它生效…
perm-summary-reopen-all = 所有權限都已允許。請結束漫鍵並重新打開，讓它們生效。
perm-footer-cannot-restart = 這份漫鍵無法自行重新啟動。
perm-headline-almost-done = 快完成了
perm-summary-reopen-ax = 「輔助使用」已開啟。請結束漫鍵並重新打開，讓它生效。
perm-allowed = 已允許
perm-not-allowed = 尚未允許

## Lock recovery window (macOS only)
lock-hide = 隱藏
lock-hide-tooltip = 隱藏這段說明；不會改變 Mac 的鎖定狀態
lock-locked-title = Mac 已鎖定
lock-locked-instructions = 漫鍵已暫停轉送，並把鍵盤交還給 Mac。請使用直接接在這台 Mac 上的鍵盤：按一下 Shift 喚醒螢幕（不會輸入任何字元），然後稍等。如果這個視窗仍顯示已鎖定，請用這個鍵盤輸入 Mac 的密碼，再按 Return。
lock-locked-assurance = 這裡不會輸入任何內容。漫鍵絕不會讀取、儲存或傳送你的密碼。
lock-locked-status = 等待確認已解鎖…
lock-unavailable-title = 無法取得 Mac 狀態
lock-unavailable-instructions = 漫鍵已無法確認 Mac 的鎖定狀態。看到這則訊息時，請不要輸入密碼。請把顯示器切換到 Mac，使用 Touch ID 或 Apple Watch，或使用你的硬體鍵鼠切換器。
lock-unavailable-assurance = 漫鍵絕不會索取或傳輸你的 Mac 密碼。
lock-unavailable-status = 等待 Mac 重新連線…
lock-unlocked-title = Mac 已解鎖
lock-unlocked-instructions = 把游標移過設定好的螢幕邊緣，即可開始新的轉送。
lock-unlocked-assurance = 先前的轉送沒有自動恢復。
lock-unlocked-status = 已確認解鎖
lock-peer-source = 來自 { $addr } 的已驗證狀態

## Windows for adding and confirming a computer
authorize-title = 未授權的電腦
authorize-explain = 有一台未授權的電腦正在嘗試連線。要授權它嗎？
fingerprint-sha256 = SHA-256 指紋
fingerprint-title = 新增憑證指紋
fingerprint-explain = 憑證指紋是用來識別一台電腦的唯一識別碼。
fingerprint-where = 你可以在要連線的那台電腦的 `一般` 部分找到它。
fingerprint-description = 說明
fingerprint-confirm = 確認

## Clipboard privacy window
privacy-suppressed-hint = 當這台電腦最前方的 App 與下面的某一項相符時，它的剪貼簿內容不會傳送給其他電腦。
privacy-empty = 還沒有不共用剪貼簿的 App，請在下方新增。
privacy-add-title = 新增 App
privacy-add-button = 加入不共用名單
privacy-app-picker-title = 應用程式
privacy-pick-hint = 選擇一個正在執行的 App，不共用它的剪貼簿。
privacy-remove-tooltip = 從不共用名單中移除
