---
title: "So sánh RoamKey và ShareMouse"
description: "ShareMouse là phần mềm thương mại cho Windows và macOS, có bản miễn phí cho dùng cá nhân. Các phiên bản của nó so với RoamKey ra sao, có nguồn."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bản so sánh này cạnh logo RoamKey"
checked: 2026-12-24
related: [compare/software-kvm-overview, compare/synergy, docs/clipboard-sync]
---

ShareMouse là phần mềm thương mại cho Windows và macOS, có các phiên bản Free, Standard và Professional[^shop][^dl]. RoamKey là phần mềm miễn phí, mã nguồn mở cho macOS, Windows và Linux, chỉ có một phiên bản. ShareMouse dành cho những người dùng Windows và macOS muốn bảng nhớ tạm phong phú hơn, các tính năng về màn hình và một cách thiết lập không có máy tính chính, và chấp nhận một phiên bản trả phí cho những thứ đó. RoamKey dành cho những người muốn một chương trình miễn phí với mã hóa luôn bật, cả ở nơi làm việc và trên Linux.

![RoamKey: Ba máy tính với ba bàn phím và ba chuột; hai trong số các bộ rời khỏi bàn, và một bộ là đủ cho cả ba máy](/media/one-desk.webp)

## So sánh cạnh nhau

| | RoamKey | ShareMouse |
| --- | --- | --- |
| Giá và giấy phép | Miễn phí. GPL-3.0-or-later. Không có gói trả phí và không giới hạn số máy tính. | Phần mềm thương mại với ba phiên bản: Free, Standard và Professional. Các phiên bản trả phí là thanh toán một lần cho một giấy phép có giá trị trọn đời và gồm 12 tháng bảo trì; không có chính sách hoàn tiền[^shop]. Giá của Standard và Professional: Chưa xác minh. Phiên bản Free dành cho dùng cá nhân[^home]. Số máy tính: Free 2, Standard 2, Professional tối đa 9[^shop]. Bản tải xuống cho dùng thử mọi tính năng trong 30 phút, và thêm 30 phút nữa sau khi khởi động lại[^dl]. |
| Hệ điều hành | Bộ cài cho macOS 15 trở lên trên chip Apple và cho Windows 10 trở lên bản 64-bit. Linux được dựng từ mã nguồn, cho desktop Wayland; dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. | "ShareMouse works with any mix of Microsoft Windows 10/11 and/or Apple macOS 14-15, 26-27"[^dl]. Không tương thích với Linux, hiện chưa có kế hoạch; không có iPhone, iPad hay Android[^faq]. |
| Tài khoản hoặc phần cứng đặc biệt | Không tài khoản và không khóa cấp phép. Máy tính chính là máy tính có gắn bàn phím và chuột. | Có cần tài khoản hay không: Chưa xác minh; các trang chúng tôi đã đọc không nhắc đến. Các phiên bản trả phí cần kết nối internet trong thời gian ngắn khi kích hoạt giấy phép. ShareMouse dành cho mạng cục bộ và không dùng được qua internet[^faq]. |
| Bảng nhớ tạm và tệp | Văn bản thuần, tối đa 100 MiB mỗi lần sao chép. Tệp và thư mục trên macOS và Windows (mới trên Windows, cần thử nghiệm thêm; chưa có trên Linux). Hình ảnh và văn bản có định dạng không được đồng bộ. | Ở các phiên bản trả phí, bảng nhớ tạm mang "formatted text, bitmaps, files and folders containing multiple files"[^features]. Tệp và thư mục có thể được kéo và thả[^drag], cả giữa Mac và Windows[^shop]. Bảng nhớ tạm được chuyển khi bạn nhấn một phím tắt dán riêng trên máy tính đích, không phải vào lúc sao chép[^clip]. Phiên bản Free không có chia sẻ bảng nhớ tạm và không có kéo và thả tệp[^shop]. |
| Mã hóa | Luôn bật: DTLS cho thao tác bàn phím và chuột, TLS cho tệp. | Mã hóa đi kèm với tính năng bảo vệ bằng mật khẩu tùy chọn[^features]. Đặt mật khẩu sẽ bật mã hóa AES 128 (chế độ CBC) cho dữ liệu mạng: thao tác bàn phím, tọa độ chuột, việc chuyển bảng nhớ tạm và truyền tệp[^net]. Bảo vệ bằng mật khẩu chỉ có ở Standard và Professional[^shop]. |
| Thiết lập | Mở RoamKey trên mọi máy tính và bấm **Đặt làm máy tính chính** trên máy có bàn phím và chuột. Các máy còn lại tự được tìm thấy; hãy kéo từng máy vào phần sắp xếp, đúng vị trí của nó trên bàn của bạn. | Theo mặc định, ShareMouse tự thêm mọi bản cài ShareMouse khác trong mạng cục bộ vào thiết lập[^net]. Nó tự mô tả là "Zero configuration" và tự tính vị trí các màn hình. Không có máy tính chính cố định: máy tính nào cũng điều khiển được các máy khác[^features]. Sắp xếp các màn hình bằng tay: Chưa xác minh. |
| Bảo trì | Phiên bản 0.19.2, phát hành ngày 2026-12-25. Bản phát hành công khai đầu tiên là 0.19.0, ngày 2026-12-22. RoamKey không tự cập nhật. | Trang tải xuống hiển thị phiên bản 7.0.33 cho Windows và cho Mac, cả hai phát hành ngày 12/15/2026[^dl]. |

## Khi nào ShareMouse là lựa chọn tốt hơn

