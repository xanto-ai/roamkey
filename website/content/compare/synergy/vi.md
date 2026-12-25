---
title: "So sánh RoamKey và Synergy"
description: "RoamKey và Synergy khác nhau thế nào về giá, giấy phép, hệ điều hành, bảng nhớ tạm, tệp, mã hóa và cách thiết lập, với nguồn cho mọi nhận định về Synergy."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bản so sánh này cạnh logo RoamKey"
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/deskflow, docs/encryption]
---

Synergy là một chương trình thương mại dùng chung một bàn phím và chuột giữa các máy tính. Nó được bán thành ba sản phẩm, Synergy 1, Synergy 3 và Synergy 4 Dragon, và mỗi sản phẩm có các gói quy định số máy tính và một số tính năng[^features]. RoamKey là phần mềm tự do với một bản tải duy nhất và không có gói. Synergy dành cho những người muốn có một công ty kiểm thử từng bản phát hành và hỗ trợ khách hàng, hoặc chạy một bản phân phối Linux hỗ trợ dài hạn[^sdeskflow]. RoamKey dành cho những người muốn một chương trình miễn phí, mã nguồn mở cho máy Mac, PC Windows và desktop Linux dùng Wayland, với mã hóa luôn bật.

Một lưu ý về tên gọi: công ty từng mang tên Symless trong vài năm và đã đổi lại tên thành Synergy vào tháng 7 năm 2026[^about]. Trang web vẫn ở symless.com, và chân trang của nó ghi Synergy App Ltd[^shome]. Trang tải xuống gọi sản phẩm thứ ba là "Synergy 4 Dragon Beta"[^sdownload].

![RoamKey: Ba máy tính với ba bàn phím và ba chuột; hai trong số các bộ rời khỏi bàn, và một bộ là đủ cho cả ba máy](/media/one-desk.webp)

## So sánh cạnh nhau

