---
title: "So sánh RoamKey và Universal Control của Apple"
description: "Universal Control nối một máy Mac với các máy Mac và iPad khác dùng chung một Apple Account. RoamKey nối máy Mac với máy tính Windows và Linux. So sánh có nguồn."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bản so sánh này cạnh logo RoamKey"
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/logitech-flow, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Universal Control là một thiết lập có sẵn trong macOS và iPadOS. Với nó, bàn phím, chuột hoặc bàn di chuột của một máy Mac điều khiển tối đa hai máy Mac hoặc iPad ở gần đã đăng nhập cùng một Apple Account[^uc]. RoamKey là một chương trình riêng nối các máy Mac với máy tính Windows và Linux và không cần tài khoản. Universal Control dành cho những người chỉ có máy Mac và iPad. RoamKey dành cho những bàn làm việc nơi một máy Mac đặt cạnh một PC Windows hoặc một máy tính Linux, hoặc nơi các máy Mac thuộc các tài khoản khác nhau.

![RoamKey: Con trỏ di chuyển từ một chiếc Mac sang một máy tính Windows, văn bản được gõ ở đó bằng cùng một bàn phím, rồi con trỏ quay trở lại](/media/mac-windows.webp)

## So sánh cạnh nhau

| | RoamKey | Universal Control |
| --- | --- | --- |
| Giá và giấy phép | Miễn phí. GPL-3.0-or-later. | Là một phần của hệ điều hành: nó được bật trong System Settings > Displays, và các bước thiết lập trên trang hỗ trợ không có việc cài đặt nào. Trang hỗ trợ không nhắc đến giá[^uc]. Điều khoản giấy phép: Chưa xác minh. |
| Hệ điều hành | Bộ cài cho macOS 15 trở lên trên chip Apple và cho Windows 10 trở lên bản 64-bit. Linux được dựng từ mã nguồn, cho desktop Wayland; dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. Không có phiên bản cho điện thoại hay máy tính bảng. | macOS Monterey 12.4 trở lên và iPadOS 15.4 trở lên. Máy Mac: iMac và iMac Pro từ 2017 trở lên, và iMac (Retina 5K, 27-inch, Late 2015); các máy Mac khác từ 2016 trở lên, trừ MacBook Air (13-inch, 2017). iPad: mọi iPad Pro, iPad (thế hệ thứ 6) trở lên, iPad Air (thế hệ thứ 3) trở lên, iPad mini (thế hệ thứ 5) trở lên. Trang chỉ liệt kê máy Mac và iPad, không có Windows hay Linux[^uc]. |
| Tài khoản hoặc phần cứng đặc biệt | Không tài khoản. Máy tính chính là máy tính có gắn bàn phím và chuột. Các máy tính ở cùng một mạng cục bộ, có dây hoặc Wi-Fi. Không giới hạn số máy tính. | Mọi thiết bị đăng nhập cùng một Apple Account, với xác thực hai yếu tố. Các thiết bị cách nhau trong vòng 10 mét (30 feet), với Bluetooth, Wi-Fi và Handoff được bật. iPad không được đang chia sẻ kết nối di động, và máy Mac không được đang chia sẻ kết nối internet. Một máy Mac và tối đa hai máy Mac hoặc iPad khác, tổng cộng ba thiết bị[^uc]. |
| Bảng nhớ tạm và tệp | Văn bản thuần, tối đa 4 KiB mỗi lần sao chép. Tệp và thư mục trên macOS và Windows (mới trên Windows, cần thử nghiệm thêm; chưa có trên Linux). Hình ảnh và văn bản có định dạng không được đồng bộ. | Nội dung có thể được sao chép giữa các thiết bị. Có hỗ trợ kéo và thả giữa các thiết bị, ví dụ tệp giữa các máy Mac, hoặc một tệp vào ứng dụng Files trên iPad; khi kéo không được, có thể dùng Command-C và Command-V[^uc]. Bảng nhớ tạm mang chính xác những gì, như hình ảnh và tệp: Chưa xác minh. |
| Mã hóa | Luôn bật: DTLS cho thao tác bàn phím và chuột, TLS cho tệp. | Chưa xác minh. Trang hỗ trợ không nhắc đến mã hóa[^uc]. |
| Thiết lập | Cài RoamKey trên mọi máy tính và bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột. Các máy còn lại tự được tìm thấy; bấm **Cho phép** với từng máy, rồi kéo các ô cho khớp với bàn của bạn. | Đẩy con trỏ qua cạnh màn hình để kết nối với một thiết bị ở gần; về sau nó có thể tự kết nối lại. Trong thiết lập Displays, kéo hình các thiết bị để sắp xếp; một chiếc iPad hoặc máy Mac khác có thể ở bên trái, bên phải hoặc bên dưới, và màn hình của máy Mac cũng có thể ở bên trên[^uc]. |
| Bảo trì | Phiên bản 0.19.0, phát hành ngày 2026-12-22, là bản phát hành công khai đầu tiên. RoamKey không tự cập nhật. | Một tính năng của macOS và iPadOS; trang hỗ trợ không đưa cho nó số phiên bản riêng và hiển thị ngày đăng 15 tháng 7 năm 2026[^uc]. |

