---
title: Những KVM phần mềm nào hoạt động trên Wayland?
description: So sánh hiện tại giữa RoamKey, Deskflow, Lan Mouse, Input Leap và Barrier trên Wayland, gồm yêu cầu bộ kết hợp và các hạn chế.
author: team
published: 2027-01-01
updated: 2027-01-01
coverAlt: RoamKey hiển thị các máy Linux, macOS và Windows được sắp xếp quanh máy chủ
checked: 2027-01-01
topic: t013
related: [guides/roamkey-on-linux, compare/free-software-kvm-for-mac-and-windows, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Wayland là một họ các phiên kết hợp, vì vậy “hỗ trợ Wayland” không đảm bảo kết quả giống nhau trên mọi máy tính để bàn. Hướng dẫn công khai của RoamKey 0.19.2 nêu GNOME 45 trở lên, KDE Plasma 6.1 trở lên và hầu hết bộ kết hợp wlroots, gồm Sway 1.8 trở lên, Hyprland và Wayfire. Hướng dẫn cũng ghi lại các giới hạn đối với X11, Sway và Wayfire[^rk].

![RoamKey hiển thị Linux Desk phía trên máy chủ Studio Mac, các máy Windows ở bên trái và bên phải, cùng Mac mini ở phía dưới](/media/window-cross.en.webp)

## So sánh hiện tại

Bảng này ghi lại những gì trang chính thức của từng dự án nêu vào ngày 2027-01-01. “Chưa xác minh” nghĩa là trang chúng tôi kiểm tra không đưa ra tuyên bố rõ ràng cho cột đó. Điều này không có nghĩa là tính năng không thể hoạt động.

| Chương trình | Nhập liệu Wayland | Điều kiện hoặc lưu ý | Bảng tạm trên Wayland |
| --- | --- | --- | --- |
| RoamKey[^rk] | Có | GNOME 45+, KDE Plasma 6.1+ và hầu hết bộ kết hợp wlroots, gồm Sway 1.8+, Hyprland và Wayfire. X11 chỉ nhận dữ liệu. Các phiên Sway và một số phiên wlroots có thể bỏ sót sự kiện phím bổ trợ; Wayfire cần phiên bản mới và `shortcuts-inhibit`. | Chưa xác minh |
| Deskflow[^deskflow] | Có | README cho biết `libei` và `libportal` bật hỗ trợ Wayland. Gói Linux yêu cầu `libei` 1.3+ và `libportal` 0.8+; một số tính năng có thể không khả dụng hoặc gặp lỗi. | Chưa xác minh |
| Lan Mouse[^lan] | Có | Ma trận của dự án liệt kê các bộ kết hợp wlroots, KDE và GNOME. X11 chỉ nhận dữ liệu. Wayfire cần phiên bản mới và `shortcuts-inhibit`; các phiên wlroots thiếu bộ kết hợp cần thiết có thể bỏ sót sự kiện phím bổ trợ. | Chưa xác minh |
| Input Leap[^input] | Được thêm trong v3.0.0 | Ghi chú phát hành cho biết đã thêm hỗ trợ Wayland và cảnh báo XWayland sẽ không hoạt động đúng. Kho mã của dự án đã được lưu trữ[^inputarchive]. | Chưa xác minh |
| Barrier[^barrier] | Chưa xác minh | README mô tả Wayland là mối quan tâm cho tương lai và nói rằng đến cuối năm 2021 vẫn chưa có thời điểm hoàn thành dự kiến. | Chưa xác minh |

## Hỗ trợ Wayland của RoamKey có ý nghĩa gì

RoamKey có thể nhận dữ liệu đầu vào trên X11, nhưng hướng dẫn công khai không mô tả X11 là phiên gửi. Với máy tính để bàn Wayland, hướng dẫn liệt kê GNOME 45+, KDE Plasma 6.1+ và hầu hết bộ kết hợp wlroots là được hỗ trợ. Một phiên Sway hoặc wlroots khác không có `libei` cần thiết ở đầu nhận có thể bỏ sót sự kiện Control, Shift, Alt hoặc Super khi thiết bị gửi không dùng bộ kết hợp `layer-shell`. Wayfire cần phiên bản mới và plugin `shortcuts-inhibit` trong cấu hình[^rk].

Cùng hướng dẫn đó cho biết canvas, việc đi qua nhiều máy tính và các ô hình nền chưa được kiểm thử trên Linux. Hãy coi các phần này là điều cần kiểm tra trên máy tính để bàn của bạn, ngay cả khi chuyển tiếp con trỏ và bàn phím hoạt động. Hành vi của bảng tạm riêng trên Wayland cũng **chưa xác minh** trong so sánh này.

![Một máy Mac xách tay, một màn hình Windows và một thiết bị đầu cuối Linux được điều khiển bằng cùng một bàn phím và chuột](/media/three-systems.webp)

## Các lựa chọn khác khác nhau thế nào

- **Deskflow** ghi nhận Wayland được hỗ trợ qua `libei` và `libportal`, đồng thời nêu các phiên bản thư viện Linux đó. README cũng cảnh báo một số tính năng Wayland có thể không khả dụng hoặc gặp lỗi[^deskflow].
- **Lan Mouse** công bố ma trận bộ kết hợp. Ma trận liệt kê bắt giữ đầu vào wlroots, `libei` cho GNOME và KDE, cùng cổng máy tính từ xa để mô phỏng đầu vào. Bộ kết hợp X11 được đánh dấu chỉ nhận dữ liệu, còn hướng dẫn Wayfire có `shortcuts-inhibit`[^lan].
- **Input Leap** công bố hỗ trợ Wayland trong v3.0.0, kèm cảnh báo XWayland. Kho mã hiện đã được lưu trữ, vì vậy hãy kiểm tra bản phát hành bạn định cài và đừng mặc định rằng sẽ có bản sửa lỗi tiếp theo[^input][^inputarchive].
- **Barrier** vẫn mô tả Wayland là công việc trong tương lai trong README. Trang này không đưa ra danh sách bộ kết hợp được hỗ trợ hiện tại, nên so sánh này đánh dấu việc nhập liệu Wayland là **chưa xác minh**[^barrier].

## Nên thử chương trình nào trước?

- Nếu máy tính để bàn của bạn là GNOME 45+, KDE Plasma 6.1+ hoặc một bộ kết hợp wlroots được liệt kê, hãy so sánh các lưu ý của RoamKey với ma trận bộ kết hợp của Lan Mouse. Cả hai dự án đều ghi lại đường hỗ trợ Wayland và các điều kiện riêng theo bộ kết hợp[^rk][^lan].
- Nếu muốn thiết lập dựa trên `libei` và `libportal`, Deskflow ghi rõ các phụ thuộc đó cùng những vấn đề Wayland đã biết[^deskflow].
- Nếu bạn đã có bản dựng Input Leap v3.0.0, ghi chú phát hành của nó bao quát Wayland và cảnh báo XWayland. Kho mã đã lưu trữ là lý do để kiểm tra đúng bản dựng thay vì mặc định rằng dự án vẫn được duy trì[^input][^inputarchive].
- Nếu Wayland là yêu cầu bắt buộc, README của Barrier hiện không cung cấp đường hỗ trợ có thể dựa vào[^barrier].

Không chương trình nào trong bảng này truyền màn hình của máy tính khác. Chúng chia sẻ đầu vào qua mạng, nên bộ kết hợp và quyền bắt giữ đầu vào trên từng máy tính vẫn quyết định điều gì hoạt động. Với RoamKey, hãy cài cùng một phiên bản công khai trên mọi máy tính và bắt đầu bằng [hướng dẫn Linux](/guides/roamkey-on-linux/). [So sánh Mac và Windows](/compare/free-software-kvm-for-mac-and-windows/) đề cập đến một cặp hệ thống khác.

[^rk]: Hướng dẫn công khai RoamKey phiên bản 0.19.2, hỗ trợ hệ điều hành và các lưu ý, <https://github.com/xanto-ai/roamkey/blob/v0.19.2/docs/GUIDE.md#os-support>.
[^deskflow]: README của Deskflow, Câu hỏi thường gặp về Wayland và yêu cầu Linux, <https://github.com/deskflow/deskflow#is-wayland-for-linux-supported>.
[^lan]: README của Lan Mouse, hỗ trợ hệ điều hành và ma trận bộ kết hợp chi tiết, <https://github.com/feschber/lan-mouse#detailed-os-support>.
[^input]: Ghi chú phát hành Input Leap v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^inputarchive]: Thông báo kho mã Input Leap đã được lưu trữ, <https://github.com/input-leap/input-leap>.
[^barrier]: README của Barrier, Câu hỏi thường gặp về Wayland, <https://github.com/debauchee/barrier#faq---frequently-asked-questions>.
