---
title: "RoamKey trên macOS, Windows và Linux: cái gì chạy ở đâu"
description: "Những hệ điều hành và desktop Linux mà RoamKey hỗ trợ, mỗi nơi làm được gì, các vấn đề đã biết và backend mà RoamKey dùng trên từng desktop."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về các hệ điều hành được hỗ trợ, cạnh logo RoamKey trên nền tối"
product: 0.19.2
order: 10
guide: [os-support, detailed-os-support]
related: [docs/installation, docs/building-from-source, docs/copying-files]
---

RoamKey chạy trên macOS, Windows và Linux. macOS và Windows có bộ cài; Linux được dựng từ mã nguồn. Trên Linux, một máy tính có thể làm máy tính chính trên các desktop Wayland được hỗ trợ, nhưng dưới X11 nó chỉ có thể được điều khiển. Sao chép tệp hoạt động trên macOS và Windows và chưa được hỗ trợ trên Linux. Không có phiên bản cho điện thoại hay máy tính bảng.

## Cái gì chạy ở đâu

| Tính năng | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Điều khiển máy tính khác | Có | Có | Wayland; không phải X11 |
| Được điều khiển | Có | Có | Wayland và X11 |
| Văn bản bảng nhớ tạm | Có | Có | Có |
| Sao chép và kéo tệp | Có | Mới, cần thử nghiệm | Chưa |
| Sắp xếp nhiều máy tính | Có | Có | Chưa được kiểm tra |

Đồng bộ bảng nhớ tạm áp dụng cho văn bản thuần tối đa 100 MiB mỗi lần sao chép, và cho tệp. Hình ảnh và văn bản có định dạng không được đồng bộ.

![Một bộ bàn phím và chuột gắn vào máy tính Windows ở giữa điều khiển cả một chiếc Mac xách tay và một máy tính Linux; cách sắp xếp nhiều máy tính có Linux chưa được thử nghiệm](/media/three-systems.webp)

## Hệ điều hành và desktop được hỗ trợ

- **macOS**: bộ cài cần chip Apple và macOS 15 trở lên. Trên Mac dùng chip Intel, hãy dựng RoamKey từ mã nguồn.
- **Windows**: bộ cài cần Windows 10 trở lên bản 64-bit.
- **Linux**: GNOME 45 trở lên, KDE Plasma 6.1 trở lên, và hầu hết các compositor dựa trên wlroots, gồm Sway 1.8 trở lên, Hyprland và Wayfire. Hiện chưa có gói cho Linux; xem [Dựng RoamKey từ mã nguồn](/docs/building-from-source/).

Việc cài đặt được mô tả trong [Cài đặt RoamKey](/docs/installation/).

## Các vấn đề đã biết

