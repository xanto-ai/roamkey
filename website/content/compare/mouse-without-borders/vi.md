---
title: "Mouse Without Borders và máy Mac: RoamKey so sánh ra sao"
description: "Mouse Without Borders là một phần của PowerToys, có yêu cầu hệ thống chỉ liệt kê Windows. So sánh với RoamKey trên macOS, Windows và Linux, có nguồn."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bản so sánh này cạnh logo RoamKey"
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, docs/copying-files]
---

Mouse Without Borders là một công cụ nằm trong Microsoft PowerToys, một bộ tiện ích miễn phí, mã nguồn mở của Microsoft[^pt]. Nó điều khiển tối đa bốn máy tính từ một bàn phím và chuột[^mwb], và yêu cầu hệ thống của PowerToys chỉ liệt kê Windows[^ptinstall]. RoamKey chạy trên macOS, Windows và Linux. Nếu mọi máy tính trên bàn đều chạy Windows và có không quá bốn máy, Mouse Without Borders là lựa chọn phù hợp[^mwb]. RoamKey dành cho những bàn làm việc có thêm một máy Mac hoặc một máy tính Linux, hoặc có hơn bốn máy tính.

![RoamKey: Con trỏ di chuyển từ một chiếc Mac sang một máy tính Windows, văn bản được gõ ở đó bằng cùng một bàn phím, rồi con trỏ quay trở lại](/media/mac-windows.webp)

## So sánh cạnh nhau

| | RoamKey | Mouse Without Borders |
| --- | --- | --- |
| Giá và giấy phép | Miễn phí. GPL-3.0-or-later. | Miễn phí và mã nguồn mở, là một phần của Microsoft PowerToys[^pt]. PowerToys theo giấy phép MIT[^ptlicense]. |
| Hệ điều hành | Bộ cài cho macOS 15 trở lên trên chip Apple và cho Windows 10 trở lên bản 64-bit. Linux được dựng từ mã nguồn, cho desktop Wayland; dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. | Windows 11, hoặc Windows 10 phiên bản 2004 (20H1, build 19041) trở lên, trên bộ xử lý x64 hoặc ARM64. Các yêu cầu chỉ liệt kê Windows; trang không nhắc đến macOS hay Linux[^ptinstall]. |
| Tài khoản hoặc phần cứng đặc biệt | Không tài khoản. Máy tính chính là máy tính có gắn bàn phím và chuột. Không giới hạn số máy tính. | Có cần tài khoản hay không: Chưa xác minh; trang không nhắc đến. Hai máy tính được liên kết bằng một khóa bảo mật: nó được tạo trên một máy và nhập trên máy kia, cùng với tên của máy đầu tiên. Tối đa bốn máy tính[^mwb]. |
| Bảng nhớ tạm và tệp | Văn bản thuần, tối đa 100 MiB mỗi lần sao chép. Tệp và thư mục với dung lượng bất kỳ trên macOS và Windows (mới trên Windows, cần thử nghiệm thêm; chưa có trên Linux). Hình ảnh và văn bản có định dạng không được đồng bộ. | Bảng nhớ tạm được chia sẻ và tệp được truyền giữa các máy. Tệp được sao chép qua bảng nhớ tạm, với giới hạn 100 MB. Sao chép và dán hoạt động với một tệp duy nhất, kéo và thả cũng vậy, nhưng không hoạt động với tệp trên mạng. Thư mục và nhiều tệp phải được nén vào một tệp zip trước[^mwb]. Hình ảnh qua bảng nhớ tạm: Chưa xác minh. |
| Mã hóa | Luôn bật: DTLS cho thao tác bàn phím và chuột, TLS cho tệp. | Chưa xác minh. Tài liệu mô tả một khóa bảo mật và không nói kết nối có được mã hóa hay không[^mwb]. |
| Thiết lập | Mở RoamKey trên mọi máy tính và bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột. Các máy còn lại tự được tìm thấy; hãy kéo từng máy vào phần sắp xếp, đúng vị trí của nó trên bàn của bạn. | Trong phần cài đặt PowerToys. Bạn nhập tay tên của máy tính kia và khóa bảo mật, rồi kéo biểu tượng các thiết bị vào thứ tự; bố cục là một hàng hoặc một lưới 2 nhân 2. Nó có thể được cài như một dịch vụ để điều khiển cả màn hình khóa và các chương trình chạy với quyền nâng cao; Microsoft cảnh báo rằng điều này kéo theo rủi ro bảo mật bổ sung[^mwb]. Tự tìm: Chưa xác minh. |
| Bảo trì | Phiên bản 0.19.2, phát hành ngày 2026-12-25. Bản phát hành công khai đầu tiên là 0.19.0, ngày 2026-12-22. RoamKey không tự cập nhật. | Bản phát hành mới nhất của PowerToys là "Release v0.103.3551", đăng ngày 2026-12-22[^ptlatest]. Kho mã không bị lưu trữ (archive), và lần đẩy mã cuối cùng là từ 2026-12-24[^ptrepo]. Trang tài liệu được cập nhật lần cuối vào 2026-06-13[^mwb]. |

