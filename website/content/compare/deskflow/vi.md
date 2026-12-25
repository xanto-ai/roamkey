---
title: "So sánh RoamKey và Deskflow"
description: "RoamKey và Deskflow đều miễn phí và mã nguồn mở. Trang này so sánh hệ điều hành, bảng nhớ tạm, mã hóa, thiết lập và bảo trì, với nguồn cho Deskflow."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bản so sánh này cạnh logo RoamKey"
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, compare/input-leap-and-barrier]
---

RoamKey và Deskflow đều là chương trình miễn phí, mã nguồn mở dùng chung một bàn phím và chuột, và Deskflow, giống RoamKey, mã hóa kết nối theo mặc định[^dreadme]. Khác biệt chính là phạm vi so với cách thiết lập. Deskflow liệt kê nhiều hệ điều hành hơn, gồm FreeBSD và Mac dùng chip Intel, và nêu khả năng tương thích mạng với Input Leap, Barrier và Synergy 1[^dreadme]. RoamKey tự tìm các máy tính khác và có bộ cài có chữ ký cho macOS và Windows. Deskflow dành cho những người cần các hệ điều hành hoặc khả năng tương thích đó. RoamKey dành cho những người dùng máy Mac, PC Windows và desktop Linux dùng Wayland mà không muốn nhập địa chỉ.

![RoamKey: Con trỏ di chuyển từ một chiếc Mac sang một máy tính Windows, văn bản được gõ ở đó bằng cùng một bàn phím, rồi con trỏ quay trở lại](/media/mac-windows.webp)

## So sánh cạnh nhau

| | RoamKey | Deskflow |
| --- | --- | --- |
| Giá và giấy phép | Miễn phí. GPL-3.0-or-later. Không có gói trả phí. | Miễn phí và mã nguồn mở, theo GPL-2.0 kèm ngoại lệ OpenSSL[^dreadme]. |
| Hệ điều hành | Bộ cài cho macOS 15 trở lên trên chip Apple và cho Windows 10 trở lên bản 64-bit. Linux được dựng từ mã nguồn: GNOME 45 trở lên, KDE Plasma 6.1 trở lên và hầu hết các compositor dựa trên wlroots. Dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. | Windows 10 v1809 trở lên. macOS 13 trở lên cho các bản dựng của dự án dành cho chip Apple; macOS 12 trở lên cho Mac dùng chip Intel hoặc bản dựng tại chỗ. Linux cần libei 1.3+ và libportal 0.8+ cho máy chủ và máy khách, và Qt 6.7+ cho giao diện; với các hệ thống không đáp ứng điều này, README gợi ý Flatpak. FreeBSD được hỗ trợ chính thức. Wayland được hỗ trợ, kèm ghi chú "Some features may be unavailable or broken on Wayland"[^dreadme]. |
| Tài khoản hoặc phần cứng đặc biệt | Không tài khoản. Máy tính chính là máy tính có gắn bàn phím và chuột. | Chưa xác minh. Các trang chúng tôi đã đọc không nhắc đến tài khoản hay phần cứng đặc biệt. |
| Bảng nhớ tạm và tệp | Văn bản thuần, tối đa 100 MiB mỗi lần sao chép. Tệp và thư mục trên macOS và Windows (mới trên Windows, cần thử nghiệm thêm; chưa có trên Linux). Hình ảnh và văn bản có định dạng không được đồng bộ. | Có hỗ trợ chia sẻ bảng nhớ tạm[^dreadme]. Một thiết lập giới hạn dung lượng bảng nhớ tạm, tính bằng megabyte, và một thiết lập khác tắt việc chia sẻ bảng nhớ tạm[^dconfig]. Ghi chú phát hành v1.27.0 liệt kê hỗ trợ bảng nhớ tạm cho Wayland[^d127]. Những định dạng nào, như văn bản và hình ảnh: Chưa xác minh. Sao chép hoặc kéo tệp: Chưa xác minh. |
| Mã hóa | Luôn bật: DTLS cho thao tác bàn phím và chuột, TLS cho tệp. Mỗi máy tính có chứng chỉ riêng. | Mã hóa TLS được bật theo mặc định[^dreadme]. Thiết lập `tlsEnabled` có giá trị mặc định `true`[^dconfig]. |
| Thiết lập | Mở RoamKey trên mọi máy tính và bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột. Các máy còn lại tự được tìm thấy; hãy kéo từng máy vào phần sắp xếp. Bộ cài có chữ ký, và ứng dụng macOS được Apple công chứng (notarize). | Một giao diện và một tệp cấu hình văn bản thuần; máy khách được cho địa chỉ IP hoặc tên máy của máy chủ[^dconfig]. Không có tự tìm, và dự án không có ý định phát triển, theo một trang wiki được đánh dấu là chính xác tính đến tháng 10 năm 2024[^forks]. Nó có thể chạy từ dòng lệnh mà không cần giao diện[^dwiki]. README nói rằng macOS báo các ứng dụng chưa ký là bị hỏng, vì dự án không dùng chứng chỉ Apple để công chứng, và Windows cần cài riêng Microsoft Visual C++ Redistributable[^dreadme]. Sắp xếp các máy tính bằng cách kéo: Chưa xác minh. |
| Bảo trì | Phiên bản 0.19.2, phát hành ngày 2026-12-25. Bản phát hành công khai đầu tiên là 0.19.0, ngày 2026-12-22. RoamKey không tự cập nhật. | Bản phát hành mới nhất v1.27.0, đăng ngày 2026-10-01[^dlatest]. Một bản dựng tiền phát hành liên tục, "Continuous v1.27.0.38", mang ngày 2026-12-23[^dreleases]. Kho mã không bị lưu trữ (archive), và lần đẩy mã cuối cùng là ngày 2026-12-23[^drepo]. |

