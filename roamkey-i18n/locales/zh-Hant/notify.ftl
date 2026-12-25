# Traditional Chinese: system notifications sent by the background service.

## While files arrive
notify-receiving =
    { $count ->
        [0] 正在接收來自「{ $name }」的檔案…
        [1] 正在接收來自「{ $name }」的「{ $what }」…
       *[other] 正在接收來自「{ $name }」的 { $count } 個檔案…
    }
notify-receiving-no-name =
    { $count ->
        [0] 正在接收來自另一台電腦的檔案…
        [1] 正在接收來自另一台電腦的「{ $what }」…
       *[other] 正在接收來自另一台電腦的 { $count } 個檔案…
    }
notify-receiving-sized =
    { $count ->
        [0] 正在接收來自「{ $name }」的檔案（{ $size }）…
        [1] 正在接收來自「{ $name }」的「{ $what }」（{ $size }）…
       *[other] 正在接收來自「{ $name }」的 { $count } 個檔案（{ $size }）…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] 正在接收來自另一台電腦的檔案（{ $size }）…
        [1] 正在接收來自另一台電腦的「{ $what }」（{ $size }）…
       *[other] 正在接收來自另一台電腦的 { $count } 個檔案（{ $size }）…
    }
notify-paste-ready =
    { $count ->
        [0] 檔案已準備好，再按一次貼上快速鍵即可貼上
        [1] 「{ $what }」已準備好，再按一次貼上快速鍵即可貼上
       *[other] { $count } 個檔案已準備好，再按一次貼上快速鍵即可貼上
    }

## Files that did not arrive
notify-failed-connection-lost =
    { $count ->
        [0] 沒有收到檔案：與「{ $name }」的連線中斷了
        [1] 沒有收到「{ $what }」：與「{ $name }」的連線中斷了
       *[other] 沒有收到 { $count } 個檔案：與「{ $name }」的連線中斷了
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] 沒有收到檔案：與另一台電腦的連線中斷了
        [1] 沒有收到「{ $what }」：與另一台電腦的連線中斷了
       *[other] 沒有收到 { $count } 個檔案：與另一台電腦的連線中斷了
    }
notify-failed-no-space =
    { $count ->
        [0] 沒有收到檔案：這台電腦的空間不足
        [1] 沒有收到「{ $what }」：這台電腦的空間不足
       *[other] 沒有收到 { $count } 個檔案：這台電腦的空間不足
    }
notify-failed-not-writable = 無法放進這個資料夾：沒有寫入權限
notify-failed-path-too-long =
    { $count ->
        [0] 沒有收到檔案：目的地的路徑太長
        [1] 沒有收到「{ $what }」：目的地的路徑太長
       *[other] 沒有收到 { $count } 個檔案：目的地的路徑太長
    }
notify-failed-contains-link =
    { $count ->
        [0] 沒有傳輸檔案：裡面有符號連結，拖曳無法傳送連結。可以改用拷貝貼上
        [1] 沒有傳輸「{ $what }」：裡面有符號連結，拖曳無法傳送連結。可以改用拷貝貼上
       *[other] 沒有傳輸 { $count } 個檔案：裡面有符號連結，拖曳無法傳送連結。可以改用拷貝貼上
    }
notify-failed-return-lost =
    { $count ->
        [0] 拖回這台電腦的檔案沒有收到。請再拖曳一次，或改用拷貝貼上
        [1] 拖回這台電腦的「{ $what }」沒有收到。請再拖曳一次，或改用拷貝貼上
       *[other] 拖回這台電腦的 { $count } 個檔案沒有收到。請再拖曳一次，或改用拷貝貼上
    }
notify-failed-not-sent =
    { $count ->
        [0] 沒有把檔案傳給「{ $name }」：那台電腦沒有連線，或這台電腦關閉了向它傳送檔案
        [1] 沒有把「{ $what }」傳給「{ $name }」：那台電腦沒有連線，或這台電腦關閉了向它傳送檔案
       *[other] 沒有把 { $count } 個檔案傳給「{ $name }」：那台電腦沒有連線，或這台電腦關閉了向它傳送檔案
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] 沒有把檔案傳給另一台電腦：那台電腦沒有連線，或這台電腦關閉了向它傳送檔案
        [1] 沒有把「{ $what }」傳給另一台電腦：那台電腦沒有連線，或這台電腦關閉了向它傳送檔案
       *[other] 沒有把 { $count } 個檔案傳給另一台電腦：那台電腦沒有連線，或這台電腦關閉了向它傳送檔案
    }
notify-send-failed =
    { $count ->
        [0] 沒有傳出檔案：檔案讀取不到，或在傳送時被更改
        [1] 沒有傳出「{ $what }」：檔案讀取不到，或在傳送時被更改
       *[other] 沒有傳出 { $count } 個檔案：有檔案讀取不到，或在傳送時被更改
    }
notify-failed-other =
    { $count ->
        [0] 沒有收到檔案，詳情請查看漫鍵記錄檔
        [1] 沒有收到「{ $what }」，詳情請查看漫鍵記錄檔
       *[other] 沒有收到 { $count } 個檔案，詳情請查看漫鍵記錄檔
    }

