# Vietnamese: system notifications sent by the background service.

## While files arrive

notify-receiving =
    { $count ->
        [0] Đang nhận tệp từ “{ $name }”…
        [1] Đang nhận “{ $what }” từ “{ $name }”…
       *[other] Đang nhận { $count } tệp từ “{ $name }”…
    }
notify-receiving-no-name =
    { $count ->
        [0] Đang nhận tệp từ một máy tính khác…
        [1] Đang nhận “{ $what }” từ một máy tính khác…
       *[other] Đang nhận { $count } tệp từ một máy tính khác…
    }
notify-receiving-sized =
    { $count ->
        [0] Đang nhận tệp từ “{ $name }” ({ $size })…
        [1] Đang nhận “{ $what }” từ “{ $name }” ({ $size })…
       *[other] Đang nhận { $count } tệp từ “{ $name }” ({ $size })…
    }
notify-receiving-sized-no-name =
    { $count ->
        [0] Đang nhận tệp từ một máy tính khác ({ $size })…
        [1] Đang nhận “{ $what }” từ một máy tính khác ({ $size })…
       *[other] Đang nhận { $count } tệp từ một máy tính khác ({ $size })…
    }
notify-paste-ready =
    { $count ->
        [0] Tệp đã sẵn sàng. Nhấn lại phím dán để dán
        [1] “{ $what }” đã sẵn sàng. Nhấn lại phím dán để dán
       *[other] { $count } tệp đã sẵn sàng. Nhấn lại phím dán để dán
    }

## Files that did not arrive

notify-failed-connection-lost =
    { $count ->
        [0] Không nhận được tệp: mất kết nối với “{ $name }”
        [1] Không nhận được “{ $what }”: mất kết nối với “{ $name }”
       *[other] Không nhận được { $count } tệp: mất kết nối với “{ $name }”
    }
notify-failed-connection-lost-no-name =
    { $count ->
        [0] Không nhận được tệp: mất kết nối với một máy tính khác
        [1] Không nhận được “{ $what }”: mất kết nối với một máy tính khác
       *[other] Không nhận được { $count } tệp: mất kết nối với một máy tính khác
    }
notify-failed-no-space =
    { $count ->
        [0] Không nhận được tệp: máy tính này đã hết dung lượng
        [1] Không nhận được “{ $what }”: máy tính này đã hết dung lượng
       *[other] Không nhận được { $count } tệp: máy tính này đã hết dung lượng
    }
notify-failed-not-writable = Không thả vào thư mục này được: không có quyền ghi ở đó
notify-failed-path-too-long =
    { $count ->
        [0] Không nhận được tệp: đường dẫn đích quá dài
        [1] Không nhận được “{ $what }”: đường dẫn đích quá dài
       *[other] Không nhận được { $count } tệp: đường dẫn đích quá dài
    }
notify-failed-contains-link =
    { $count ->
        [0] Không truyền được tệp: chúng chứa liên kết tượng trưng mà việc kéo thả không mang theo được. Hãy dùng sao chép và dán
        [1] Không truyền được “{ $what }”: nó chứa liên kết tượng trưng mà việc kéo thả không mang theo được. Hãy dùng sao chép và dán
       *[other] Không truyền được { $count } tệp: chúng chứa liên kết tượng trưng mà việc kéo thả không mang theo được. Hãy dùng sao chép và dán
    }
notify-failed-return-lost =
    { $count ->
        [0] Không nhận được tệp kéo ngược về máy tính này. Hãy kéo lại, hoặc dùng sao chép và dán
        [1] Không nhận được “{ $what }” kéo ngược về máy tính này. Hãy kéo lại, hoặc dùng sao chép và dán
       *[other] Không nhận được { $count } tệp kéo ngược về máy tính này. Hãy kéo lại, hoặc dùng sao chép và dán
    }
notify-failed-not-sent =
    { $count ->
        [0] Không gửi được tệp đến “{ $name }”: máy tính đó chưa kết nối, hoặc bạn đã tắt việc gửi tệp cho máy đó
        [1] Không gửi được “{ $what }” đến “{ $name }”: máy tính đó chưa kết nối, hoặc bạn đã tắt việc gửi tệp cho máy đó
       *[other] Không gửi được { $count } tệp đến “{ $name }”: máy tính đó chưa kết nối, hoặc bạn đã tắt việc gửi tệp cho máy đó
    }
notify-failed-not-sent-no-name =
    { $count ->
        [0] Không gửi được tệp đến một máy tính khác: máy tính đó chưa kết nối, hoặc bạn đã tắt việc gửi tệp cho máy đó
        [1] Không gửi được “{ $what }” đến một máy tính khác: máy tính đó chưa kết nối, hoặc bạn đã tắt việc gửi tệp cho máy đó
       *[other] Không gửi được { $count } tệp đến một máy tính khác: máy tính đó chưa kết nối, hoặc bạn đã tắt việc gửi tệp cho máy đó
    }
notify-send-failed =
    { $count ->
        [0] Không gửi được tệp: có tệp không đọc được, hoặc đã thay đổi khi đang gửi
        [1] Không gửi được “{ $what }”: tệp không đọc được, hoặc đã thay đổi khi đang gửi
       *[other] Không gửi được { $count } tệp: có tệp không đọc được, hoặc đã thay đổi khi đang gửi
    }
notify-failed-other =
    { $count ->
        [0] Không nhận được tệp: xem nhật ký RoamKey để biết chi tiết
        [1] Không nhận được “{ $what }”: xem nhật ký RoamKey để biết chi tiết
       *[other] Không nhận được { $count } tệp: xem nhật ký RoamKey để biết chi tiết
    }