## Khi nào Mouse Without Borders là lựa chọn tốt hơn

- **Mọi máy tính đều chạy Windows.** Mouse Without Borders đến từ Microsoft, không tốn tiền và là một phần của PowerToys[^pt].
- **Bạn muốn gõ trên mọi máy tính cùng lúc.** Một phím tắt gửi cùng thao tác nhập tới mọi máy tính, và một phím tắt khác khóa tất cả[^mwb].
- **Bạn cần màn hình khóa hoặc các chương trình có quyền nâng cao.** Khi được cài như một dịch vụ, Mouse Without Borders điều khiển được màn hình khóa và các chương trình chạy với quyền nâng cao[^mwb].
- **Bạn có một PC Windows với bộ xử lý ARM64.** PowerToys liệt kê x64 và ARM64[^ptinstall]. Bộ cài RoamKey cho Windows là bản dựng x64.
- **Bạn dừng ở bốn máy tính và mỗi lần một tệp.** Trong các giới hạn đó, bảng nhớ tạm và các tệp đơn lẻ đến 100 MB đều được bao gồm[^mwb].

## Khi nào RoamKey là lựa chọn tốt hơn

- **Có một máy Mac hoặc một máy tính Linux trên bàn.** RoamKey có bộ cài cho macOS và Windows và được dựng từ mã nguồn trên Linux. Khi đó một bàn phím và chuột dùng được trên cả ba hệ điều hành. Hướng dẫn [Dùng chung bàn phím và chuột giữa Mac và Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) cho thấy cách thiết lập.
- **Bạn có hơn bốn máy tính.** RoamKey không giới hạn số máy tính. Bạn đặt chúng lên một khung sắp xếp, ở phía nào cũng được, và con trỏ có thể đi qua nhiều máy liên tiếp.
- **Bạn sao chép thư mục hoặc nhiều tệp.** Giữa macOS và Windows, RoamKey sao chép một tệp hay nhiều tệp, và cả thư mục, với dung lượng bất kỳ; chúng được gửi khi bạn dán. Trên Windows điều này còn mới và cần thử nghiệm thêm. Xem [Sao chép tệp](/docs/copying-files/).
- **Bạn muốn biết chắc kết nối được mã hóa.** RoamKey luôn mã hóa thao tác bàn phím và chuột bằng DTLS và tệp bằng TLS, và mỗi máy tính có chứng chỉ riêng.
- **Bạn không muốn nhập tên và khóa.** Máy tính chính tự tìm các máy tính khác trong mạng cục bộ, và một máy tính mới không nhận được gì cho đến khi bạn kéo nó vào phần sắp xếp.

RoamKey có giới hạn riêng: hình ảnh và văn bản có định dạng không được đồng bộ, và việc sao chép tệp đến và đi từ Windows còn mới.

## Cách chuyển sang

Nếu mọi máy tính đều chạy Windows và thiết lập hiện tại làm đúng điều bạn cần, bạn không cần đổi. Khi một máy Mac vào bàn, RoamKey sẽ được cài trên mọi máy tính, kể cả các PC Windows.

1. Tải các bộ cài từ [trang tải xuống](/download/). Bộ cài Windows không cần quyền quản trị. Ở lần khởi động đầu, nếu Tường lửa Windows chưa có quy tắc cho RoamKey, RoamKey xin xác nhận quyền quản trị một lần và thêm một quy tắc.
2. Bấm **Đặt làm máy tính chính** trên máy tính có bàn phím và chuột, rồi kéo từng máy còn lại vào phần sắp xếp. Trên máy Mac, macOS trước hết yêu cầu bạn cho phép Trợ năng và Giám sát đầu vào.

![RoamKey: Cửa sổ của máy tính chính với một máy tính đã kết nối trên khung sắp xếp, và bên dưới là thẻ của hai máy mới đang chờ được thêm](/media/window-allow.en.webp)

[Bắt đầu](/docs/getting-started/) có mọi bước, và [tổng quan](/compare/software-kvm-overview/) liệt kê các chương trình khác.

[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, cài đặt PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Kho mã PowerToys, tệp giấy phép, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Giao diện GitHub, bản phát hành mới nhất của PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^ptrepo]: Giao diện GitHub, kho mã PowerToys, <https://api.github.com/repos/microsoft/PowerToys>.
