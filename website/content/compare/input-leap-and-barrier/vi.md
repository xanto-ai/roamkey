---
title: "So sánh RoamKey với Input Leap và Barrier"
description: "Input Leap đã bị lưu trữ (archive) và Barrier không còn được bảo trì. Cả hai chương trình bao gồm những gì, có nguồn cho từng nhận định, và RoamKey làm khác ra sao."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bản so sánh này cạnh logo RoamKey"
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, compare/synergy]
---

Barrier và Input Leap là các chương trình miễn phí, mã nguồn mở cùng một họ: Barrier được tách ra từ mã nguồn Synergy 1.9[^breadme], và Input Leap là một nhánh của Barrier do chính những người từng bảo trì Barrier thực hiện[^ilreadme]. Khác biệt chính so với RoamKey hiện nay là việc bảo trì. Kho mã Input Leap đã bị lưu trữ vào ngày 26 tháng 7 năm 2026 và ở chế độ chỉ đọc[^ilreadme], và ghi chú của Barrier v2.4.0 nói rằng Barrier không còn được bảo trì[^b240]. Cả hai vẫn là một lựa chọn cho những người đang chạy chúng hoặc có các hệ điều hành mà các chương trình mới hơn không bao gồm. RoamKey dành cho những người thiết lập một hệ thống mới trên các máy Mac, PC Windows và desktop Linux dùng Wayland hiện nay.

![RoamKey: Ba máy tính với ba bàn phím và ba chuột; hai trong số các bộ rời khỏi bàn, và một bộ là đủ cho cả ba máy](/media/one-desk.webp)

## So sánh cạnh nhau

