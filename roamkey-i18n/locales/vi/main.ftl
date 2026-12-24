# Vietnamese: main window, arrangement canvas, choosing and joining a host.

## Home screen

home-make-host = Đặt làm máy tính chính
home-hint = Máy tính chính là máy tính có bàn phím và chuột
home-status-waiting = Đang chờ máy tính chính…
home-no-network = Chưa kết nối mạng
home-discovering = Đang tìm các máy tính ở gần…
home-found-count = Đã tìm thấy { $n } máy tính
home-found-awaiting = Đã tìm thấy { $n } máy tính mới; kéo vào phần sắp xếp để thêm
home-found-some-awaiting = Đã tìm thấy { $n } máy tính mới, { $m } máy đang chờ được thêm
home-none-new = Không có máy tính mới ở gần
home-troubleshoot-title = Không tìm thấy máy tính nào khác
home-troubleshoot-1 = Hãy đảm bảo các máy đó ở cùng mạng với máy tính này
home-troubleshoot-2 = Hãy đảm bảo RoamKey đang mở trên các máy đó
home-troubleshoot-3 = Bạn cũng có thể thêm máy bằng địa chỉ IP
home-discover-button = Tìm

## Host screen

host-pending-title = Máy tính đang chờ được thêm
host-pending-admit = Thêm
host-pending-dismiss = Không thêm
host-pending-card-label = { $name }, đang chờ được thêm. Kéo vào phần sắp xếp để thêm, hoặc nhấn Enter để mở menu
host-pending-drag-hint = Thả vào phần sắp xếp ở trên để thêm; thả ở nơi khác để hủy
host-pending-drop-hint = Thả để thêm vào chỗ có khung nét đứt
host-connected-count = { $n } máy đã kết nối
host-stop = Thôi làm máy tính chính
host-badge = Máy tính chính
host-owner-line = { $name } · { $addr }
host-details = Chi tiết…
host-name-disambiguated = { $name } ({ $suffix })

## Controlled (client) screen

controlled-status = Đã kết nối với máy tính chính
controlled-hint = Bàn phím, chuột, bảng nhớ tạm và tệp được chia sẻ
controlled-host-offline = Máy tính chính đang ngoại tuyến
controlled-disconnect = Ngắt kết nối

## Choosing and joining a host

choose-host-prompt = Có nhiều máy tính chính ở gần. Hãy chọn một máy
choose-join = Kết nối
stranger-host-prompt = Máy tính chính “{ $name }” muốn điều khiển máy tính này. Chuyển sang kết nối với máy đó?
stranger-host-decline = Không kết nối
reconnect-host = Kết nối lại với “{ $name }”

## Settings

settings-open = Cài đặt
settings-ask-before-join = Hỏi trước khi kết nối với máy tính chính
settings-ask-before-join-hint = Khi bật, máy tính này sẽ hỏi bạn trước khi máy tính chính được phép điều khiển nó

## Main window and computer status

app-title = RoamKey
device-status-connected = Đã kết nối
device-status-connecting = Đang kết nối…
device-status-offline = Ngoại tuyến
device-status-disconnected = Đã ngắt kết nối
device-status-waiting-confirm = Chờ máy kia chấp nhận
controlled-connecting = Đang chờ máy tính chính kết nối
controlled-approve-hint = Trên “{ $name }”, hãy kéo máy tính này vào phần sắp xếp
device-status-waiting-approval = Đang chờ được thêm
os-macos = macOS
os-windows = Windows
os-linux = Linux
tile-subtitle-os-addr = { $os } · { $addr }

## Arrangement canvas

arrange-hint = Kéo các máy tính để khớp với cách chúng được đặt trên bàn của bạn
arrange-step-left = Di chuyển sang trái
arrange-step-right = Di chuyển sang phải
arrange-step-up = Di chuyển lên
arrange-step-down = Di chuyển xuống
arrange-identify = Nhận dạng
arrange-remove = Xóa
arrange-no-room = Không còn chỗ ở phía đó
arrange-fit = Vừa với cửa sổ
arrange-remove-title = Xóa “{ $name }”?
arrange-remove-explain = Máy tính đó sẽ quay về màn hình chính của nó. Sau khi bạn bấm “Tìm”, nó sẽ hiện lại và bạn có thể kéo nó vào phần sắp xếp để thêm lại.
arrange-remove-cancel = Hủy
device-unreachable = Có máy tính ở giữa đang ngoại tuyến nên con trỏ chưa thể tới được

## Canvas tiles, for screen readers

tile-label = { $name }, { $position }, { $status }
tile-label-no-position = { $name }, { $status }
tile-label-host = { $name }, máy tính chính
tile-position-right-below = { $n } ô bên phải và { $m } ô bên dưới máy tính chính
tile-position-right-above = { $n } ô bên phải và { $m } ô bên trên máy tính chính
tile-position-left-below = { $n } ô bên trái và { $m } ô bên dưới máy tính chính
tile-position-left-above = { $n } ô bên trái và { $m } ô bên trên máy tính chính
tile-position-right =
    { $n ->
        [1] ngay bên phải máy tính chính
       *[other] { $n } ô bên phải máy tính chính
    }
tile-position-left =
    { $n ->
        [1] ngay bên trái máy tính chính
       *[other] { $n } ô bên trái máy tính chính
    }
tile-position-below =
    { $n ->
        [1] ngay bên dưới máy tính chính
       *[other] { $n } ô bên dưới máy tính chính
    }
tile-position-above =
    { $n ->
        [1] ngay bên trên máy tính chính
       *[other] { $n } ô bên trên máy tính chính
    }

## Taking over as host

takeover-button = Tiếp quản làm máy tính chính
takeover-in-progress = Đang tiếp quản…
takeover-failed-no-answer = Không tiếp quản được: máy tính chính không phản hồi
takeover-failed-denied = Không tiếp quản được: máy tính chính đã từ chối
takeover-host-offline = Máy tính chính đang ngoại tuyến. Hãy ngắt kết nối trước, rồi đặt máy này làm máy tính chính
takeover-host-too-old = Máy tính chính chạy phiên bản RoamKey cũ hơn, không thể bàn giao
takeover-busy = Máy tính chính đang bàn giao cho một máy tính khác
follow-host-prompt = Máy tính chính đã bàn giao cho “{ $name }”. Kết nối với máy đó?