- **X11** hiện chỉ có phần thực hiện thao tác nhập. Một máy tính dưới X11 chỉ dùng được ở phía nhận: nó có thể được điều khiển, nhưng không điều khiển được máy tính khác.
- **Sway và các compositor dựa trên wlroots khác.** Các compositor không có libei ở phía nhận hiện không xử lý sự kiện phím bổ trợ ở phía máy khách. Khi đó các phím Ctrl, Shift, Alt và Super không hoạt động nếu máy tính gửi không dùng backend `layer-shell`.
- **Wayfire.** Hãy dùng phiên bản mới của [Wayfire](https://github.com/WayfireWM/wayfire) (phải mới hơn ngày 23 tháng 10) và thêm `shortcuts-inhibit` vào danh sách plugin trong cấu hình Wayfire của bạn. Nếu không, việc đọc thao tác nhập không hoạt động.
- **Windows.** Con trỏ chuột không hiện khi gửi thao tác nhập tới một hệ thống Windows nếu máy đó không có chuột thật nào được gắn.
- **Sắp xếp máy tính.** Khung sắp xếp, việc chuyển qua nhiều máy tính và các ô hình nền chưa được kiểm tra trên Linux và có thể không hoạt động ở đó như mô tả. Các giới hạn khác của phần sắp xếp nằm trong [Sắp xếp các máy tính](/docs/arranging-computers/#limits).
- **Văn bản dài.** Việc sao chép văn bản dài hơn vài kilobyte còn mới. Đến nay nó chỉ được kiểm tra trên macOS, chưa được kiểm tra trên Windows hay Linux, và trên Linux nó có một số giới hạn riêng; xem [Văn bản dài](/docs/clipboard-sync/#long-text).
- **Tệp.** Các giới hạn của việc sao chép và kéo tệp nằm trong [Sao chép và kéo tệp](/docs/copying-files/).

## Điện thoại và máy tính bảng

RoamKey là phần mềm cho máy tính để bàn trên macOS, Windows và Linux. Không có phiên bản cho điện thoại hay máy tính bảng.

## Các backend đọc và thực hiện thao tác nhập

Để gửi sự kiện, một máy tính cần một backend đọc thao tác nhập. Để nhận sự kiện, nó cần một backend thực hiện thao tác nhập và một backend đọc thao tác nhập. RoamKey tự chọn backend phù hợp, dựa trên môi trường desktop hoặc compositor đang dùng.

### Thực hiện thao tác nhập

| Desktop | wlroots | libei | remote-desktop portal | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Có | | | | | |
| Wayland (KDE) | | Có | Có | | | |
| Wayland (GNOME) | | Có | Có | | | |
| Windows | | | | Có | | |
| macOS | | | | | Có | |
| X11 | | | | | | Có |

- `wlroots` dùng các giao thức [wlr-virtual-pointer-unstable-v1](https://wayland.app/protocols/wlr-virtual-pointer-unstable-v1) và [virtual-keyboard-unstable-v1](https://wayland.app/protocols/virtual-keyboard-unstable-v1). Hầu hết các compositor dựa trên wlroots đều có chúng.
- `libei` dùng [libei](https://gitlab.freedesktop.org/libinput/libei). Nó có trên GNOME 45 trở lên và KDE Plasma 6.1 trở lên.
- `xdp` dùng [remote-desktop portal của freedesktop](https://flatpak.github.io/xdg-desktop-portal/#gdbus-org.freedesktop.portal.RemoteDesktop). Nó có trên GNOME và Plasma.
- `x11`, `windows` và `macos` là các backend cho phiên X11, Windows và macOS.

### Đọc thao tác nhập

| Desktop | layer-shell | libei | windows | macos | x11 |
| --- | --- | --- | --- | --- | --- |
| Wayland (wlroots) | Có | | | | |
| Wayland (KDE) | Có | Có | | | |
| Wayland (GNOME) | | Có | | | |
| Windows | | | Có | | |
| macOS | | | | Có | |
| X11 | | | | | Chưa có |

- `layer-shell` tạo một cửa sổ rộng một pixel ở các cạnh của màn hình để bắt con trỏ, dùng [giao thức layer-shell](https://wayland.app/protocols/wlr-layer-shell-unstable-v1).
- `libei` dùng [libei](https://gitlab.freedesktop.org/libinput/libei). Nó có trên GNOME 45 trở lên và KDE Plasma 6.1 trở lên.
- `windows` và `macos` là các backend đọc thao tác nhập trên Windows và macOS.
- Việc đọc bằng `x11` chưa có; đang được phát triển.
- Trên Hyprland, RoamKey tự động ưu tiên việc đọc bằng `layer-shell`, vì việc cắm hoặc rút màn hình ở đó có thể làm rối việc đọc qua portal. Việc chọn backend một cách tường minh vẫn được ưu tiên hơn.
- Các máy tính chạy phiên bản hiện tại trao đổi toàn bộ bố cục màn hình của chúng. Việc vào một màn hình, quay lại từ đó và đặt con trỏ khi ấy theo đúng các cạnh ngoài thật, kể cả khi các màn hình lệch bậc hoặc nằm ở tọa độ âm. Các máy tính cũ hơn tiếp tục dùng một hình chữ nhật bao quanh mọi màn hình.
- Với `layer-shell`, khi RoamKey trả con trỏ về máy tính này như một giải pháp dự phòng cục bộ, nó đặt con trỏ ở cạnh màn hình hiện tại sau khi nhả khóa con trỏ, nếu compositor có đầu vào con trỏ ảo. Các compositor khác dùng gợi ý vị trí của khóa con trỏ.
