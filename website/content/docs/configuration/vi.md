---
title: "Tệp cấu hình RoamKey: giải thích config.toml"
description: "Vị trí của config.toml, một ví dụ để sao chép, bốn công tắc chia sẻ, Command làm Control, vượt cạnh bằng phím bổ trợ và địa chỉ kết nối."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về tệp cấu hình, cạnh logo RoamKey trên nền tối"
product: 0.19.5
order: 12
guide: [configuration]
related: [docs/settings-and-language, docs/clipboard-sync, docs/command-line]
---

RoamKey đọc tệp `$XDG_CONFIG_HOME/roamkey/config.toml` khi khởi động và nạp các máy tính được liệt kê trong đó. `$XDG_CONFIG_HOME` mặc định là `~/.config/`; trên Windows, cài đặt nằm trong `%LOCALAPPDATA%\RoamKey\`. Để tạo tệp, hãy sao chép ví dụ bên dưới. Các tùy chọn của một kết nối cũng có thể được đặt trong cửa sổ cài đặt.

## Cấu hình ví dụ

```toml
# example configuration

# configure release bind
release_bind = [ "KeyA", "KeyS", "KeyD", "KeyF" ]

# optional port (defaults to 4252)
port = 4252

# start RoamKey when you sign in (defaults to true; only false is written)
launch_at_login = true

# Windows: set once the one-time firewall prompt has been shown
# (defaults to false; only true is written)
# firewall_prompted = true

# interface language (defaults to following the system; the key is removed
# again by choosing "Same as System"). One of: en, zh-Hans, zh-Hant, es, ar,
# id, pt-BR, fr, ja, ru, de, it, nl, pl, tr, vi, ko, hi. Anything else follows
# the system.
# ui_language = "de"

# list of authorized tls certificate fingerprints that
# are accepted for incoming traffic
# (the short form below gives a description only; all four sharing
# switches are then off, see "Sharing defaults")
[authorized_fingerprints]
"bc:05:ab:7a:a4:de:88:8c:2f:92:ac:bc:b8:49:b8:24:0d:44:b3:e6:a4:ef:d7:0b:6c:69:6d:77:53:0b:14:80" = "studio-mac"

# define a client on the right side with host name "studio-mac.local"
[[clients]]
# position (left | right | top | bottom): the cell next to the host on that
# side; an arrangement made on the canvas takes precedence, see below
position = "right"
# hostname
hostname = "studio-mac.local"
# activate this client immediately when roamkey is started
activate_on_startup = true
# optional list of (known) ip addresses
ips = ["192.168.1.20"]

