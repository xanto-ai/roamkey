# Traditional Chinese: settings window, release shortcut and language setting.

language-save-failed = 無法儲存語言設定
language-title = 語言
language-follow-system = 跟隨系統

## Settings window, warnings at the top
settings-capture-status-title = 讀取與執行鍵鼠操作的狀態
settings-capture-disabled-title = 讀取本機鍵鼠操作已停用
settings-capture-disabled-hint = 由這台控制別的電腦，或由別的電腦控制這台的連線，都需要它。
settings-emulation-disabled-title = 在本機執行鍵鼠操作已停用
settings-emulation-disabled-hint = 別的電腦控制這台電腦的連線需要它。
settings-reenable = 重新啟用
settings-relaunch-required-title = 需要重新啟動漫鍵
settings-relaunch-required-hint = 已授予「輔助使用」權限——重新啟動漫鍵後，讀取和執行鍵鼠操作才會生效。
settings-relaunch = 重新啟動
settings-grant-hint = 授予「輔助使用」權限後才能啟用。
settings-grant = 授予
settings-relaunch-manually = 請結束漫鍵並重新打開。

## Settings window, "General" group
settings-general-title = 一般
settings-hostname-port-title = 主機名稱與連接埠
settings-hostname-unknown = 無法判斷主機名稱
settings-fingerprint-title = 憑證指紋
settings-launch-at-login = 登入時啟動
settings-launch-at-login-hint = 登入後在背景啟動漫鍵
settings-port-failed = 連接埠沒有更改：{ $detail }

## Settings window, "Outgoing Auto-Release" group
settings-auto-release-title = 控制別的電腦時自動釋放
settings-auto-release-hint = 備用的釋放方式：對方電腦無法告訴這台電腦游標已到它的螢幕邊緣時（通常是因為對方螢幕已鎖定）才會用到。對會自行釋放的電腦沒有影響；無論哪種情況，釋放游標的快速鍵都仍然有效。
settings-release-threshold-title = 自動釋放前的推動距離
settings-release-threshold-hint = 游標進入對方螢幕後，一直往進入的那條邊緣推多少像素，才會自動釋放。
settings-threshold-disabled = 已關閉
settings-threshold-px = { $n } px
settings-threshold-off = 關閉

## Settings window, "Outgoing Connections" group
settings-outgoing-title = 控制別的電腦的連線
settings-add = 新增
settings-no-connections-title = 還沒有連線
settings-no-connections-hint = 點選「+」按鈕，新增一台要控制的電腦。

## Settings window, "Incoming Connections" group
settings-incoming-title = 別的電腦控制這台的連線
settings-authorize = 授權
settings-no-devices-title = 還沒有登記的電腦
settings-no-devices-hint = 點選「授權」按鈕，授權一台新電腦。

## Settings window, "Network Discovery" group
settings-discovery-title = 網路探索
settings-discovery-hint = 廣播（並讀取）Bonjour 記錄，讓其他電腦能在有多個網路連線的電腦上選出系統偏好的網路介面。如果網路中的防火牆擋掉了 mDNS 多點傳送，請關閉。
settings-mdns-title = mDNS 探索
settings-mdns-hint = 使用 _roamkey._udp.local. 提示服務順序。

## Settings window, "Clipboard Privacy" group
settings-clipboard-privacy-title = 剪貼簿隱私
settings-clipboard-privacy-hint = 這個列表中的 App，剪貼簿永遠不會與其他電腦共用，適合密碼管理工具等你不想同步剪貼簿的工具。
settings-suppressed-apps = 不共用剪貼簿的 App
settings-apps-count =
    { $n ->
       *[other] { $n } 個 App
    }
settings-manage = 管理

## Settings window, "Release Shortcut" group
shortcut-title = 釋放快速鍵
shortcut-hint = 另一台電腦正在控制鍵盤和滑鼠時，按住這組快速鍵，可以釋放游標，交還給這台電腦。點一下顯示快速鍵的按鈕，再按新的組合即可更改。
shortcut-release-title = 釋放滑鼠
shortcut-release-hint = 預設：Ctrl + Shift + Alt + Super。
shortcut-button-tooltip = 點一下後按下一組按鍵，設定釋放快速鍵。按 Esc 取消。
shortcut-click-to-set = 點一下設定
shortcut-press = 按下快速鍵…

## Settings window, "About" group
settings-about-title = 關於
settings-version-title = 版本
settings-version-value = { $version } · 建置 { $commit }
settings-copy-version-tooltip = 拷貝完整版本資訊
settings-built-title = 建置日期
settings-source-title = 原始碼

## Messages shown for a few seconds in the settings window or the main window
settings-mac-unlocked = Mac 已解鎖。把游標移過設定好的螢幕邊緣，即可繼續轉送。
settings-local-unsupported = { $name } 拷貝了檔案，但這台電腦還不支援檔案傳輸。
settings-local-unsupported-no-name = 另一台電腦拷貝了檔案，但這台電腦還不支援檔案傳輸。
