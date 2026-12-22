# Vietnamese: settings window, release shortcut and language setting.

language-save-failed = Không thể lưu cài đặt ngôn ngữ
language-title = Ngôn ngữ
language-follow-system = Giống hệ thống

## Settings window, warnings at the top

settings-capture-status-title = Trạng thái đọc và thực hiện thao tác nhập
settings-capture-disabled-title = Đã tắt đọc thao tác nhập
settings-capture-disabled-hint = Cần cho các kết nối đi và kết nối đến.
settings-emulation-disabled-title = Đã tắt thực hiện thao tác nhập
settings-emulation-disabled-hint = Cần cho các kết nối đến.
settings-reenable = Bật lại
settings-relaunch-required-title = Cần khởi chạy lại
settings-relaunch-required-hint = Đã cấp quyền “Trợ năng” — hãy khởi chạy lại RoamKey để bật tính năng đọc và thực hiện thao tác nhập.
settings-relaunch = Khởi chạy lại
settings-grant-hint = Cấp quyền “Trợ năng” để bật.
settings-grant = Cấp quyền
settings-relaunch-manually = Hãy thoát RoamKey rồi mở lại.

## Settings window, "General" group

settings-general-title = Cài đặt chung
settings-hostname-port-title = Tên máy và cổng
settings-hostname-unknown = Không xác định được tên máy
settings-fingerprint-title = Dấu vân tay chứng chỉ
settings-launch-at-login = Mở khi đăng nhập
settings-launch-at-login-hint = Khởi động RoamKey ở chế độ nền khi bạn đăng nhập
settings-port-failed = Chưa đổi cổng: { $detail }

## Settings window, "Outgoing Auto-Release" group

settings-auto-release-title = Tự động nhả khi điều khiển máy khác
settings-auto-release-hint = Cách nhả dự phòng khi máy tính được điều khiển không báo được cho máy tính này biết con trỏ đã chạm cạnh của nó — thường là do màn hình của nó đang khóa. Không ảnh hưởng đến các máy tính tự nhả; phím tắt nhả con trỏ vẫn hoạt động trong cả hai trường hợp.
settings-release-threshold-title = Ngưỡng nhả
settings-release-threshold-hint = Số pixel phải tiếp tục đẩy con trỏ vào cạnh mà nó đã đi qua để vào, trước khi tự động nhả.
settings-threshold-disabled = Đã tắt
settings-threshold-px = { $n } px
settings-threshold-off = tắt

## Settings window, "Outgoing Connections" group

settings-outgoing-title = Kết nối đi
settings-add = Thêm
settings-no-connections-title = Chưa có kết nối
settings-no-connections-hint = Thêm máy tính mới bằng nút +.

## Settings window, "Incoming Connections" group

settings-incoming-title = Kết nối đến
settings-authorize = Cấp quyền
settings-no-devices-title = Chưa đăng ký máy tính nào
settings-no-devices-hint = Cấp quyền cho máy tính mới bằng nút “Cấp quyền”.

## Settings window, "Network Discovery" group

settings-discovery-title = Khám phá mạng
settings-discovery-hint = Quảng bá (và sử dụng) bản ghi Bonjour để các máy tính chọn được giao diện mạng mà hệ điều hành ưu tiên trên máy tính có nhiều kết nối mạng. Hãy tắt trên các mạng chặn multicast mDNS bằng tường lửa.
settings-mdns-title = Khám phá mDNS
settings-mdns-hint = Dùng _roamkey._udp.local. để gợi ý thứ tự dịch vụ.

## Settings window, "Clipboard Privacy" group

settings-clipboard-privacy-title = Quyền riêng tư của bảng nhớ tạm
settings-clipboard-privacy-hint = Các ứng dụng trong danh sách này không bao giờ chia sẻ bảng nhớ tạm với các máy tính khác — hữu ích cho trình quản lý mật khẩu và những công cụ khác mà bạn không muốn đồng bộ bảng nhớ tạm.
settings-suppressed-apps = Ứng dụng bị loại trừ
settings-apps-count = { $n } ứng dụng
settings-manage = Quản lý

## Settings window, "Release Shortcut" group

shortcut-title = Phím tắt nhả
shortcut-hint = Giữ phím tắt này để nhả con trỏ về máy tính này khi một máy tính khác đang giữ nó. Bấm vào nút phím tắt rồi nhấn tổ hợp mới để thay đổi.
shortcut-release-title = Nhả chuột
shortcut-release-hint = Mặc định: Ctrl + Shift + Alt + Super.
shortcut-button-tooltip = Bấm rồi nhấn một tổ hợp phím để đặt phím tắt nhả. Nhấn Esc để hủy.
shortcut-click-to-set = Bấm để đặt
shortcut-press = Nhấn một phím tắt…

## Settings window, "About" group

settings-about-title = Giới thiệu
settings-version-title = Phiên bản
settings-version-value = { $version } · bản dựng { $commit }
settings-copy-version-tooltip = Sao chép đầy đủ thông tin phiên bản
settings-built-title = Ngày dựng
settings-source-title = Mã nguồn

## Messages shown for a few seconds in the settings window or the main window

settings-mac-unlocked = Mac đã được mở khóa. Di chuyển qua cạnh màn hình đã cấu hình để tiếp tục chuyển tiếp.
settings-local-unsupported = { $name } đã sao chép tệp, nhưng máy tính này chưa hỗ trợ truyền tệp.
settings-local-unsupported-no-name = Một máy tính khác đã sao chép tệp, nhưng máy tính này chưa hỗ trợ truyền tệp.
