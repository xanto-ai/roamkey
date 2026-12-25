---
title: "Dùng RoamKey trên Linux: Wayland, X11 và dựng từ mã nguồn"
description: "RoamKey làm được gì trên Linux dưới Wayland và dưới X11, cái gì chưa hoạt động ở đó, và cách dựng từ mã nguồn vì chưa có gói cài sẵn."
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: "Tiêu đề của hướng dẫn này cạnh logo RoamKey"
topic: t005
product: 0.19.2
related: [docs/os-support, docs/building-from-source, docs/command-line]
---

RoamKey chạy trên Linux, nhưng chưa có gói cài sẵn, nên bạn dựng nó từ mã nguồn. Dưới Wayland, một máy tính Linux có thể điều khiển các máy tính khác và được điều khiển. Dưới X11 nó chỉ có thể được điều khiển. Văn bản bảng nhớ tạm hoạt động. Linux chưa hỗ trợ sao chép tệp, và việc sắp xếp nhiều máy tính chưa được kiểm tra ở đó.

## Cái gì chạy trên Linux

| Tính năng | Trên Linux |
| --- | --- |
| Điều khiển máy tính khác | Dưới Wayland; không phải dưới X11 |
| Được điều khiển | Dưới Wayland và X11 |
| Văn bản bảng nhớ tạm | Có |
| Sao chép và kéo tệp | Chưa |
| Sắp xếp nhiều máy tính | Chưa được kiểm tra |
| Bộ cài hoặc gói | Không có; dựng từ mã nguồn |

Bảng tương tự cho cả ba hệ điều hành nằm trong [Hỗ trợ hệ điều hành](/docs/os-support/).

![Một bộ bàn phím và chuột gắn vào máy tính Windows ở giữa điều khiển cả một chiếc Mac xách tay và một máy tính Linux; cách sắp xếp nhiều máy tính có Linux chưa được thử nghiệm](/media/three-systems.webp)

## Dưới Wayland

Các desktop này được hỗ trợ:

- GNOME 45 trở lên
- KDE Plasma 6.1 trở lên
- Hầu hết các compositor dựa trên wlroots, gồm Sway 1.8 trở lên, Hyprland và Wayfire

RoamKey tự chọn cách đọc và phát lại thao tác nhập, tùy theo desktop. Trên GNOME và KDE Plasma, nó dùng libei, và để phát lại thao tác nhập nó cũng có thể dùng portal `RemoteDesktop` của desktop. Trên các compositor wlroots, nó dùng giao thức layer-shell để đọc thao tác nhập và các giao thức con trỏ ảo và bàn phím ảo của wlroots để phát lại.

Ba vấn đề đã biết:

- **Phím bổ trợ trên các compositor wlroots.** Một compositor wlroots không hỗ trợ libei, khi là máy tính được điều khiển, chỉ xử lý các phím bổ trợ Ctrl, Shift, Alt và Super nếu máy tính gửi thao tác nhập dùng phương pháp layer-shell. Với máy gửi khác, các phím này không hoạt động.
- **Wayfire.** Hãy dùng phiên bản mới, và thêm `shortcuts-inhibit` vào danh sách plugin trong cấu hình Wayfire. Nếu không, RoamKey không đọc được thao tác nhập.
- **Sắp xếp nhiều máy tính.** Khung sắp xếp, việc chuyển qua nhiều máy tính liên tiếp và các ô hình nền chưa được kiểm tra trên Linux. Chúng có thể không hoạt động ở đó như mô tả.

## Dưới X11

Dưới X11, RoamKey phát lại được thao tác nhập nhưng không đọc được nó. Trên thực tế, một máy tính X11 có thể được điều khiển bởi một máy tính chính chạy macOS, Windows hoặc Linux dưới Wayland, còn bàn phím và chuột của chính nó không chuyển sang các máy tính khác được. Việc đọc thao tác nhập dưới X11 nằm trong lộ trình và chưa làm xong.

## Dựng từ mã nguồn

RoamKey chưa có trong kho gói của Arch, Fedora hay nixpkgs. Bạn cần Rust, và các gói phát triển của GTK 4 và libadwaita. Sau đó một lệnh dựng và cài nó:

```sh
cargo install --git https://github.com/xanto-ai/roamkey roamkey
```

Chương trình nằm trong `~/.cargo/bin`. Tên các gói cho Debian và Ubuntu, Arch, Fedora và Nix có trong [Dựng từ mã nguồn](/docs/building-from-source/).

## Sau khi dựng

- **Khởi động.** Chạy `roamkey`. Cửa sổ mở ra, và các bước giống như trên các hệ điều hành khác: xem [Bắt đầu](/docs/getting-started/).
- **Tường lửa.** RoamKey dùng cổng UDP 4252 trừ khi bạn chọn cổng khác, và cùng số cổng đó qua TCP cho văn bản dài. Chạy `sudo roamkey firewall`. Với ufw hoặc firewalld, lệnh này tự thêm quy tắc; với nftables hoặc iptables, nó chỉ in ra lệnh và bạn tự chạy lệnh đó. Nó chỉ mở UDP. Để dùng văn bản dài, hãy tự cho phép thêm cùng số cổng đó qua TCP.
- **Khởi động khi đăng nhập.** RoamKey tự đăng ký để khởi động khi bạn đăng nhập, bằng một tệp trong `~/.config/autostart/`. Bản chạy từ thư mục `target` của một bản mã nguồn đã tải về không bao giờ được đăng ký.
- **Không có cửa sổ.** `roamkey daemon` chạy RoamKey ở chế độ nền, chẳng hạn như một dịch vụ người dùng systemd. Xem [Dòng lệnh](/docs/command-line/).
- **Cài đặt và nhật ký.** Tệp cấu hình là `~/.config/roamkey/config.toml`, và nhật ký nằm trong `~/.local/state/roamkey/`. Xem [Cấu hình](/docs/configuration/).

## Cái gì chưa hoạt động

- **Tệp.** Một máy tính Linux không tham gia việc sao chép hay kéo tệp. Bàn phím, chuột và văn bản bảng nhớ tạm hoạt động như thường. Trong cài đặt của các máy tính khác, **Gửi tệp** và **Nhận tệp** không dùng được cho một máy tính Linux: chúng bị làm xám.
- **Văn bản dài, chưa được kiểm tra.** Việc sao chép văn bản dài hơn vài kilobyte còn mới và chưa được kiểm tra trên Linux. Nó còn có một số giới hạn chỉ áp dụng cho Linux. Chúng được liệt kê trong [Đồng bộ bảng nhớ tạm](/docs/clipboard-sync/#long-text).
- **Làm máy tính chính dưới X11.** Xem phần trên.
- **Một gói cài sẵn.** Chưa có gói cho Linux, và RoamKey không tự cập nhật. Để nâng cấp, hãy thoát RoamKey, dựng phiên bản mới và cài đè lên bản cũ. Dùng cùng một phiên bản trên mọi máy tính.
- **Một số đoạn chữ bằng ngôn ngữ của bạn.** Desktop entry chỉ có bằng tiếng Anh, tiếng Đức và tiếng Trung giản thể.

Một số phần của RoamKey chưa được kiểm tra trên Linux. Nếu có gì không hoạt động trên desktop của bạn, hãy [mở một issue trên GitHub](https://github.com/xanto-ai/roamkey/issues) và nêu bản phân phối, desktop của bạn và phiên là Wayland hay X11. Các báo cáo từ desktop Linux hiện giúp ích nhất.