## Khi nào Deskflow là lựa chọn tốt hơn

- **Bạn cần một hệ điều hành mà RoamKey không bao gồm.** Deskflow nêu Windows, macOS, Linux và các hệ thống phái sinh BSD, hỗ trợ chính thức FreeBSD, và hỗ trợ Mac dùng chip Intel từ macOS 12[^dreadme]. RoamKey chỉ có bộ cài cho Mac chip Apple và Windows 64-bit.
- **Một số máy tính của bạn đã chạy một chương trình liên quan.** Deskflow từ v1.17.0.96 tương thích mạng với Input Leap, Barrier và Synergy 1; Synergy 3 chưa tương thích[^dreadme]. Với RoamKey, mọi máy tính phải chạy RoamKey.
- **Bạn không muốn dựng từ mã nguồn trên Linux.** Với các hệ thống Linux không đáp ứng yêu cầu thư viện của nó, README của Deskflow gợi ý dùng Flatpak[^dreadme]. RoamKey chưa có gói cho Linux.
- **Bạn muốn tự đặt giới hạn bảng nhớ tạm.** Deskflow có một thiết lập cho giới hạn dung lượng bảng nhớ tạm, tính bằng megabyte[^dconfig]. Trong RoamKey, giới hạn cho văn bản được cố định ở 100 MiB mỗi lần sao chép, và văn bản dài hơn không được gửi.
- **Bạn coi trọng lịch sử lâu dài.** Deskflow ban đầu được Chris Schoeneman tạo ra với tên Synergy vào năm 2001[^dreadme]. Nó là dự án thượng nguồn chính thức của Synergy, công ty tài trợ cho nó bằng cách đóng góp mã và hỗ trợ tài chính[^drel].

## Khi nào RoamKey là lựa chọn tốt hơn

- **Bạn không muốn nhập địa chỉ.** Trong RoamKey, máy tính chính tự tìm các máy tính khác trong mạng cục bộ, và một máy tính mới không nhận được gì cho đến khi bạn kéo nó vào phần sắp xếp. Theo wiki của nó, Deskflow không có tự tìm[^forks].
- **Bạn muốn bộ cài mở ra mà không cần thêm bước nào.** Ứng dụng RoamKey cho macOS được ký bằng Developer ID và được Apple công chứng (notarize), và bộ cài Windows được ký và không cần quyền quản trị. Với Deskflow, hãy xem các ghi chú về công chứng và về Visual C++ Redistributable trong README của nó[^dreadme].
- **Các desktop Linux của bạn chạy Wayland.** RoamKey có thể điều khiển và được điều khiển dưới Wayland trên GNOME 45 trở lên, KDE Plasma 6.1 trở lên và hầu hết các compositor dựa trên wlroots, và văn bản bảng nhớ tạm hoạt động ở đó. README của Deskflow nói rằng Wayland được hỗ trợ và một số tính năng có thể không có hoặc bị hỏng trên Wayland[^dreadme]. RoamKey có giới hạn riêng trên Linux: chưa có sao chép tệp, và cả văn bản dài lẫn việc sắp xếp nhiều máy tính đều chưa được kiểm tra ở đó.

![RoamKey: Cửa sổ của máy tính chính với một máy tính đã kết nối trên khung sắp xếp, và bên dưới là thẻ của hai máy mới đang chờ được thêm](/media/window-allow.en.webp)

## Cách chuyển sang

Deskflow được thiết lập với một máy chủ và các máy khách, và mỗi máy khách được cho địa chỉ của máy chủ[^dconfig]. RoamKey không có địa chỉ nào để nhập: bạn chọn máy tính chính, tức máy tính có bàn phím và chuột, và nó tìm các máy còn lại.

1. Cài RoamKey trên mọi máy tính, từ [trang tải xuống](/download/) hoặc, trên Linux, bằng cách [dựng từ mã nguồn](/docs/building-from-source/).
2. Làm theo [Bắt đầu](/docs/getting-started/): **Đặt làm máy tính chính**, rồi kéo các máy còn lại vào.

Nếu một máy tính không được tìm thấy, RoamKey cũng có thể thêm nó bằng địa chỉ IP; xem [Thêm một máy tính](/docs/adding-a-computer/). Các chương trình khác nằm trong [tổng quan](/compare/software-kvm-overview/).

[^dreadme]: Kho mã Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Kho mã Deskflow, tài liệu cấu hình, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^d127]: Deskflow, ghi chú phát hành của v1.27.0, <https://github.com/deskflow/deskflow/releases/tag/v1.27.0>.
[^forks]: Wiki của Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dwiki]: Wiki của Deskflow, trang chủ, <https://github.com/deskflow/deskflow/wiki>.
[^drel]: Wiki của Deskflow, "Relationship with Synergy", <https://github.com/deskflow/deskflow/wiki/Relationship-with-Synergy>.
[^dlatest]: Giao diện GitHub, bản phát hành mới nhất của Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^dreleases]: Giao diện GitHub, các bản phát hành của Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases>.
[^drepo]: Giao diện GitHub, kho mã Deskflow, <https://api.github.com/repos/deskflow/deskflow>.