## Khi nào Universal Control là lựa chọn tốt hơn

- **Bạn chỉ có máy Mac và iPad.** Universal Control là một phần của macOS và iPadOS và được bật trong cài đặt của từng thiết bị[^uc].
- **Một trong các thiết bị là iPad.** Universal Control hỗ trợ iPad[^uc]. RoamKey là phần mềm cho máy tính để bàn và không có phiên bản cho máy tính bảng hay điện thoại.
- **Bạn kéo tệp và ảnh giữa các thiết bị.** Universal Control hỗ trợ kéo và thả giữa các thiết bị bằng chuột hoặc bàn di chuột, ví dụ một tệp vào ứng dụng Files trên iPad[^uc]. RoamKey chỉ kéo tệp giữa các máy tính chạy macOS hoặc Windows, và không kéo từ một máy tính được điều khiển sang máy khác.
- **Máy Mac của bạn cũ hơn.** Universal Control hoạt động từ macOS Monterey 12.4 trên các máy Mac mà Apple liệt kê[^uc]. Bộ cài RoamKey cần chip Apple và macOS 15 trở lên.
- **Bạn muốn dùng bất kỳ bàn phím nào.** Sau khi các thiết bị đã kết nối, bàn phím, chuột hoặc bàn di chuột của bất kỳ thiết bị nào đều dùng được trên tất cả[^uc]. Trong RoamKey chỉ bàn phím và chuột của máy tính chính chuyển sang các máy tính khác.
- **Bạn có ba thiết bị trở xuống.** Universal Control bao gồm một máy Mac và tối đa hai thiết bị nữa[^uc].

## Khi nào RoamKey là lựa chọn tốt hơn

- **Có một PC Windows hoặc một máy tính Linux trên bàn.** RoamKey có bộ cài cho macOS và Windows và được dựng từ mã nguồn trên Linux, nên một bàn phím và chuột dùng được trên các hệ điều hành này. Hướng dẫn [Dùng chung bàn phím và chuột giữa Mac và Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) cho thấy cách thiết lập.
- **Các máy Mac của bạn đăng nhập bằng các tài khoản khác nhau.** Chẳng hạn một máy Mac của công ty và một máy Mac của riêng bạn. RoamKey không có tài khoản: các máy tính chỉ cần ở cùng một mạng cục bộ.
- **Bạn có hơn ba máy tính.** RoamKey không giới hạn số máy tính. Bạn đặt chúng lên một khung sắp xếp, ở phía nào cũng được, và con trỏ có thể đi qua nhiều máy liên tiếp.
- **Bạn không muốn phụ thuộc vào Bluetooth.** Universal Control cần Bluetooth, Wi-Fi và Handoff được bật, với các thiết bị cách nhau trong vòng 10 mét[^uc]. RoamKey hoạt động trên mọi mạng cục bộ, có dây hay Wi-Fi.
- **Bạn dùng bàn phím Mac với Windows.** Khi **Dùng Command làm Control** được bật cho một máy tính Windows hoặc Linux, Command+C, V, A và Z đến đó thành Ctrl+C, V, A và Z.

![RoamKey: Cửa sổ của máy tính chính với một chiếc Mac ở giữa và bốn máy tính đã kết nối xung quanh: hai máy chạy Windows, một máy chạy Linux và một chiếc Mac nữa](/media/window-cross.en.webp)

RoamKey có giới hạn riêng: văn bản bảng nhớ tạm dừng ở 4 KiB mỗi lần sao chép, hình ảnh không được đồng bộ, và ứng dụng phải được cài trên mọi máy tính.

## Cách chuyển sang

Universal Control là một thiết lập hệ thống, nằm trong System Settings > Displays[^uc].

1. Cài RoamKey trên mọi máy tính từ [trang tải xuống](/download/). Trên mỗi máy Mac, macOS yêu cầu bạn cho phép Trợ năng và Giám sát đầu vào ở lần khởi động đầu, và cửa sổ **Thiết lập RoamKey** hướng dẫn bạn qua việc đó.
2. Bấm **Đặt làm máy tính chính** trên máy tính có bàn phím và chuột.
3. Bấm **Cho phép** với từng máy tính bạn nhận ra, rồi kéo các ô cho khớp với bàn của bạn.

[Bắt đầu](/docs/getting-started/) có chi tiết, và [Hỗ trợ hệ điều hành](/docs/os-support/) liệt kê cái gì chạy trên từng hệ điều hành. Các chương trình khác nằm trong [tổng quan](/compare/software-kvm-overview/).

[^uc]: Apple Support, bài viết 102459 về Universal Control, <https://support.apple.com/en-us/102459>.