## Files dropped on an app that did not take them; they are kept

notify-failed-cannot-drop = Không thể thả tệp vào đây. Tệp đã được lưu vào thư mục nhận
notify-failed-moved-away = Con trỏ đã rời vị trí thả nên không có gì được đưa vào ứng dụng. Tệp đã được lưu vào thư mục nhận
notify-failed-input-changed = Có thao tác nhấp, nhấn phím hoặc thay đổi cửa sổ trong lúc truyền nên không có gì được đưa vào ứng dụng. Tệp đã được lưu vào thư mục nhận
notify-failed-not-accepted = Ứng dụng không xác nhận đã nhận tệp. Tệp đã được lưu vào thư mục nhận. Hãy kiểm tra ứng dụng, rồi kéo lại nếu cần
notify-failed-elevated = Cửa sổ này chạy với quyền quản trị nên không nhận thả tệp được. Tệp đã được lưu vào thư mục nhận
notify-failed-folder-gone = Thư mục ban đầu không còn nữa nên không có gì được đưa vào. Tệp đã được lưu vào thư mục nhận
notify-failed-not-placed = Không thể đưa tệp vào thư mục ban đầu. Tệp đã được lưu vào thư mục nhận
notify-failed-no-room = Ổ đĩa chứa thư mục đó không đủ dung lượng nên không thể đưa tệp vào. Tệp đã được lưu vào thư mục nhận

## The transfer window (macOS)

notify-window-waiting = Đang chờ máy tính kia gửi…
notify-window-received = Đã nhận { $done }
notify-window-received-of = Đã nhận { $done } trên tổng { $total }
notify-window-placing = Đang đưa vào “{ $folder }”…
notify-window-done-folder =
    { $count ->
        [0] Đã đưa các tệp vào “{ $folder }”
        [1] Đã đưa “{ $what }” vào “{ $folder }”
       *[other] Đã đưa { $count } tệp vào “{ $folder }”
    }
notify-window-done-app =
    { $count ->
        [0] Đã đưa các tệp vào ứng dụng
        [1] Đã đưa “{ $what }” vào ứng dụng
       *[other] Đã đưa { $count } tệp vào ứng dụng
    }
notify-window-pasted =
    { $count ->
        [0] Đã nhận và dán các tệp
        [1] Đã nhận và dán “{ $what }”
       *[other] Đã nhận và dán { $count } tệp
    }
notify-window-cancelled =
    { $count ->
        [0] Đã hủy nhận các tệp
        [1] Đã hủy nhận “{ $what }”
       *[other] Đã hủy nhận { $count } tệp
    }
notify-window-cancel = Hủy
notify-window-reveal = Hiển thị trong Finder
notify-window-close = Đóng

## Links that were left out

notify-links-skipped = { $count } liên kết không được truyền (liên kết tượng trưng không gửi được sang Windows)
notify-links-skipped-rest = { $count } liên kết không được truyền (liên kết tượng trưng không gửi được sang Windows); các tệp còn lại đã được nhận
notify-links-not-sent = { $count } liên kết không được gửi (liên kết tượng trưng và junction không gửi được sang máy tính khác)
notify-links-not-sent-rest = { $count } liên kết không được gửi (liên kết tượng trưng và junction không gửi được sang máy tính khác); các tệp còn lại đã được gửi

## Files that were renamed

notify-renamed-head = { $count } tên không dùng được trên máy tính này và đã bị đổi:
notify-renamed-item = { $from } → { $to }
notify-renamed-more = và { $count } tệp nữa; xem nhật ký RoamKey để biết đầy đủ
notify-renamed-more-short = và { $count } tệp nữa

## Long text

notify-text-too-long = Văn bản này quá dài nên không sao chép sang các máy tính khác được ({ $size }, giới hạn là { $limit }). Hãy lưu thành tệp rồi sao chép tệp đó.
notify-text-peer-outdated = “{ $name }” cần phiên bản RoamKey mới hơn để nhận văn bản dài. Văn bản ngắn vẫn dùng bình thường.
notify-text-peer-outdated-no-name = Máy tính kia cần phiên bản RoamKey mới hơn để nhận văn bản dài. Văn bản ngắn vẫn dùng bình thường.
notify-text-failed = Văn bản dài đã sao chép trên “{ $name }” không đến được. Hãy sao chép lại.
notify-text-failed-no-name = Văn bản dài đã sao chép trên máy tính khác không đến được. Hãy sao chép lại.
notify-text-receiving = Đang nhận văn bản dài từ “{ $name }” ({ $size })…
notify-text-receiving-no-name = Đang nhận văn bản dài từ máy tính khác ({ $size })…
notify-text-ready = Văn bản dài đã đến. Bây giờ bạn có thể dán.

## Other

notify-peer-unsupported = “{ $name }” chưa hỗ trợ truyền tệp. Bàn phím, chuột và bảng nhớ tạm văn bản vẫn hoạt động.
notify-peer-unsupported-no-name = Máy tính kia chưa hỗ trợ truyền tệp. Bàn phím, chuột và bảng nhớ tạm văn bản vẫn hoạt động.
notify-unnamed-files = Tệp

## Keys not delivered
notify-keys-undelivered = Có { $count } lần nhấn phím chưa đến được “{ $name }”. Hãy kiểm tra nội dung đã gõ ở đó.
notify-keys-undelivered-no-name = Có { $count } lần nhấn phím chưa đến được máy tính kia. Hãy kiểm tra nội dung đã gõ ở đó.
