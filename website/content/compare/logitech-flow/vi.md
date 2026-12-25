---
title: "So sánh RoamKey và Logitech Flow"
description: "Logitech Flow hoạt động với chuột Logitech tương thích Flow trên Windows và macOS. So sánh với RoamKey, vốn chia sẻ bàn phím và chuột của một máy tính."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bản so sánh này cạnh logo RoamKey"
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/apple-universal-control, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Logitech Flow là một tính năng của ứng dụng Logi Options+. Nó chuyển một chuột Logitech được Flow hỗ trợ, và cùng với nó là một bàn phím Logitech được Flow hỗ trợ, giữa các máy tính chạy Windows hoặc macOS[^flow]. RoamKey là chương trình miễn phí chia sẻ bàn phím và chuột gắn vào một máy tính, tức máy tính chính, và cũng chạy trên Linux. Logitech Flow dành cho những người đã có các thiết bị Logitech tương thích và có hai hoặc ba máy tính[^lplus]. RoamKey dành cho những người không có thiết bị được Flow hỗ trợ, có một máy tính Linux, hoặc có nhiều máy tính hơn.

![RoamKey: Một chuột thông thường, một chuột dọc và một bàn di chuột lần lượt được dùng, và với mỗi thiết bị, con trỏ đều băng sang máy tính kia](/media/any-mouse.webp)

## So sánh cạnh nhau

| | RoamKey | Logitech Flow |
| --- | --- | --- |
| Giá và giấy phép | Miễn phí. GPL-3.0-or-later. | Giá: Chưa xác minh. Trang sản phẩm cung cấp bản tải xuống và không nêu giá. Cần một chuột Logitech tương thích Flow[^flow]. Điều khoản giấy phép: Chưa xác minh. |
| Hệ điều hành | Bộ cài cho macOS 15 trở lên trên chip Apple và cho Windows 10 trở lên bản 64-bit. Linux được dựng từ mã nguồn, cho desktop Wayland; dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. | Trang Flow liệt kê Windows 10 trở lên và macOS 14 trở lên[^flow]. Logi Options+ không có bản dựng cho Linux: "There is currently no native Linux build."[^lplus] |
| Tài khoản hoặc phần cứng đặc biệt | Không tài khoản. RoamKey chia sẻ bàn phím và chuột gắn vào máy tính chính. Không giới hạn số máy tính. | Một chuột Logitech được Flow hỗ trợ, ghép đôi với từng máy tính trên một kênh riêng; để bàn phím đi theo, cần một bàn phím Logitech được Flow hỗ trợ; Logi Options+ trên mọi máy tính, tất cả ở cùng một mạng[^flow]. Tối đa ba máy tính[^lplus]: hai hoặc ba, tùy chuột hỗ trợ bao nhiêu thiết bị Easy-Switch[^lold], và trang sản phẩm nói về hai[^flow]. Việc đăng nhập bằng Logi ID được khuyến nghị để sao lưu cài đặt, và bộ cài ngoại tuyến không chứa Flow, thứ mà Logitech xếp vào các tính năng phụ thuộc vào đám mây[^lplus]. Flow có yêu cầu đăng nhập hay không: Chưa xác minh. |
| Bảng nhớ tạm và tệp | Văn bản thuần, tối đa 100 MiB mỗi lần sao chép. Tệp và thư mục trên macOS và Windows (mới trên Windows, cần thử nghiệm thêm; chưa có trên Linux). Hình ảnh và văn bản có định dạng không được đồng bộ. | Văn bản, hình ảnh và tệp có thể được chuyển giữa các máy tính bằng sao chép và dán[^flow]. Kéo tệp từ máy tính này sang máy tính khác không được hỗ trợ, theo một bài viết về phần mềm Logitech Options trước đó được sửa lần cuối vào tháng 10 năm 2022[^lold]. Điều này có còn đúng với Logi Options+ hay không: Chưa xác minh. |
| Mã hóa | Luôn bật: DTLS cho thao tác bàn phím và chuột, TLS cho tệp. | Bài viết về phần mềm Logitech Options trước đó nói rằng các máy tính lập một mạng ngang hàng bảo mật trên cổng TCP 59866 và mọi lưu lượng gửi qua đó đều được mã hóa[^lold]. Nhận định này có áp dụng cho Logi Options+ hay không: Chưa xác minh. |
| Thiết lập | Mở RoamKey trên mọi máy tính và bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột. Các máy còn lại tự được tìm thấy; hãy kéo từng máy vào phần sắp xếp, đúng vị trí của nó trên bàn của bạn. | Theo bài viết về phần mềm Logitech Options trước đó: các máy tính được ghép đôi với cùng một chuột được tìm thấy tự động, một dịch vụ đám mây của Logitech giúp tìm các máy tính phía sau bộ định tuyến hoặc tường lửa, kết nối đầu tiên cần truy cập internet, và các máy tính được kéo vào vị trí trong giao diện[^lold]. Bài viết về Logi Options+ yêu cầu cùng chính xác một mạng con Wi-Fi hoặc có dây, và nói rằng Flow tạm dừng khi một máy tính ngủ hoặc hiện màn hình khóa[^lplus]. |
| Bảo trì | Phiên bản 0.19.2, phát hành ngày 2026-12-25. Bản phát hành công khai đầu tiên là 0.19.0, ngày 2026-12-22. | Bài viết hỗ trợ về Logi Options+ được sửa lần cuối vào 2026-11-26[^lplusapi]. Phiên bản hiện tại và ngày phát hành của Logi Options+: Chưa xác minh. |