- **Bạn muốn văn bản có định dạng, hình ảnh và thư mục trong bảng nhớ tạm.** Các phiên bản trả phí của ShareMouse mang văn bản có định dạng, bitmap, tệp và thư mục[^features]. RoamKey đồng bộ văn bản thuần và tệp, không đồng bộ hình ảnh hay văn bản có định dạng.
- **Bạn muốn điều khiển từ bất kỳ bàn phím nào.** ShareMouse không có máy tính chính cố định, nên máy tính nào cũng điều khiển được các máy khác[^features]. Trong RoamKey chỉ bàn phím và chuột của máy tính chính chuyển sang các máy tính khác; một máy tính khác tiếp quản bằng **Tiếp quản làm máy tính chính**.
- **Bạn muốn nó tự thiết lập.** ShareMouse tự thêm các bản cài khác trong mạng cục bộ[^net] và tự tính vị trí các màn hình[^features].
- **Bạn cần các tính năng về màn hình của nó.** Bảng so sánh các phiên bản liệt kê việc dùng chung một màn hình giữa nhiều máy tính, khóa các máy tính và bật trình bảo vệ màn hình của chúng cùng lúc, và gửi CTRL-ALT-DEL tới một máy tính Windows từ xa, ở phiên bản Professional[^shop].
- **Máy Mac của bạn chạy macOS 14.** ShareMouse liệt kê macOS 14-15 và 26-27[^dl]. Bộ cài RoamKey cần macOS 15 trở lên trên chip Apple.
- **Bạn muốn một phiên bản di động (portable).** Trang tải xuống của ShareMouse có Portable Edition cho Windows và cho Mac[^dl].

## Khi nào RoamKey là lựa chọn tốt hơn

- **Bạn dùng nó ở nơi làm việc.** RoamKey có một giấy phép cho mọi người. Phiên bản Free của ShareMouse dành cho người dùng cá nhân[^home]; cần một phiên bản trả phí khi có hơn hai màn hình tổng cộng, trong một công ty hoặc tổ chức, khi dùng một tính năng trả phí, hoặc khi bạn kiếm thu nhập từ công việc[^freeware].
- **Bạn muốn mã hóa trong mọi trường hợp.** RoamKey luôn mã hóa thao tác bàn phím và chuột bằng DTLS và tệp bằng TLS. Ở ShareMouse, mã hóa bắt đầu khi đặt mật khẩu[^net], và bảo vệ bằng mật khẩu thuộc về các phiên bản trả phí[^shop].
- **Có một máy tính Linux trên bàn.** RoamKey được dựng từ mã nguồn trên Linux và hỗ trợ các desktop Wayland. ShareMouse không tương thích với Linux[^faq].
- **Bạn có nhiều máy tính.** RoamKey không giới hạn số máy tính. ShareMouse Professional cho phép tối đa 9, và hai phiên bản còn lại 2[^shop].
- **Bạn muốn đọc mã nguồn.** RoamKey là phần mềm tự do theo giấy phép GPL-3.0-or-later, và mã của nó là công khai.

RoamKey có giới hạn riêng: hình ảnh và văn bản có định dạng không được đồng bộ, và việc sao chép tệp đến và đi từ Windows còn mới.

## Cách chuyển sang

RoamKey có một máy tính chính, nên hãy quyết định trước máy tính nào có bàn phím và chuột.

1. Cài RoamKey trên mọi máy tính từ [trang tải xuống](/download/).
2. Bấm **Đặt làm máy tính chính** trên máy tính có bàn phím và chuột.
3. Kéo thẻ của từng máy tính bạn nhận ra vào phần sắp xếp. Một máy tính mới không nhận được gì trước khi bạn làm vậy.
4. Kéo các ô cho đến khi chúng khớp với bàn của bạn.

Để làm việc từ một bàn phím khác về sau, hãy bấm **Tiếp quản làm máy tính chính** ở đó; phần sắp xếp được giữ nguyên. Xem [Đổi máy tính chính](/docs/changing-the-host/) và [Đồng bộ bảng nhớ tạm](/docs/clipboard-sync/). Các chương trình khác nằm trong [tổng quan](/compare/software-kvm-overview/).

![RoamKey: Cửa sổ của một máy tính được điều khiển: đã kết nối với máy tính chính, có các nút “Ngắt kết nối” và “Tiếp quản làm máy tính chính”](/media/window-member.en.webp)

[^home]: Trang web ShareMouse, trang chủ, <https://www.sharemouse.com/>.
[^shop]: Trang web ShareMouse, trang mua hàng với bảng các phiên bản, <https://www.sharemouse.com/shop/>.
[^freeware]: Trang web ShareMouse, điều khoản của phiên bản Free, <https://www.sharemouse.com/shop/freeware/>.
[^dl]: Trang web ShareMouse, trang tải xuống, <https://www.sharemouse.com/download/>.
[^faq]: Trang web ShareMouse, câu hỏi thường gặp, <https://www.sharemouse.com/faq/>.
[^features]: Trang web ShareMouse, tính năng, <https://www.sharemouse.com/features/>.
[^clip]: Trang web ShareMouse, chia sẻ bảng nhớ tạm, <https://www.sharemouse.com/features/clipboard-sharing/>.
[^drag]: Tài liệu ShareMouse, kéo và thả, <https://www.sharemouse.com/doc/drag-drop/>.
[^net]: Tài liệu ShareMouse, cài đặt mạng, <https://www.sharemouse.com/doc/settings/network/>.