| | RoamKey | Input Leap | Barrier |
| --- | --- | --- | --- |
| Giá và giấy phép | Miễn phí. GPL-3.0-or-later. | Miễn phí và mã nguồn mở. Tệp giấy phép là GNU GPL phiên bản 2 kèm một ngoại lệ cho phép OpenSSL[^illicense]. | Miễn phí và mã nguồn mở. Tệp giấy phép là GNU GPL phiên bản 2 kèm một ngoại lệ OpenSSL[^blicense]. |
| Hệ điều hành | Bộ cài cho macOS 15 trở lên trên chip Apple và cho Windows 10 trở lên bản 64-bit. Linux được dựng từ mã nguồn, cho desktop Wayland; dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. | Windows 10 và 11; macOS 10.12 trở lên; Linux; FreeBSD; OpenBSD. Không có Windows 32-bit[^ilreadme]. Hỗ trợ Wayland có từ v3.0.0, kèm ghi chú rằng XWayland sẽ không hoạt động đúng[^il300]. | Windows 7, 8, 8.1, 10 và 11; macOS, nơi giao diện cần 10.12 Sierra trở lên; Linux; FreeBSD; OpenBSD. Không có Windows 32-bit. Wayland không được hỗ trợ: "As of late 2021, there is no expected completion date for Wayland support"[^breadme]. |
| Tài khoản hoặc phần cứng đặc biệt | Không tài khoản. Máy tính chính là máy tính có gắn bàn phím và chuột. | Chưa xác minh. Các trang chúng tôi đã đọc không nhắc đến cả hai. | Chưa xác minh. Các trang chúng tôi đã đọc không nhắc đến cả hai. |
| Bảng nhớ tạm và tệp | Văn bản thuần, tối đa 100 MiB mỗi lần sao chép. Tệp và thư mục trên macOS và Windows (mới trên Windows, cần thử nghiệm thêm; chưa có trên Linux). Hình ảnh và văn bản có định dạng không được đồng bộ. | Có hỗ trợ chia sẻ bảng nhớ tạm, nhưng hiện chưa có trên Linux với Wayland. Kéo và thả không hoạt động trên Linux[^ilreadme]. v3.0.0 thêm giới hạn dung lượng bảng nhớ tạm và, dưới X11, việc chuyển đổi khi ảnh png, tiff, jpg và webp được sao chép và dán[^il300]. | Có hỗ trợ chia sẻ bảng nhớ tạm. Kéo và thả không hoạt động trên Linux[^breadme]. v2.4.0 thêm `--drop-target`, "improves drag and drop support on Windows when Barrier is being run as a portable app"[^b240]. |
| Mã hóa | Luôn bật: DTLS cho thao tác bàn phím và chuột, TLS cho tệp. | Chưa xác minh. README và ghi chú phát hành chúng tôi đã đọc không nói mã hóa có được bật theo mặc định hay không. | Từ v2.4.0, mã hóa là mặc định trên dòng lệnh: `--enable-crypto` trở thành mặc định và `--disable-crypto` tắt nó. Các kết nối SSL được xác nhận bằng dấu vân tay SHA256. Việc xác minh danh tính của máy khách mặc định tắt[^b240]. |
| Thiết lập | Mở RoamKey trên mọi máy tính và bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột. Các máy còn lại tự được tìm thấy; hãy kéo từng máy vào phần sắp xếp, đúng vị trí của nó trên bàn của bạn. | Trên máy chủ, kéo một màn hình mới vào lưới; tên màn hình phải khớp chính xác, kể cả chữ hoa và chữ thường. Trên máy khách, nhập địa chỉ IP của máy chủ, hoặc dùng Bonjour hay tự cấu hình khi được hỏi. `--config` nạp một tệp cấu hình[^ilreadme]. | Các bước giống nhau: màn hình được kéo vào một lưới trên máy chủ, địa chỉ IP của máy chủ hoặc tự cấu hình Bonjour trên máy khách, và `--config` cho tệp cấu hình[^breadme]. |
| Bảo trì | Phiên bản 0.19.2, phát hành ngày 2026-12-25. Bản phát hành công khai đầu tiên là 0.19.0, ngày 2026-12-22. | Trang kho mã ghi: "This repository was archived by the owner on Jul 26, 2026. It is now read-only."[^ilreadme] Bản phát hành mới nhất v3.0.3, đăng ngày 2025-06-13[^illatest]. Commit cuối cùng trên nhánh mặc định: 2025-11-27[^ilcommits]. | Ghi chú của v2.4.0 nói: "Barrier is no longer maintained and no longer receives improvements and security fixes. The primary developers have moved to the InputLeap project."[^b240] Bản phát hành mới nhất v2.4.0, đăng ngày 2021-11-01[^blatest]. Commit cuối cùng trên nhánh mặc định: 2022-02-04[^bcommits]. Bản thân kho mã không bị lưu trữ (archive)[^brepo]. |

## Khi nào Input Leap hoặc Barrier là lựa chọn tốt hơn

- **Chúng đã hoạt động tốt với bạn.** Nếu hệ thống của bạn đang chạy, không có gì buộc bạn phải đổi. Trước khi trông cậy vào một trong hai trong nhiều năm tới, hãy đọc thông báo lưu trữ của Input Leap[^ilreadme] và ghi chú bảo trì của Barrier[^b240] được trích trong bảng.
- **Bạn có một hệ điều hành cũ.** Barrier liệt kê Windows 7, 8 và 8.1[^breadme], và Input Leap liệt kê macOS 10.12 trở lên[^ilreadme]. Bộ cài RoamKey cần Windows 10 trở lên bản 64-bit, hoặc macOS 15 trở lên trên chip Apple.
- **Bạn dùng FreeBSD hoặc OpenBSD.** Cả hai chương trình đều liệt kê chúng[^ilreadme][^breadme]. RoamKey bao gồm macOS, Windows và Linux.
- **Bạn muốn một gói từ bản phân phối của mình.** README của Barrier dẫn tới một danh sách các gói trong nhiều bản phân phối[^breadme]. RoamKey chưa có gói cho Linux và được dựng từ mã nguồn.
- **Bạn sao chép hình ảnh dưới X11.** Input Leap v3.0.0 thêm việc chuyển đổi ảnh png, tiff, jpg và webp trong bảng nhớ tạm dưới X11[^il300]. RoamKey đồng bộ văn bản thuần và tệp, không đồng bộ hình ảnh.