| | RoamKey | Synergy |
| --- | --- | --- |
| Giá và giấy phép | Miễn phí. GPL-3.0-or-later. Không có gói trả phí và không giới hạn số máy tính. | Trả phí. Giấy phép cá nhân là thanh toán một lần[^purchase]. Giá hiển thị ngày 2026-12-24 cho khách truy cập từ Hoa Kỳ, bằng đô la Mỹ: Synergy 3 Lite $49, Plus $59, Max $69; Synergy 1 Basic $29, Pro $39[^purchase]. Ngày 2026-12-25, trang này cũng mời một số khách truy cập mua gói thuê bao $5 mỗi tháng, bao gồm mọi sản phẩm Synergy[^purchase]. Giá Synergy 4 Dragon: Chưa xác minh. Trang chọn đơn vị tiền tệ theo quốc gia của khách truy cập, nên giá khác nhau theo khu vực[^purchase]. Gói quy định số máy tính: Synergy 1 Basic 3, Pro 15; Synergy 3 Lite 3, Plus 5, Max 15; Synergy 4 Dragon Lite 2, Plus 5, Max 15[^features]. Giấy phép: Synergy nêu rằng Synergy 1, và Core bên trong Synergy 3 và Synergy 4, theo GPL 2.0[^sdeskflow]; wiki của Deskflow, trong một danh sách được đánh dấu là chính xác tính đến tháng 10 năm 2024, ghi Synergy 3 là phần mềm độc quyền[^forks]. |
| Hệ điều hành | Bộ cài cho macOS 15 trở lên trên chip Apple và cho Windows 10 trở lên bản 64-bit. Linux được dựng từ mã nguồn: GNOME 45 trở lên, KDE Plasma 6.1 trở lên và hầu hết các compositor dựa trên wlroots. Dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. | Windows 10 trở lên: x64 và Arm cho Synergy 1, x64 cho Synergy 3 và Synergy 4 Dragon. macOS 12 trở lên trên chip Apple và Intel cho cả ba. Linux: Synergy 1 liệt kê phạm vi rộng nhất, gồm Rocky 8 và Ubuntu 22.04, trên x64 và Arm; Synergy 3 liệt kê deb, rpm, Arch và Flatpak, trên x64 và Arm; Synergy 4 Dragon liệt kê Debian 13, Fedora 43 trở lên, Ubuntu 26.04 và Arch, trên x64[^features]. Cả ba hoạt động trên Wayland và trên X11[^sdeskflow]. Trang mua hàng cũng nêu Raspberry Pi OS[^purchase]. |
| Tài khoản hoặc phần cứng đặc biệt | Không tài khoản và không khóa cấp phép. Máy tính chính là máy tính có gắn bàn phím và chuột, và các máy tính ở cùng một mạng cục bộ. | Yêu cầu hệ thống trên trang mua hàng: các máy tính ở cùng một mạng, và mỗi máy có màn hình riêng. Không cần kết nối internet để sử dụng. Giấy phép cá nhân được kích hoạt lần đầu chương trình khởi động làm máy chủ hoặc máy khách; với các mạng ngoại tuyến, tài khoản cung cấp một khóa sê-ri ngoại tuyến[^purchase]. Synergy 4 Dragon đang trong giai đoạn truy cập sớm và không có kích hoạt trong thời gian đó[^features]. Trang tải xuống có phần đăng nhập để biết bạn sở hữu sản phẩm nào[^sdownload]. Việc có phải đăng nhập mới chạy được chương trình hay không: Chưa xác minh. |
| Bảng nhớ tạm và tệp | Văn bản thuần, tối đa 100 MiB mỗi lần sao chép. Tệp và thư mục trên macOS và Windows (mới trên Windows, cần thử nghiệm thêm; chưa có trên Linux). Hình ảnh và văn bản có định dạng không được đồng bộ. | Văn bản và hình ảnh được sao chép và dán ở mọi gói của cả ba sản phẩm. Truyền tệp: không có ở Synergy 1 và Synergy 3; ở Synergy 4 Dragon chỉ có ở các gói Plus và Max[^features]. |
| Mã hóa | Luôn bật: DTLS cho thao tác bàn phím và chuột, TLS cho tệp. Mỗi máy tính có chứng chỉ riêng. | Tùy sản phẩm và gói. TLS có ở Synergy 1 Pro, ở Synergy 3 Plus và Max, và ở mọi gói của Synergy 4 Dragon, nơi nó được bật theo mặc định. Synergy 1 Basic và Synergy 3 Lite không có nó[^features]. |
| Thiết lập | Mở RoamKey trên mọi máy tính và bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột. Các máy còn lại tự được tìm thấy; hãy kéo từng máy vào phần sắp xếp, đúng vị trí của nó trên bàn của bạn. | Synergy 1 không có tự tìm: bạn nhập địa chỉ IP. Synergy 3 và Synergy 4 Dragon tự tìm các máy tính[^features]. Việc các máy tính có được sắp xếp bằng cách kéo trong giao diện hay không: Chưa xác minh. |
| Bảo trì | Phiên bản 0.19.2, phát hành ngày 2026-12-25. Bản phát hành công khai đầu tiên là 0.19.0, ngày 2026-12-22. RoamKey không tự cập nhật: các phiên bản mới được cài bằng tay. | Trang tải xuống hiển thị ngày 2026-12-24: Synergy 1 v1.22.5 (16 tháng 12 năm 2026), Synergy 3 v3.9.1 (29 tháng 10 năm 2026), Synergy 4 Dragon Beta v4.2.0 (21 tháng 12 năm 2026)[^sdownload]. Synergy nêu rằng cả ba đều được phát triển và có tính năng mới và bản sửa lỗi[^sdeskflow]. |

## Khi nào Synergy là lựa chọn tốt hơn

- **Bạn muốn có một công ty đứng sau chương trình.** Synergy tự mô tả là sản phẩm thương mại xây trên Deskflow, dự án mã nguồn mở. Công ty kiểm thử các bản phát hành trước khi công bố và cung cấp hỗ trợ khách hàng, và các giấy phép doanh nghiệp bổ sung hỗ trợ ưu tiên, cài đặt bị khóa và trợ giúp cài đặt trên nhiều máy tính[^sdeskflow]. Với RoamKey, lỗi và câu hỏi được gửi tới danh sách issue trên GitHub.
- **Bạn chạy một bản phân phối Linux hỗ trợ dài hạn.** Synergy 1 hỗ trợ các bản phân phối như vậy, ví dụ Ubuntu 22.04 và Rocky Linux 8[^sdeskflow]. RoamKey chưa có gói cho Linux và được dựng từ mã nguồn.
- **Các máy tính Linux của bạn chạy X11.** Synergy nêu rằng cả ba sản phẩm hoạt động trên X11 cũng như trên Wayland[^sdeskflow]. Với RoamKey, một máy tính Linux dưới X11 chỉ có thể được điều khiển.
- **Bạn có Mac dùng chip Intel hoặc macOS cũ hơn.** Synergy liệt kê macOS 12 trở lên, trên chip Apple và trên Intel[^features]. Bộ cài RoamKey cần chip Apple và macOS 15 trở lên; trên Mac dùng chip Intel, RoamKey được dựng từ mã nguồn.
- **Bạn sao chép hình ảnh giữa các máy tính.** Mọi gói của Synergy đều sao chép và dán văn bản và hình ảnh[^features]. RoamKey đồng bộ văn bản thuần và tệp, không đồng bộ hình ảnh.
- **Bạn muốn dùng thử trước và chỉ trả một lần.** Giấy phép cá nhân là thanh toán một lần, với bản dùng thử miễn phí 30 ngày không cần thẻ và hoàn tiền trong 30 ngày[^purchase].
- **Bạn coi trọng lịch sử lâu dài.** Synergy được phát hành lần đầu năm 2001, và công ty tiếp quản nó năm 2008[^about].