# define a client on the left side with host name "office-pc.local"
[[clients]]
position = "left"
# The hostname is optional: When no hostname is specified,
# at least one ip address needs to be specified.
hostname = "office-pc.local"
# ips are optional: peers running roamkey advertise every interface
# over mDNS, so a hostname alone discovers them all
# optional port
port = 4252
# optional base policy: "fastest" (default) or "auto"
mode = "fastest"
# macOS sender only: make Command act as Control for this peer
command_as_ctrl = true
# optional: cross this edge only while either Control key is held
require_crossing_modifier = true
crossing_modifier = "control"
# sharing switches, see "Sharing defaults" and "Clipboard Sync"
clipboard_send = true
clipboard_receive = true
file_send = true
file_receive = true
# Written by RoamKey only on connections it created itself, and only
# when true: clipboard and file sharing with this computer is open. Set when
# you add the computer, or, on a connection created before adding existed, once the
# pointer has entered this computer. While it is absent on such an older
# connection, nothing is shared. Connections you add by hand have no such key
# and are never held back.
# entered = true
```

`position` có thể là `left`, `right`, `top` hoặc `bottom`.

![Trong config.toml, position cho biết một máy tính nằm ở phía nào của máy tính chính: khi ghi left thay cho right, ô của nó nằm ở phía bên kia](/media/config-file.webp)

Các ký hiệu phím trong `release_bind` được đặt tên như trong [input-event/src/scancode.rs](https://github.com/xanto-ai/roamkey/blob/v0.19.5/input-event/src/scancode.rs). Các tên này có thể thay đổi.

## Các khóa do RoamKey tự ghi

Phần sắp xếp thực hiện trên khung sắp xếp được lưu trong bảng `[arrangement]` với mỗi máy tính một `[[arrangement.cell]]` (`fp`, `x`, `y`, `name`, `os`). Máy tính chính nằm ở `x = 0, y = 0`. RoamKey ghi lại bảng này mỗi khi phần sắp xếp thay đổi, và mỗi máy tính giữ bản của riêng mình, do máy tính chính làm mới. Đừng sửa nó khi RoamKey đang chạy: thay đổi như vậy không có hiệu lực và bị ghi đè.

RoamKey cũng tự ghi một vài khóa khi bạn dùng các tính năng máy tính chính và kết nối:

- ở cấp trên cùng: `role`, `owner`, `owner_name`, `require_join_confirm`, `suspended`, `dismissed`, `discover_round`, `declined_rounds`, `handover_to`, `handover_approved` và bảng `[arrangement]`;
- trên các kết nối do nó tạo: `fingerprint`, `managed`, `entered` và `cell`.

Bình thường bạn không ghi chúng bằng tay. Chúng được mô tả trong [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md#roles-and-joining-configuration-keys).

## Mặc định chia sẻ

Mỗi kết nối có bốn công tắc chia sẻ. Văn bản bảng nhớ tạm và tệp tách biệt nhau: mỗi chiều có công tắc riêng, theo từng máy tính.

| Khóa | Ở đâu | Ý nghĩa |
| --- | --- | --- |
| `clipboard_send` | `[[clients]]` | văn bản bạn sao chép ở đây được gửi tới máy tính này |
| `clipboard_receive` | `[[clients]]` | văn bản sao chép trên máy tính này được áp dụng ở đây |
| `file_send` | `[[clients]]` | tệp bạn sao chép hoặc kéo ở đây có thể đi tới máy tính này |
| `file_receive` | `[[clients]]` | tệp được sao chép hoặc kéo trên máy tính này có thể đến đây |

Cùng bốn khóa này tồn tại trên mỗi mục `[authorized_fingerprints."<fingerprint>"]`. Ở đó, `*_send` nghĩa là “tới máy tính đó qua kết nối đến của nó” và `*_receive` nghĩa là “từ máy tính đó”. Cách hai đầu phối hợp với nhau được mô tả trong [Đồng bộ bảng nhớ tạm hoạt động thế nào](/docs/clipboard-sync/).

- **Kết nối mới.** Một kết nối bạn thêm, và một máy tính bạn cấp quyền, bắt đầu với cả bốn công tắc bật. Cửa sổ cài đặt hiển thị chúng là **Chia sẻ bảng nhớ tạm với máy tính đó**, **Nhận bảng nhớ tạm từ máy tính đó**, **Gửi tệp** và **Nhận tệp**. Cấp quyền cho một máy tính đã được cấp quyền chỉ cập nhật tên của nó; các công tắc giữ nguyên giá trị.
- **Mục đã có.** Một mục giữ các giá trị nó có trong `config.toml`.
- **Tệp viết bằng tay.** Khóa bảng nhớ tạm bị thiếu được tính là tắt. Khóa tệp bị thiếu thì theo khóa bảng nhớ tạm của cùng mục: `file_send` theo `clipboard_send`, và `file_receive` theo `clipboard_receive`. Lần đầu RoamKey lưu tệp, nó ghi cả hai khóa tệp ra một cách tường minh, true hoặc false, nên từ đó các khóa tệp độc lập. Dạng ngắn `"<fingerprint>" = "name"` của `authorized_fingerprints` có mọi công tắc ở trạng thái tắt.

Tắt một công tắc có hiệu lực ngay và được giữ qua các lần khởi động lại.

![Bốn công tắc chia sẻ của một kết nối trong cửa sổ Cài đặt: hai cho bảng nhớ tạm và hai cho tệp, tất cả đều đã bật](/media/window-sharing.en.webp)

## Command làm Control trên Mac

Trên Mac, mỗi máy khách đi có một công tắc tùy chọn **Dùng Command làm Control**. Mặc định nó tắt. Nó hữu ích khi máy tính kia chạy Windows hoặc Linux: Command+C, V, A và Z đến đó thành Ctrl+C, V, A và Z.

Đây là một bí danh một chiều, không phải hoán đổi. Phím Control thật vẫn hoạt động như Control, còn Command không còn hoạt động như phím Super hay phím Windows của máy kia đối với máy khách đó. Trong tệp, hãy đặt `command_as_ctrl = true` trên mục `[[clients]]`. Khóa này bị bỏ qua khi máy tính gửi không chạy macOS.

## Yêu cầu phím bổ trợ để chuyển sang

Mỗi máy khách đi có một công tắc tùy chọn **Yêu cầu phím bổ trợ để chuyển sang**. Khi bật, di chuyển vào cạnh của máy khách đó sẽ không làm gì trừ khi giữ phím bổ trợ đã chọn. Khi giữ phím, việc chuyển sang hoạt động hệt như chuyển sang tự động. Phím bên trái hoặc bên phải đều được.

Hãy chọn Control, Alt/Option, Shift hoặc Super/Command/Windows trong cửa sổ cài đặt. Trong tệp, các thiết lập trên mục `[[clients]]` là `require_crossing_modifier = true` và `crossing_modifier = "control"`, `"alt"`, `"shift"` hoặc `"super"`. Mặc định là tắt, nên các máy khách hiện có vẫn chuyển sang tự động.

Trên các backend báo được phím bổ trợ nào đang được giữ ở cạnh, RoamKey kiểm tra điều này trước khi khóa hoặc ẩn con trỏ. Khi đó một lần chuyển sang bị chặn sẽ dừng ở cạnh màn hình cục bộ mà không có thao tác giữ rồi nhả ngắn. Việc kiểm tra này bị bỏ qua hoàn toàn khi công tắc tắt.

## Máy tính có nhiều hơn một địa chỉ

Một máy tính có nhiều hơn một địa chỉ, chẳng hạn một laptop vừa cắm dây vừa dùng Wi-Fi, quảng bá địa chỉ của mọi giao diện mạng qua mDNS. RoamKey tìm thấy tất cả mà không cần cài đặt nào. Cho chúng chạy đua và dùng địa chỉ nào kết nối trước có thể rơi vào đường Wi-Fi chậm, nên bạn có thể tự chọn.

Danh sách thả xuống **Địa chỉ kết nối** trong cửa sổ cài đặt liệt kê mọi ứng viên kèm địa chỉ IP, loại giao diện (Có dây hoặc Wi-Fi) và độ trễ của nó. Loại giao diện do máy tính kia quảng bá; độ trễ đến từ một lần dò nhẹ chạy nền. Danh sách thả xuống đưa ra:

- **Tự động**: cho mọi ứng viên chạy đua, ưu tiên giao diện chính được quảng bá qua mDNS. Nó không bao giờ tự chuyển.
- **Nhanh nhất** (mặc định): ưu tiên ứng viên tới được có độ trễ thấp nhất và ở lại đó. Nó chỉ chuyển khi đường đang dùng chết hoặc một đường khác nhanh hơn nhiều trong một thời gian dài. Chuyển nghĩa là kết nối lại, và kết nối lại đẩy con trỏ về máy tính này. Vì vậy RoamKey chờ một giờ kể từ lần cuối con trỏ vào máy kia (dù sao kết nối cũng được thay thế), và chuyển nhiều nhất một lần mỗi năm phút cho mỗi máy. Chế độ này hoạt động trên mọi mạng mà không cần cấu hình.
- **Một địa chỉ cụ thể**: ghim kết nối vào địa chỉ IP đó chỉ trên mạng hiện tại. Việc ghim được giữ (không có chuyển dự phòng ngầm). Nó gắn với một dấu vân tay của mạng (địa chỉ MAC của cổng mặc định), nên một địa chỉ ghim ở nhà không làm hỏng kết nối trên một mạng khác. Ở đó, RoamKey quay về `mode` cơ bản.

`mode` được lưu trên mục `[[clients]]`. Các địa chỉ ghim theo từng mạng được lưu trong bảng `network_locks`, khóa theo dấu vân tay mạng, chỉ với địa chỉ IP dạng số. Các địa chỉ tìm thấy, độ trễ và nhãn giao diện là trạng thái trực tiếp và không được lưu.
