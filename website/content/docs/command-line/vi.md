---
title: "Chạy RoamKey từ dòng lệnh hoặc như một dịch vụ nền"
description: "Các lệnh roamkey cho cửa sổ, giao diện dòng lệnh và chế độ daemon, các cổng tường lửa, dịch vụ systemd, và nơi lưu nhật ký."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về dòng lệnh, cạnh logo RoamKey trên nền tối"
product: 0.19.5
order: 13
guide: [usage, logs, systemd-service]
related: [docs/configuration, docs/installation, docs/building-from-source]
---

Chạy `roamkey` sẽ mở cửa sổ. `roamkey cli` cho phép dùng các lệnh của giao diện dòng lệnh, còn `roamkey daemon` giữ RoamKey chạy nền không có cửa sổ, chẳng hạn như một dịch vụ systemd. RoamKey luôn ghi nhật ký vào một tệp, nên luôn có bản ghi để xem ngay cả khi nó được khởi động mà không có cửa sổ dòng lệnh.

## Mở cửa sổ

Theo mặc định, giao diện GTK mở ra khi bạn chạy `roamkey`. Các bước tiếp theo nằm trong [Cách thiết lập RoamKey](/docs/getting-started/): mở RoamKey trên mọi máy tính, bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột, rồi kéo từng máy tính bạn nhận ra từ mục **Máy tính đang chờ được thêm** vào phần sắp xếp.

Nếu tính năng tự tìm không thấy một máy tính, hãy thêm nó bằng địa chỉ IP trong **Cài đặt**; xem [Thêm một máy tính](/docs/adding-a-computer/#add-a-computer-by-ip-address). Các dấu vân tay đã cấp quyền có thể được giữ trong tệp cấu hình; xem [Tệp cấu hình](/docs/configuration/).

Để khởi động mà không có cửa sổ chính, hãy chạy `roamkey --hidden`; xem [Mở khi đăng nhập](/docs/installation/#launch-at-login).

## Giao diện dòng lệnh

Truyền `cli` làm đối số để dùng giao diện dòng lệnh. Để liệt kê các lệnh có sẵn:

```sh
roamkey cli help
```

![Ba lệnh được gõ vào terminal: roamkey cli help, roamkey firewall và roamkey daemon](/media/terminal-commands.webp)

Để xem cách dùng một lệnh cụ thể:

```sh
roamkey cli <cmd> help
```

Không có lệnh dòng lệnh nào tương đương với việc thêm hoặc loại ra một máy tính mới; việc đó được làm trong cửa sổ máy tính chính.

Một giới hạn đã biết: trên Windows, lệnh gửi bằng `roamkey cli` có thể bị mất.

## Chế độ daemon

RoamKey có thể được khởi chạy ở chế độ daemon để giữ nó chạy nền, chẳng hạn trong một dịch vụ systemd. Hãy dùng lệnh con `daemon`:

```sh
roamkey daemon
```

## Trên Windows

`roamkey.exe` là một ứng dụng giao diện đồ họa, nên nó chỉ in ra cửa sổ dòng lệnh khi bạn giao cho nó việc cần làm: `roamkey.exe cli list`, `roamkey.exe --help`, `roamkey.exe daemon`. Gõ `roamkey.exe` đơn thuần tại dấu nhắc lệnh thì nó im lặng và tách rời, nên đóng cửa sổ dòng lệnh đó không kéo ứng dụng đi theo. Hãy đặt `ROAMKEY_LOG_LEVEL` (chẳng hạn thành `debug`) để một lần khởi chạy giao diện vẫn ghi nhật ký ra cửa sổ dòng lệnh.

Như mọi chương trình giao diện đồ họa trên Windows, dấu nhắc lệnh trả về ngay và không chờ lệnh chạy xong.

Khi chỉ có `roamkey daemon` đang chạy, các thông báo của Windows không hiển thị, vì chúng là bong bóng thông báo ở khay của ứng dụng RoamKey.

## Tường lửa và cổng

Nếu một máy tính vẫn không hiện ra, hãy chắc rằng cổng UDP `4252` (hoặc cổng bạn đã chọn) đang mở trong tường lửa. Sao chép tệp và văn bản dài giữa các máy tính cũng cần cùng số cổng đó được mở cho TCP. Ngoài ra, tính năng tự tìm cần multicast (mDNS) đi qua được trong mạng cục bộ.

Trên Windows, RoamKey tự thêm quy tắc tường lửa; xem [Cài đặt RoamKey](/docs/installation/#windows). Trên Linux, hãy chạy `sudo roamkey firewall`. Với ufw hoặc firewalld, lệnh này tự thêm quy tắc; với nftables hoặc iptables, nó chỉ in ra lệnh và bạn tự chạy lệnh đó. Nó chỉ mở UDP. Để dùng văn bản dài, hãy tự cho phép thêm cùng số cổng đó qua TCP.

## Dịch vụ systemd

Để khởi động RoamKey tự động cùng một phiên đồ họa, hãy dùng [tệp dịch vụ systemd](https://github.com/xanto-ai/roamkey/blob/v0.19.5/service/roamkey.service) có trong mã nguồn. Chép tệp vào `~/.config/systemd/user/` và bật dịch vụ:

```sh
cp service/roamkey.service ~/.config/systemd/user
systemctl --user daemon-reload
systemctl --user enable --now roamkey.service
```

Hãy chắc rằng dòng `ExecStart=/usr/bin/roamkey daemon` trong tệp trỏ đúng tới tệp nhị phân `roamkey` thực tế. Hãy sửa nếu tệp nhị phân không nằm dưới `/usr/bin`, chẳng hạn khi bạn cài nó bằng tay.

Chọn **Thoát RoamKey** từ khay trên Linux sẽ dừng dịch vụ người dùng đang chạy mà không tắt nó. Vì vậy một dịch vụ đã bật sẽ tự khởi động lại cùng phiên đồ họa tiếp theo.

## Nhật ký

RoamKey luôn ghi nhật ký vào một tệp, cũng như ra stderr. Nhờ vậy luôn có bản ghi để xem, kể cả khi ứng dụng được khởi động từ Dock, Finder, một mục đăng nhập hoặc menu Start, nơi stderr bị bỏ đi.

| Hệ điều hành | Thư mục |
| --- | --- |
| macOS | `~/Library/Logs/RoamKey/` |
| Linux | `$XDG_STATE_HOME/roamkey/` (mặc định `~/.local/state/roamkey/`) |
| Windows | `%LOCALAPPDATA%\RoamKey\logs\` |

Dịch vụ nền ghi `roamkey.log` và cửa sổ ghi `roamkey-gui.log`. Mỗi tệp được xoay vòng ở 20 MiB và giữ ba thế hệ cũ hơn (`roamkey.log.1` là mới nhất), nên nhật ký không bao giờ dùng quá khoảng 160 MiB tổng cộng. Các lần sập chương trình được ghi vào `panic.log` trong cùng thư mục; trên Windows đó là `%LOCALAPPDATA%\RoamKey\logs\panic.log`.

Hai biến môi trường thay đổi điều này:

- `ROAMKEY_LOG_LEVEL` đặt bộ lọc, theo cú pháp `env_logger`. Mặc định là `info`, cộng với `debug` cho đoạn mã xử lý việc vượt qua một cạnh và bàn giao (`roamkey::capture`, `roamkey::emulation`, `roamkey_input_capture`).
- `ROAMKEY_LOG_FILE=0` tắt việc ghi tệp và chỉ ghi nhật ký ra stderr.
