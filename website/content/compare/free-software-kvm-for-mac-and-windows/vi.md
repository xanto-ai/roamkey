---
title: KVM phần mềm miễn phí chạy được giữa Mac và PC Windows
description: Những chương trình miễn phí nào dùng chung một bàn phím và chuột giữa Mac và PC Windows, mỗi chương trình sao chép và mã hóa gì, và những tên nào không phù hợp; kèm nguồn.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tiêu đề của bài so sánh này bên cạnh logo RoamKey
checked: 2026-12-24
topic: t011
related: [compare/software-kvm-overview, guides/share-keyboard-and-mouse-between-mac-and-windows, compare/deskflow]
---

RoamKey, Deskflow[^dreadme] và Lan Mouse[^lmreadme] đều miễn phí, mã nguồn mở và chạy được trên cả macOS lẫn Windows. ShareMouse cũng có một phiên bản miễn phí cho cặp này, dùng cá nhân, không có bảng nhớ tạm dùng chung[^smshop]. RoamKey sao chép văn bản thuần và tệp giữa hai máy tính; bộ cài cho Mac cần chip Apple và macOS 15 trở lên. Deskflow cũng chia sẻ bảng nhớ tạm và hỗ trợ cả Mac dùng chip Intel[^dreadme]. Lan Mouse chưa chia sẻ bảng nhớ tạm[^lmreadme].

![RoamKey: Con trỏ di chuyển từ một chiếc Mac sang một máy tính Windows, văn bản được gõ ở đó bằng cùng một bàn phím, rồi con trỏ quay trở lại](/media/mac-windows.webp)

## Các chương trình miễn phí cho cặp này

Bảng chỉ xét những điều quan trọng khi có một Mac và một PC Windows trên cùng một bàn. “Chưa xác minh” nghĩa là các trang chúng tôi đọc ngày 2026-12-24 không trả lời câu hỏi đó.

| Chương trình | Miễn phí nghĩa là gì | Trên Mac | Trên PC | Sao chép và dán | Mã hóa |
| --- | --- | --- | --- | --- | --- |
| RoamKey | Tất cả, theo GPL-3.0-or-later, ở nhà và ở nơi làm việc | macOS 15 trở lên trên chip Apple; bộ cài có chữ ký và được Apple công chứng (notarize) | Windows 10 64 bit trở lên; bộ cài có chữ ký | Văn bản thuần tối đa 100 MiB mỗi lần sao chép, và tệp; không có hình ảnh | Luôn bật[^rk] |
| [Deskflow](/compare/deskflow/) | Tất cả, theo GPL-2.0 kèm ngoại lệ OpenSSL[^dreadme] | macOS 13 trở lên trên chip Apple, macOS 12 trở lên trên Intel; ứng dụng không được công chứng (notarize)[^dreadme] | Windows 10 v1809 trở lên, cộng với Visual C++ Redistributable[^dreadme] | Chia sẻ bảng nhớ tạm[^dreadme]; tệp: Chưa xác minh | TLS, bật theo mặc định[^dreadme] |
| [Lan Mouse](/compare/lan-mouse/) | Tất cả, theo GNU GPL phiên bản 3[^lmlicense] | Có gói cho Intel và ARM; ứng dụng không được công chứng (notarize)[^lmreadme]; phiên bản macOS thấp nhất: Chưa xác minh | Bộ cài, hoặc `winget install lan-mouse`[^lmreadme]; phiên bản Windows thấp nhất: Chưa xác minh | Chưa[^lmreadme] | Mọi lưu lượng, bằng DTLS[^lmreadme] |
| [ShareMouse](/compare/sharemouse/), phiên bản Free | Dùng cá nhân, 2 máy tính, mỗi máy một màn hình[^smshop] | macOS 14-15 và 26-27[^smdl] | Windows 10 và 11[^smdl] | Không có trong phiên bản Free[^smshop] | Không có trong phiên bản Free: mã hóa được bật khi đặt mật khẩu[^smnet], và chỉ các phiên bản trả phí mới có tính năng bảo vệ bằng mật khẩu[^smshop] |

Input Leap và Barrier miễn phí[^illicense][^blicense] và cũng nêu cả hai hệ điều hành[^ilreadme][^breadme], nhưng không cái nào còn được phát triển tiếp: kho mã Input Leap bị lưu trữ (archive) ngày 26 tháng 7 năm 2026[^ilreadme], và ghi chú phát hành cuối cùng của Barrier nói nó không còn được bảo trì[^b240]. Chúng tôi sẽ không bắt đầu một thiết lập mới với chúng. [Trang của chúng](/compare/input-leap-and-barrier/) nói về việc nên làm gì nếu bạn đang dùng một trong hai.

## Những tên hay gặp nhưng không phù hợp

Bạn có thể gặp bốn cái tên này trong cùng một lần tìm kiếm. Mỗi cái có công dụng riêng, nhưng không cái nào là chương trình miễn phí nối một Mac và một PC Windows với bất kỳ chuột nào bạn có.