## Files dropped on an app that did not take them; they are kept
notify-failed-cannot-drop = 這裡無法放入檔案，已儲存到接收資料夾
notify-failed-moved-away = 游標已離開放開的位置，沒有放入 App。檔案已儲存到接收資料夾
notify-failed-input-changed = 傳輸期間有新的點按、按鍵或視窗切換，沒有放入 App。檔案已儲存到接收資料夾
notify-failed-not-accepted = App 沒有確認接收，檔案已儲存到接收資料夾。請先看看 App 裡有沒有，需要時再拖入一次
notify-failed-elevated = 這個視窗以系統管理員身分執行，無法直接放入。檔案已儲存到接收資料夾
notify-failed-folder-gone = 原來的資料夾已不存在，沒有放進去。檔案已儲存到接收資料夾
notify-failed-not-placed = 無法放進原來的資料夾。檔案已儲存到接收資料夾
notify-failed-no-room = 那個資料夾所在的磁碟空間不足，無法放進去。檔案已儲存到接收資料夾

## The transfer window (macOS)
notify-window-waiting = 正在等待另一台電腦傳送…
notify-window-received = 已收到 { $done }
notify-window-received-of = 已收到 { $done }，共 { $total }
notify-window-placing = 正在放入「{ $folder }」…
notify-window-done-folder =
    { $count ->
        [0] 檔案已放到「{ $folder }」
        [1] 「{ $what }」已放到「{ $folder }」
       *[other] { $count } 個檔案已放到「{ $folder }」
    }
notify-window-done-app =
    { $count ->
        [0] 檔案已放入 App
        [1] 「{ $what }」已放入 App
       *[other] { $count } 個檔案已放入 App
    }
notify-window-pasted =
    { $count ->
        [0] 檔案已收到並貼上
        [1] 「{ $what }」已收到並貼上
       *[other] { $count } 個檔案已收到並貼上
    }
notify-window-cancelled =
    { $count ->
        [0] 已取消接收檔案
        [1] 已取消接收「{ $what }」
       *[other] 已取消接收 { $count } 個檔案
    }
notify-window-cancel = 取消
notify-window-reveal = 在 Finder 中顯示
notify-window-close = 關閉

## Links that were left out
notify-links-skipped =
    { $count ->
       *[other] 有 { $count } 個連結沒有傳輸（符號連結無法傳到 Windows）
    }
notify-links-skipped-rest =
    { $count ->
       *[other] 有 { $count } 個連結沒有傳輸（符號連結無法傳到 Windows），其餘檔案已收到
    }
notify-links-not-sent =
    { $count ->
       *[other] 有 { $count } 個連結沒有傳出（符號連結和目錄連接點無法傳到別的電腦）
    }
notify-links-not-sent-rest =
    { $count ->
       *[other] 有 { $count } 個連結沒有傳出（符號連結和目錄連接點無法傳到別的電腦），其餘檔案已傳出
    }

## Files that were renamed
notify-renamed-head =
    { $count ->
       *[other] 有 { $count } 個名稱在這台電腦上無法使用，已自動改名：
    }
notify-renamed-item = { $from } → { $to }
notify-renamed-more =
    { $count ->
       *[other] 另有 { $count } 個，完整清單請見漫鍵記錄檔
    }
notify-renamed-more-short =
    { $count ->
       *[other] 另有 { $count } 個
    }

## Long text
notify-text-too-long = 這段文字太長，無法拷貝到其他電腦（{ $size }，上限 { $limit }）。請存成檔案，再拷貝檔案。
notify-text-peer-outdated = 「{ $name }」的漫鍵版本太舊，收不到長文字，請先升級。短文字不受影響。
notify-text-peer-outdated-no-name = 另一台電腦的漫鍵版本太舊，收不到長文字，請先升級。短文字不受影響。
notify-text-failed = 在「{ $name }」上拷貝的長文字沒有傳過來，請重新拷貝一次。
notify-text-failed-no-name = 在另一台電腦上拷貝的長文字沒有傳過來，請重新拷貝一次。
notify-text-receiving = 正在接收「{ $name }」的長文字（{ $size }）…
notify-text-receiving-no-name = 正在接收另一台電腦的長文字（{ $size }）…
notify-text-ready = 長文字已收到，可以貼上了。

## Other
notify-peer-unsupported = 「{ $name }」還不支援檔案傳輸。鍵盤、滑鼠和文字剪貼簿仍可正常使用。
notify-peer-unsupported-no-name = 另一台電腦還不支援檔案傳輸。鍵盤、滑鼠和文字剪貼簿仍可正常使用。
notify-unnamed-files = 檔案

## Keys not delivered
notify-keys-undelivered = 有 { $count } 次按鍵沒有送到「{ $name }」，請核對那邊的內容。
notify-keys-undelivered-no-name = 有 { $count } 次按鍵沒有送到另一台電腦，請核對那邊的內容。