## Khi nào Logitech Flow là lựa chọn tốt hơn

- **Bạn đã dùng các thiết bị Logitech tương thích Flow.** Với một chuột được Flow hỗ trợ, chẳng hạn các chuột MX mà trang sản phẩm giới thiệu, Logitech Flow được thiết lập trong ba bước: cài Logi Options+ trên từng máy tính, ghép đôi chuột với từng máy, và kết nối chúng vào cùng một mạng[^flow].
- **Bạn sao chép hình ảnh giữa các máy tính.** Logitech Flow chuyển văn bản, hình ảnh và tệp bằng sao chép và dán[^flow]. RoamKey đồng bộ văn bản thuần và tệp, không đồng bộ hình ảnh.
- **Các máy tính của bạn chỉ chạy Windows và macOS, và có hai hoặc ba máy.** Logitech mô tả Flow là điều khiển tối đa ba máy tính Windows và macOS trong cùng một mạng cục bộ[^lplus].
- **Máy Mac của bạn chạy macOS 14.** Trang Logitech Flow liệt kê macOS 14 trở lên[^flow]. Bộ cài RoamKey cần macOS 15 trở lên trên chip Apple.

## Khi nào RoamKey là lựa chọn tốt hơn

- **Bạn không có thiết bị được Flow hỗ trợ.** RoamKey chia sẻ bàn phím và chuột gắn vào máy tính chính, và chúng vẫn được nối với một máy tính đó.
- **Có một máy tính Linux trên bàn.** RoamKey được dựng từ mã nguồn trên Linux và hỗ trợ các desktop Wayland. Logi Options+ không có bản dựng cho Linux[^lplus].
- **Bạn có hơn ba máy tính.** RoamKey không giới hạn số máy tính. Bạn đặt chúng lên một khung sắp xếp, ở phía nào cũng được, và con trỏ có thể đi qua nhiều máy liên tiếp.
- **Bạn muốn mọi thứ ở lại trong mạng cục bộ.** RoamKey không có tài khoản và chỉ hoạt động trong mạng cục bộ, không có máy chủ ở giữa.
- **Bạn muốn đọc mã nguồn.** RoamKey là phần mềm tự do theo giấy phép GPL-3.0-or-later, và mã của nó là công khai.

RoamKey có giới hạn riêng: hình ảnh và văn bản có định dạng không được đồng bộ, và việc sao chép tệp đến và đi từ Windows còn mới.

## Cách chuyển sang

Với RoamKey, bàn phím và chuột vẫn nối với một máy tính, tức máy tính chính, và RoamKey mang thao tác nhập của chúng tới các máy khác qua mạng cục bộ.

1. Cài RoamKey trên mọi máy tính từ [trang tải xuống](/download/).
2. Để bàn phím và chuột nối với máy tính bạn ngồi nhiều nhất. Bấm **Đặt làm máy tính chính** ở đó.
3. Kéo từng máy tính còn lại vào phần sắp xếp, đúng vị trí của nó trên bàn của bạn.

![Cửa sổ RoamKey khi chưa kết nối gì: tên và địa chỉ của máy tính này, cùng nút “Đặt làm máy tính chính”](/media/window-home.en.webp)

[Bắt đầu](/docs/getting-started/) mô tả từng bước, và [Đổi máy tính chính](/docs/changing-the-host/) cho thấy cách một máy tính khác tiếp quản vai trò. Các chương trình khác nằm trong [tổng quan](/compare/software-kvm-overview/).

[^flow]: Logitech, trang sản phẩm Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, bài viết về Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, bài viết "Logitech Flow" về phần mềm Logitech Options trước đó, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>; ngày sửa lần cuối của nó nằm trong giao diện trung tâm trợ giúp, <https://support.logi.com/api/v2/help_center/en-us/articles/360023188134.json>.
[^lplusapi]: Logitech Support, chính bài viết về Logi Options+ đó qua giao diện trung tâm trợ giúp, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
