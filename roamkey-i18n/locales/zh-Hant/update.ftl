# Traditional Chinese: new versions of RoamKey.

## Card in the main window: titles
update-available = 漫鍵有新版本 { $version }
update-behind = 有電腦還在用舊版本
update-preparing = 正在準備升級到漫鍵 { $version }…
update-waiting-files = 正在等檔案傳完
update-blocked-one = 「{ $name }」還沒準備好
update-blocked-here = 這台電腦還沒準備好
update-blocked-some = 有 { $n } 台電腦還沒準備好
update-countdown =
    { $n ->
       *[other] { $n } 秒後開始安裝
    }
update-installing = 正在安裝漫鍵 { $version }…
update-done = 漫鍵已升級到 { $version }
update-one-more-step = 已升級，還差一個步驟
update-not-all = 有電腦沒有升級成功
update-not-done = 這次沒有升級成功

## Card in the main window: explanations below the title
update-this-has = 這台電腦目前是 { $version }
update-this-is-new = 這台電腦已經是 { $version }
update-count = { $m } 台電腦中有 { $n } 台會升級
update-on-host = 請到主控端「{ $name }」上升級
update-by-hand = 需要手動升級的電腦，請從「下載頁面」取得安裝程式
update-keep-working = 可以繼續使用，準備好後會自動安裝
update-keep-working-all = 可以繼續使用，所有電腦都準備好後才會安裝
update-files-moving = 檔案全部傳完後，會繼續升級
update-nothing-installed = 還沒有開始安裝
update-will-reopen = 漫鍵會自動關閉再打開，鍵盤和滑鼠會暫停一下
update-started-by = 由主控端「{ $name }」發起
update-all-done = { $n } 台電腦都已是新版本

## Card in the main window: list of computers
update-this-computer = 這台電腦
update-plan-update = 會升級
update-plan-current = 已是新版本
update-plan-offline = 離線，這次不升級
update-plan-too-old = 版本太舊，無法自動升級，請手動升級
update-plan-platform = 這個系統需要手動升級，方法請見「下載頁面」
update-plan-disk-image = 請先把漫鍵移到「應用程式」資料夾，再從那裡打開
update-plan-not-writable = 漫鍵所在的位置無法更動，請手動升級
update-plan-not-installed = 不是用安裝程式安裝的，請手動升級
update-plan-there = 請在那台電腦上升級
update-stage-idle = 等待中
update-stage-downloading = 正在下載 { $n }%
update-stage-checking = 正在檢查下載的內容
update-stage-ready = 已準備好
update-stage-installing = 正在安裝
update-stage-done = 已升級
update-rolled-back = 沒有升級成功，已恢復舊版本
update-needs-permission = 已升級，但鍵盤和滑鼠還不能用。請到那台電腦上，依照漫鍵的提示重新允許
update-needs-permission-here = 已升級，但鍵盤和滑鼠還不能用。請依照漫鍵的提示重新允許

## Why something did not work
update-error-no-info = GitHub、Gitee 和 roamkey.ai 都沒有回應，請檢查網路連線
update-error-bad-info = 收到的新版本資訊不可信，因此沒有採用。請稍後再試
update-error-not-offered = 這個版本已經撤下，無法再安裝
update-error-download = 沒有下載完，請檢查網路連線
update-error-corrupt = 下載到的檔案不正確，因此沒有安裝
update-error-publisher = 下載到的程式不是漫鍵官方推出的，因此沒有安裝
update-error-no-space = 空間不足
update-error-not-writable = 沒有權限替換漫鍵，請手動升級
update-error-system-too-old = 系統版本太舊，無法使用這個版本
update-error-install = 無法安裝，目前用的還是舊版本
update-error-did-not-start = 新版本打不開，已恢復舊版本
update-error-busy = 正在進行另一次升級
update-error-interrupted = 中途漫鍵被關閉，或電腦關機了
update-error-offline = 電腦已離線
update-error-missing = 升級後還沒有重新連線。請確認它已開機，而且漫鍵已打開
update-error-other = 發生未預期的問題，請重試

## Card in the main window: buttons
update-start = 升級
update-start-all = 全部升級
update-skip = 略過這個版本
update-whats-new = 更新內容
update-details = 詳細資訊
update-less = 收合
update-page = 下載頁面
update-retry = 重試
update-without-failed = 先升級其他電腦
update-cancel = 取消
update-dismiss = 知道了

## Settings window, "About" group
update-auto-title = 自動檢查新版本
update-auto-hint = 每天連到 GitHub、Gitee 和 roamkey.ai 一次，不會傳送任何關於你的資訊。
update-check-title = 新版本
update-check-button = 立即檢查
update-view = 檢視
update-check-never = 還沒有檢查過
update-checking = 正在檢查…
update-up-to-date = 已是最新版本
update-check-failed = 無法檢查新版本

## System notifications, once per version while the window is closed
update-notify-available = 漫鍵有新版本 { $version }，打開漫鍵即可升級。
update-notify-on-host = 漫鍵有新版本 { $version }，請到主控端「{ $name }」上升級。
