# Vietnamese: permission guide, lock recovery, fingerprint, authorization and clipboard privacy windows.

## Permission guide (macOS only)

perm-title = Thiết lập RoamKey
perm-accessibility-title = Trợ năng
perm-accessibility-hint = Cho phép RoamKey di chuyển con trỏ và gõ phím trên Mac này khi bạn điều khiển nó từ máy tính khác.
perm-open-settings = Mở Cài đặt hệ thống
perm-input-monitoring-title = Giám sát đầu vào
perm-input-monitoring-hint = Cho phép RoamKey theo dõi bàn phím và chuột của Mac này để chúng có thể chuyển sang các máy tính khác của bạn.
perm-restart-explain = “Trợ năng” đã bật, và đó là tất cả những gì RoamKey cần để hoạt động. Hãy khởi động lại RoamKey để bắt đầu dùng; bạn có thể bật “Giám sát đầu vào” sau.
perm-restart = Khởi động lại RoamKey
perm-headline-missing = RoamKey cần thêm { $n } quyền
perm-summary-waiting = macOS chỉ cho phép bạn tự bật các quyền này. Với mỗi mục chưa được cho phép, hãy bấm “Mở Cài đặt hệ thống” rồi bật RoamKey.
perm-footer-waiting = Cửa sổ này tự cập nhật. Khi mọi thứ được cho phép, RoamKey sẽ tự khởi động lại.
perm-headline-all-allowed = Mọi thứ đã được cho phép
perm-summary-checking = Đang kiểm tra lại…
perm-headline-all-set = Đã sẵn sàng
perm-summary-relaunching = Mọi quyền đã được cấp. RoamKey đang khởi động lại để các quyền có hiệu lực…
perm-headline-restarting = Đang khởi động lại RoamKey
perm-summary-relaunching-ax = “Trợ năng” đã bật. RoamKey đang khởi động lại để có hiệu lực…
perm-summary-reopen-all = Mọi quyền đã được cấp. Hãy thoát RoamKey rồi mở lại để các quyền có hiệu lực.
perm-footer-cannot-restart = Bản RoamKey này không thể tự khởi động lại.
perm-headline-almost-done = Sắp xong
perm-summary-reopen-ax = “Trợ năng” đã bật. Hãy thoát RoamKey rồi mở lại để có hiệu lực.
perm-allowed = Được phép
perm-not-allowed = Không được phép

## Lock recovery window (macOS only)

lock-hide = Ẩn
lock-hide-tooltip = Ẩn hướng dẫn này; không thay đổi trạng thái khóa của Mac
lock-locked-title = Mac đang khóa
lock-locked-instructions = RoamKey đã tạm dừng chuyển tiếp và trả bàn phím về cho Mac. Hãy dùng bàn phím gắn trực tiếp vào Mac: nhấn Shift một lần để đánh thức mà không nhập ký tự, rồi chờ. Nếu cửa sổ này vẫn báo đang khóa, hãy gõ mật khẩu Mac của bạn rồi nhấn Return.
lock-locked-assurance = Không có gì được nhập ở đây. RoamKey không bao giờ đọc, lưu hoặc gửi mật khẩu của bạn.
lock-locked-status = Đang chờ xác nhận đã mở khóa…
lock-unavailable-title = Không có trạng thái của Mac
lock-unavailable-instructions = RoamKey không còn xác nhận được trạng thái khóa của Mac. Đừng gõ mật khẩu khi thông báo này đang hiển thị. Hãy chuyển màn hình sang Mac, dùng Touch ID hoặc Apple Watch, hoặc dùng bộ chuyển đổi đầu vào phần cứng của bạn.
lock-unavailable-assurance = RoamKey sẽ không bao giờ yêu cầu hoặc gửi mật khẩu Mac của bạn.
lock-unavailable-status = Đang chờ Mac kết nối lại…
lock-unlocked-title = Mac đã mở khóa
lock-unlocked-instructions = Di chuyển con trỏ qua cạnh màn hình đã cấu hình để bắt đầu một phiên chuyển tiếp mới.
lock-unlocked-assurance = Phiên chuyển tiếp trước đó không được tự động tiếp tục.
lock-unlocked-status = Đã xác nhận mở khóa
lock-peer-source = Trạng thái đã xác thực từ { $addr }

## Windows for adding and confirming a computer

authorize-title = Máy tính chưa được cấp quyền
authorize-explain = Một máy tính chưa được cấp quyền đang cố kết nối. Bạn có muốn cấp quyền cho máy tính đó không?
fingerprint-sha256 = Dấu vân tay SHA-256
fingerprint-title = Thêm dấu vân tay chứng chỉ
fingerprint-explain = Dấu vân tay chứng chỉ là mã định danh duy nhất của một máy tính.
fingerprint-where = Bạn có thể tìm thấy nó trong mục `Cài đặt chung` trên máy tính bạn muốn kết nối.
fingerprint-description = Mô tả
fingerprint-confirm = Xác nhận

## Clipboard privacy window

privacy-suppressed-hint = Khi ứng dụng ở phía trước trên máy tính này khớp với một mục bên dưới, nội dung bảng nhớ tạm của nó sẽ không được phát tới các máy tính khác.
privacy-empty = Chưa có ứng dụng nào bị loại trừ — hãy thêm ở bên dưới.
privacy-add-title = Thêm ứng dụng
privacy-add-button = Thêm vào danh sách loại trừ
privacy-app-picker-title = Ứng dụng
privacy-pick-hint = Chọn một ứng dụng đang chạy để loại trừ.
privacy-remove-tooltip = Xóa khỏi danh sách loại trừ