- **Mouse Without Borders** miễn phí[^ptlicense], nhưng yêu cầu hệ thống của nó chỉ liệt kê Windows[^ptinstall]. Với hai PC Windows, nó là [một ứng viên tốt](/compare/mouse-without-borders/).
- **Universal Control** kết nối Mac và iPad[^uc]. PC Windows không tham gia được.
- **Synergy** chạy trên cả hai hệ điều hành và dùng thử miễn phí 30 ngày; sau đó là sản phẩm trả phí. Chẳng hạn Synergy 3 Lite có giá $49, trả một lần[^spurchase].
- **Logitech Flow** hoạt động giữa Windows và macOS, nhưng cần một chuột hỗ trợ Flow[^flow]. Nếu bạn đã có sẵn, hãy xem nó trước.

## Chọn cái nào cho hai máy của bạn

- **Mac chip Apple, và bạn sao chép tệp giữa hai máy:** RoamKey. Nó sao chép tệp và thư mục theo cả hai chiều bằng thao tác sao chép và dán quen thuộc. Tính năng này còn mới trên Windows và cần thử nghiệm thêm.
- **Mac Intel, hoặc macOS cũ hơn 15:** Deskflow, từ macOS 12 trên Intel và macOS 13 trên chip Apple[^dreadme]. RoamKey không có bộ cài cho các Mac này. Lan Mouse cũng có gói cho Mac Intel[^lmreadme].
- **Bạn thường xuyên sao chép các đoạn văn bản dài:** Deskflow. Giới hạn bảng nhớ tạm của nó là một tùy chọn tính bằng megabyte[^dconfig]. RoamKey nhận văn bản thuần tối đa 100 MiB mỗi lần sao chép, nhưng việc sao chép văn bản dài ở đó còn mới và chưa được kiểm tra trên Windows.
- **Chỉ con trỏ và phím là quan trọng:** Lan Mouse làm được việc đó mà không có bảng nhớ tạm[^lmreadme], phiên bản Free của ShareMouse cũng vậy, để dùng cá nhân[^smshop].
- **Máy tính làm việc:** RoamKey, Deskflow hoặc Lan Mouse. ShareMouse miễn phí không dành cho việc dùng trong công ty hay cho công việc mang lại thu nhập cho bạn[^smfreeware].

## Điều có thể trông đợi ở RoamKey

RoamKey là chương trình của chính chúng tôi. Nó là bản chỉnh sửa của Mousehop, bản thân Mousehop là một fork của lan-mouse[^rk]. Đây là các giới hạn của nó với cặp này. Hình ảnh và văn bản có định dạng không được đồng bộ. Nó không tự cập nhật: bạn tải từng phiên bản mới. Phiên bản 0.19.0 ngày 2026-12-22 là bản phát hành công khai đầu tiên của nó, nên lịch sử của nó ngắn hơn nhiều so với Deskflow, vốn có từ năm 2001[^dreadme].

Đổi lại, có rất ít thứ phải thiết lập. Bạn mở nó trên cả hai máy tính, chọn máy có bàn phím và chuột làm máy chủ (host), rồi kéo máy còn lại vào phần sắp xếp. Thông thường không phải gõ địa chỉ nào, không có tài khoản và không có gói trả phí.

![RoamKey: Bấm “Đặt làm máy tính chính”, rồi kéo thẻ của hai máy tính vào phần sắp xếp; hai máy đó trở thành các ô đã kết nối](/media/setup.en.webp)

[Dùng chung bàn phím và chuột giữa Mac và PC Windows](/guides/share-keyboard-and-mouse-between-mac-and-windows/) hướng dẫn từng bước, gồm cả các quyền mà macOS yêu cầu. Các bộ cài nằm ở [trang tải xuống](/download/).

[^rk]: README của RoamKey cho phiên bản 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>; việc mã hóa được mô tả trong hướng dẫn, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/docs/GUIDE.md#encryption>.
[^dreadme]: Kho mã Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Kho mã Deskflow, tài liệu cấu hình, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^lmreadme]: Kho mã Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Kho mã Lan Mouse, tệp giấy phép, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^smshop]: Trang web ShareMouse, trang mua hàng với bảng các phiên bản, <https://www.sharemouse.com/shop/>.
[^smdl]: Trang web ShareMouse, trang tải xuống, <https://www.sharemouse.com/download/>.
[^smnet]: Tài liệu ShareMouse, cài đặt mạng, <https://www.sharemouse.com/doc/settings/network/>.
[^smfreeware]: Trang web ShareMouse, chính sách freeware, <https://www.sharemouse.com/shop/freeware/>.
[^ilreadme]: Kho mã Input Leap, README và thông báo lưu trữ, <https://github.com/input-leap/input-leap>.
[^illicense]: Kho mã Input Leap, tệp giấy phép, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^breadme]: Kho mã Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Kho mã Barrier, tệp giấy phép, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, ghi chú phát hành của v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^ptinstall]: Microsoft Learn, cài đặt PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Kho mã PowerToys, tệp giấy phép, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^uc]: Apple Support, bài viết 102459 về Universal Control, <https://support.apple.com/en-us/102459>.
[^spurchase]: Trang web Synergy, trang mua hàng, <https://symless.com/synergy/purchase>.
[^flow]: Logitech, trang sản phẩm Flow, <https://www.logitech.com/en-us/software/flow.html>.