## Khi nào RoamKey là lựa chọn tốt hơn

- **Bạn không muốn trả tiền hay chọn gói.** RoamKey miễn phí, và mọi tính năng nằm trong một bản tải duy nhất: mã hóa, đồng bộ bảng nhớ tạm, sao chép tệp và số máy tính tùy ý. Ở Synergy, gói quyết định số máy tính và, ở Synergy 1 và Synergy 3, có kèm TLS hay không[^features].
- **Bạn sao chép tệp giữa một máy Mac và một PC Windows.** RoamKey sao chép tệp và thư mục giữa macOS và Windows bằng sao chép và dán; trên Windows điều này còn mới và cần thử nghiệm thêm. Synergy 1 và Synergy 3 không liệt kê tính năng truyền tệp nào[^features]. Xem [Sao chép tệp](/docs/copying-files/).
- **Bạn không muốn tài khoản và không muốn kích hoạt.** RoamKey không có gì để đăng nhập và không có gì để kích hoạt. Giấy phép cá nhân của Synergy 1 hoặc Synergy 3 được kích hoạt khi chương trình khởi động lần đầu[^purchase]; Synergy 4 Dragon không có kích hoạt trong giai đoạn truy cập sớm[^features].
- **Công ty của bạn trả tiền cho phần mềm.** RoamKey có một giấy phép cho mọi người và không có phiên bản doanh nghiệp riêng. Với Synergy, trang mua hàng nói rằng cần giấy phép Business khi một công ty trả tiền cho Synergy, hoàn tiền cho nó, triển khai hoặc quản lý nó, và giấy phép cá nhân là phù hợp khi bạn trả bằng tiền của chính mình, kể cả khi bạn dùng Synergy cho công việc[^purchase].

RoamKey cũng có những giới hạn đáng kể ở đây. Phiên bản 0.19.0 là bản phát hành công khai đầu tiên của nó, hình ảnh và văn bản có định dạng không được đồng bộ, và trên Linux chưa có gói và chưa có sao chép tệp. Danh sách đầy đủ nằm trong [Hỗ trợ hệ điều hành](/docs/os-support/).

## Cách chuyển sang

1. Cài RoamKey trên mọi máy tính dùng chung bàn phím và chuột. Các bộ cài nằm trên [trang tải xuống](/download/); [Cài đặt](/docs/installation/) có chi tiết.
2. Mở RoamKey trên mọi máy tính và bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột. Kéo từng máy tính bạn nhận ra vào phần sắp xếp. [Bắt đầu](/docs/getting-started/) cho thấy từng bước.
3. Kéo các ô cho đến khi chúng khớp với bàn của bạn.

![RoamKey: Bấm “Đặt làm máy tính chính”, rồi kéo thẻ của hai máy tính vào phần sắp xếp; hai máy đó trở thành các ô đã kết nối](/media/setup.en.webp)

RoamKey không cần khóa cấp phép và không cần tài khoản, nên không còn gì khác phải thiết lập. Để so sánh với các chương trình khác, xem [tổng quan về các chương trình KVM phần mềm](/compare/software-kvm-overview/).

[^features]: Trang web Synergy, tính năng theo sản phẩm và gói, <https://symless.com/synergy/features>.
[^purchase]: Trang web Synergy, trang mua hàng, <https://symless.com/synergy/purchase>.
[^sdownload]: Trang web Synergy, trang tải xuống, <https://symless.com/synergy/download>.
[^sdeskflow]: Trang web Synergy, trang về Synergy và Deskflow, <https://symless.com/synergy/deskflow>.
[^about]: Trang web Synergy, trang giới thiệu, <https://symless.com/synergy/about>.
[^shome]: Trang web Synergy, trang chủ, <https://symless.com/synergy>.
[^forks]: Wiki của Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