## Khi nào RoamKey là lựa chọn tốt hơn

- **Bạn muốn một chương trình có bản phát hành còn mới.** RoamKey 0.19.2 được phát hành ngày 2026-12-25. Về tình trạng của Input Leap và Barrier, xem hàng bảo trì ở trên[^ilreadme][^b240].
- **Desktop Linux của bạn chạy Wayland.** RoamKey có thể điều khiển và được điều khiển dưới Wayland trên GNOME 45 trở lên, KDE Plasma 6.1 trở lên và hầu hết các compositor dựa trên wlroots, và văn bản bảng nhớ tạm hoạt động trên Linux. Barrier không hỗ trợ Wayland[^breadme], và Input Leap hiện không chia sẻ bảng nhớ tạm trên Linux với Wayland[^ilreadme].
- **Bạn không muốn nhập tên màn hình và địa chỉ.** Trong RoamKey, máy tính chính tự tìm các máy tính khác trong mạng cục bộ. Một máy tính mới không nhận được gì cho đến khi bạn kéo nó vào phần sắp xếp.
- **Bạn sao chép tệp giữa một máy Mac và một PC Windows.** RoamKey sao chép tệp và thư mục giữa macOS và Windows; trên Windows điều này còn mới và cần thử nghiệm thêm. Xem [Sao chép tệp](/docs/copying-files/).
- **Bạn muốn mã hóa mà không cần công tắc.** RoamKey luôn mã hóa thao tác bàn phím và chuột bằng DTLS và tệp bằng TLS. [Mã hóa](/docs/encryption/) mô tả điều này bảo vệ trước những gì.

## Cách chuyển sang

Nếu bạn muốn giữ gần với những gì đang có, hãy xem Deskflow trước: README của nó nêu rằng Deskflow từ v1.17.0.96 tương thích mạng với Input Leap và Barrier[^dreadme]. Xem [So sánh RoamKey và Deskflow](/compare/deskflow/).

Với RoamKey, mọi máy tính phải chạy RoamKey, nên tất cả máy tính đổi cùng lúc:

1. Cài RoamKey trên mọi máy tính từ [trang tải xuống](/download/).
2. Bấm **Đặt làm máy tính chính** trên máy tính có bàn phím và chuột, rồi kéo từng máy còn lại vào phần sắp xếp. [Bắt đầu](/docs/getting-started/) có chi tiết.

Không cần tên màn hình: mỗi máy tính hiện dưới tên riêng của nó. Mọi chương trình nằm trong [tổng quan](/compare/software-kvm-overview/).

![RoamKey: Ba máy tính nằm cạnh nhau trên khung sắp xếp, mỗi máy có tên riêng, máy tính chính ở giữa](/media/window-three.en.webp)

[^ilreadme]: Kho mã Input Leap, README và thông báo lưu trữ, <https://github.com/input-leap/input-leap>.
[^illicense]: Kho mã Input Leap, tệp giấy phép, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^il300]: Input Leap, ghi chú phát hành của v3.0.0, <https://github.com/input-leap/input-leap/releases/tag/v3.0.0>.
[^illatest]: Giao diện GitHub, bản phát hành mới nhất của Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^ilcommits]: Giao diện GitHub, các commit của Input Leap, <https://api.github.com/repos/input-leap/input-leap/commits>.
[^breadme]: Kho mã Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Kho mã Barrier, tệp giấy phép, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, ghi chú phát hành của v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Giao diện GitHub, bản phát hành mới nhất của Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^bcommits]: Giao diện GitHub, các commit của Barrier, <https://api.github.com/repos/debauchee/barrier/commits>.
[^brepo]: Giao diện GitHub, kho mã Barrier, <https://api.github.com/repos/debauchee/barrier>.
[^dreadme]: Kho mã Deskflow, README, <https://github.com/deskflow/deskflow>.
