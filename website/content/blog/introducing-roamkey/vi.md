---
title: "Giới thiệu RoamKey: một bàn phím và chuột cho mọi máy tính của bạn"
description: "RoamKey làm gì, xuất phát từ đâu, hiện có gì và còn thiếu gì. Bản phát hành công khai đầu tiên, 0.19.0, ra mắt vào tháng 12 năm 2026."
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: "Tiêu đề của bài viết này cạnh logo RoamKey"
topic: t007
related: [changelog/0-19-2, docs/getting-started, compare/software-kvm-overview]
---

RoamKey 0.19.0 được phát hành ngày 22 tháng 12 năm 2026. Đây là bản phát hành công khai đầu tiên. Bài viết này nói RoamKey là gì, xuất phát từ đâu, có gì và còn thiếu gì. Các danh sách luôn được cập nhật: chúng mô tả RoamKey như hiện nay, không chỉ bản phát hành đầu tiên.

## RoamKey là gì

RoamKey là một KVM phần mềm. Nó chia sẻ một bàn phím và chuột giữa các máy tính trên bàn của bạn qua mạng cục bộ. Bạn đẩy con trỏ qua cạnh một màn hình, và nó tiếp tục trên máy tính kế bên. Bàn phím đi theo, văn bản bảng nhớ tạm và tệp cũng vậy.

Nó dành cho những người làm việc tại một bàn với hai máy tính trở lên, chẳng hạn một máy Mac và một PC Windows. Nếu thuật ngữ này còn mới với bạn, hãy đọc [KVM phần mềm là gì?](/guides/what-is-a-software-kvm/).

![Con trỏ rời khỏi chiếc Mac ở giữa, vào máy tính Windows bên phải, nơi văn bản được gõ, rồi đi tiếp sang chiếc MacBook bên trái, tất cả chỉ với một bàn phím và một chuột](/media/hero.en.webp)

## Miễn phí, và đầy đủ

RoamKey là phần mềm tự do theo Giấy phép Công cộng GNU, phiên bản 3 trở lên (GPL-3.0-or-later). Chỉ có một phiên bản. Không có gói trả phí, không giới hạn số máy tính, không tài khoản và không khóa cấp phép. Mã hóa, đồng bộ bảng nhớ tạm và sao chép tệp đều nằm trong đó.

## Nó xuất phát từ đâu

RoamKey là một bản chỉnh sửa của [Mousehop](https://github.com/jondkinney/mousehop) của Jon Kinney và các cộng tác viên, vốn là một nhánh phát triển của [lan-mouse](https://github.com/feschber/lan-mouse) của Ferdinand Schober và các cộng tác viên. RoamKey tồn tại nhờ công việc của họ. Nó được chỉnh sửa từ tháng 12 năm 2026, và lịch sử commit giữ nguyên mọi commit và tác giả gốc. RoamKey không liên kết với hay được xác nhận bởi cả hai dự án, và nó không kết nối được với chúng.

Nếu trước đây bạn đã dùng Mousehop, RoamKey sao chép cài đặt và chứng chỉ của nó vào lần khởi động đầu tiên, nên các kết nối của bạn vẫn hoạt động.

## RoamKey có gì

- **Thiết lập không cần địa chỉ.** Hãy bấm **Đặt làm máy tính chính** trên máy tính có bàn phím và chuột. Nó tìm các máy còn lại trong mạng cục bộ, và bạn kéo từng máy mà bạn nhận ra vào phần sắp xếp. Xem [Bắt đầu](/docs/getting-started/).
- **Bố cục như bàn của bạn.** Mỗi máy tính là một ô trên khung sắp xếp. Kéo các ô sang bất kỳ phía nào hoặc vào giữa hai ô khác; con trỏ có thể đi qua nhiều máy tính liên tiếp. Mỗi ô hiện hình nền thật của máy tính của nó.
- **Một máy tính chính có thể đổi.** Bấm **Tiếp quản làm máy tính chính** trên máy tính khác, và nó tiếp quản với cùng bố cục.
- **Văn bản bảng nhớ tạm.** Sao chép trên một máy tính và dán trên máy khác, dưới dạng văn bản thuần tối đa 100 MiB mỗi lần sao chép. Việc sao chép văn bản dài còn mới và đến nay chỉ được kiểm tra trên macOS.
- **Tệp trên macOS và Windows.** Sao chép tệp hoặc thư mục, chuyển sang rồi dán. Chúng được gửi khi bạn dán. Máy Mac nhận chúng ở chế độ nền, và một cửa sổ nhỏ cho biết đã nhận tới đâu.
- **Mã hóa.** Thao tác bàn phím và chuột đi qua DTLS và tệp qua TLS. Xem [Mã hóa theo mặc định](/blog/encryption-by-default/).
- **18 ngôn ngữ.** Toàn bộ giao diện. Xem [RoamKey bằng 18 ngôn ngữ](/blog/eighteen-languages/).
- **Bộ cài có chữ ký.** Cho macOS chip Apple, macOS 15 trở lên, và cho Windows 10 trở lên bản 64-bit. Ứng dụng macOS được Apple công chứng (notarize). Trên Linux, RoamKey được dựng từ mã nguồn.

![Bấm “Đặt làm máy tính chính”, rồi kéo thẻ của hai máy tính vào phần sắp xếp; hai máy đó trở thành các ô đã kết nối](/media/setup.en.webp)

Những gì thay đổi kể từ bản phát hành đầu tiên nằm trên [các trang nhật ký thay đổi](/changelog/).

## Còn thiếu gì

- **Gói cho Linux.** Chưa có gói cho Linux và chưa có bộ cài cho Mac dùng chip Intel. Cả hai được dựng từ mã nguồn.
- **Tệp trên Linux.** Linux chưa hỗ trợ sao chép và kéo tệp, và việc sao chép tệp đến và đi từ Windows còn mới và cần được thử nghiệm thêm.
- **Máy tính chính Linux dưới X11.** Dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. Việc sắp xếp nhiều máy tính chưa được kiểm tra trên Linux.
- **Nhiều hơn văn bản thuần trong bảng nhớ tạm.** Hình ảnh và văn bản có định dạng không được đồng bộ.
- **Cập nhật tự động.** RoamKey không tự cập nhật. Các phiên bản mới được cài bằng tay.
- **Điện thoại và máy tính bảng.** Không có phiên bản cho điện thoại hay máy tính bảng.
- **Dùng ngoài mạng cục bộ.** RoamKey chỉ hoạt động trong mạng cục bộ.

Một vấn đề đã biết: trên Windows, lệnh gửi bằng `roamkey cli` có thể bị mất.

## Hãy thử

[Tải RoamKey](/download/), cài nó trên hai máy tính và đẩy con trỏ qua. Chỉ dùng nó trên mạng mà bạn tin tưởng, và chỉ thêm những máy tính bạn nhận ra. Nếu có gì không hoạt động, hãy [mở một issue trên GitHub](https://github.com/xanto-ai/roamkey/issues). Các báo cáo từ desktop Windows và Linux hiện giúp ích nhất.
