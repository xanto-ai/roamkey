---
title: "So sánh các chương trình KVM phần mềm: RoamKey và chín chương trình khác"
description: "Một bảng cho RoamKey, Synergy, Deskflow, Input Leap, Barrier, Lan Mouse, Mouse Without Borders, Logitech Flow, Universal Control và ShareMouse."
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: "Tiêu đề của bản tổng quan này cạnh logo RoamKey"
checked: 2026-12-24
related: [guides/what-is-a-software-kvm, compare/synergy, compare/deskflow]
---

Trang này nói về mười cách để một bàn phím và chuột dùng được trên nhiều máy tính. Chúng khác nhau ở hệ điều hành chúng chạy, giá, và cách thiết lập. Bảng đặt chúng cạnh nhau, và phần sau đó cho biết cái nào hợp với bàn làm việc nào. Mọi nhận định về một chương trình không phải RoamKey đều có nguồn trong chú thích, được đọc ngày 2026-12-24. Khi một trang của nhà cung cấp không trả lời một câu hỏi, bảng ghi "Chưa xác minh".

![RoamKey: Ba máy tính với ba bàn phím và ba chuột; hai trong số các bộ rời khỏi bàn, và một bộ là đủ cho cả ba máy](/media/one-desk.webp)

## Tất cả chương trình trong một bảng

Mỗi tên dẫn tới một trang có bản so sánh đầy đủ.

| Chương trình | Giá và giấy phép | Hệ điều hành | Tài khoản hoặc phần cứng đặc biệt | Bảng nhớ tạm và tệp | Mã hóa | Thiết lập | Bảo trì |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RoamKey | Miễn phí; GPL-3.0-or-later | macOS, Windows, Linux (Wayland; dưới X11 chỉ được điều khiển) | Không tài khoản | Văn bản tối đa 100 MiB mỗi lần sao chép; tệp trên macOS và Windows; không có hình ảnh | Luôn bật | Tự tìm thấy, rồi kéo vào vị trí | 0.19.2, 2026-12-25[^rk] |
| [Synergy](/compare/synergy/) | Trả phí, theo sản phẩm và gói; Synergy 3 từ $49 đến $69, trả một lần, bằng đô la Mỹ như hiển thị ngày 2026-12-24; ngày 2026-12-25, một số khách truy cập cũng được mời mua gói thuê bao $5 mỗi tháng[^spurchase] | Windows, macOS, Linux[^sfeatures] | Giấy phép cá nhân được kích hoạt khi chương trình khởi động lần đầu[^spurchase]; Synergy 4 Dragon không có kích hoạt trong giai đoạn truy cập sớm[^sfeatures] | Văn bản và hình ảnh; truyền tệp chỉ có ở Synergy 4 Dragon Plus và Max[^sfeatures] | TLS tùy gói; không có ở Synergy 1 Basic và Synergy 3 Lite[^sfeatures] | Tự tìm ở Synergy 3 và Synergy 4 Dragon; địa chỉ IP ở Synergy 1[^sfeatures] | Synergy 1 v1.22.5, Synergy 3 v3.9.1, Synergy 4 Dragon Beta v4.2.0[^sdownload] |
| [Deskflow](/compare/deskflow/) | Miễn phí; GPL-2.0 kèm ngoại lệ OpenSSL[^dreadme] | Windows, macOS, Linux, FreeBSD[^dreadme] | Chưa xác minh | Chia sẻ bảng nhớ tạm[^dreadme]; tệp: Chưa xác minh | TLS, bật theo mặc định[^dreadme] | Địa chỉ của máy chủ được nhập trên máy khách[^dconfig]; không có tự tìm[^dforks] | v1.27.0, 2026-10-01[^dlatest] |
| [Input Leap](/compare/input-leap-and-barrier/) | Miễn phí; GNU GPL phiên bản 2 kèm một ngoại lệ OpenSSL[^illicense] | Windows 10 và 11, macOS 10.12 trở lên, Linux, FreeBSD, OpenBSD[^ilreadme] | Chưa xác minh | Chia sẻ bảng nhớ tạm, không có trên Linux với Wayland[^ilreadme] | Chưa xác minh | Màn hình được kéo vào một lưới; địa chỉ của máy chủ trên máy khách[^ilreadme] | Kho mã bị lưu trữ (archive) ngày 26 tháng 7 năm 2026[^ilreadme]; v3.0.3, 2025-06-13[^illatest] |
| [Barrier](/compare/input-leap-and-barrier/) | Miễn phí; GNU GPL phiên bản 2 kèm một ngoại lệ OpenSSL[^blicense] | Windows 7, 8, 8.1, 10 và 11, macOS, Linux, FreeBSD, OpenBSD; không có Wayland[^breadme] | Chưa xác minh | Chia sẻ bảng nhớ tạm[^breadme] | Mặc định trên dòng lệnh từ v2.4.0[^b240] | Màn hình được kéo vào một lưới; địa chỉ của máy chủ trên máy khách[^breadme] | Không còn được bảo trì, theo ghi chú của v2.4.0[^b240]; v2.4.0, 2021-11-01[^blatest] |
| [Lan Mouse](/compare/lan-mouse/) | Miễn phí; GNU GPL phiên bản 3[^lmlicense] | Linux (GNOME, KDE Plasma, các compositor dựa trên wlroots), Windows, macOS; X11 chỉ ở phía nhận[^lmreadme] | Tài khoản: Chưa xác minh | Chưa hỗ trợ bảng nhớ tạm[^lmreadme] | Mọi lưu lượng, bằng DTLS[^lmreadme] | Nhập tên máy, cấp quyền cho dấu vân tay[^lmreadme] | v0.12.0, 2026-12-24[^lmlatest] |
| [Mouse Without Borders](/compare/mouse-without-borders/) | Miễn phí, là một phần của Microsoft PowerToys[^pt]; giấy phép MIT[^ptlicense] | Windows 11, hoặc Windows 10 phiên bản 2004 trở lên; các yêu cầu chỉ liệt kê Windows[^ptinstall] | Tài khoản: Chưa xác minh; tối đa 4 máy tính[^mwb] | Bảng nhớ tạm; mỗi lần một tệp, tối đa 100 MB[^mwb] | Chưa xác minh | Tên máy tính và khóa bảo mật được nhập bằng tay[^mwb] | PowerToys v0.103.3551, 2026-12-22[^ptlatest] |
| [Logitech Flow](/compare/logitech-flow/) | Giá: Chưa xác minh; cần một chuột Logitech tương thích Flow[^flow] | Windows 10 trở lên, macOS 14 trở lên[^flow]; không có Linux[^lplus] | Chuột Logitech được Flow hỗ trợ[^flow]; tối đa 3 máy tính[^lplus] | Văn bản, hình ảnh và tệp bằng sao chép và dán[^flow] | Được mã hóa, theo một bài viết về phần mềm Logitech Options trước đó[^lold]; với Logi Options+: Chưa xác minh | Các máy tính được ghép đôi với cùng một chuột được tìm thấy tự động, theo chính bài viết đó[^lold] | Phiên bản: Chưa xác minh; bài viết hỗ trợ được sửa vào 2026-11-26[^lplusapi] |
| [Universal Control](/compare/apple-universal-control/) | Là một phần của macOS và iPadOS; trang hỗ trợ không nhắc đến giá[^uc] | macOS Monterey 12.4 trở lên, iPadOS 15.4 trở lên; chỉ máy Mac và iPad[^uc] | Cùng một Apple Account trên mọi thiết bị; tối đa 3 thiết bị[^uc] | Sao chép nội dung; kéo và thả giữa các thiết bị[^uc] | Chưa xác minh | Đẩy con trỏ qua cạnh màn hình[^uc] | Một tính năng của hệ thống; trang hỗ trợ không đưa cho nó số phiên bản riêng[^uc] |
| [ShareMouse](/compare/sharemouse/) | Phiên bản Free cho dùng cá nhân[^smhome]; các phiên bản trả phí Standard và Professional[^smshop], giá: Chưa xác minh | Windows 10/11, macOS 14-15, 26-27[^smdl]; không có Linux[^smfaq] | Tài khoản: Chưa xác minh; 2 máy tính, hoặc tối đa 9 ở Professional[^smshop] | Các phiên bản trả phí: văn bản có định dạng, bitmap, tệp và thư mục[^smfeatures]; phiên bản Free: không có[^smshop] | AES 128 khi đã đặt mật khẩu[^smnet]; chỉ các phiên bản trả phí[^smshop] | Các bản cài khác trong mạng cục bộ được thêm tự động[^smnet] | 7.0.33, phát hành 12/15/2026[^smdl] |

Giá được đọc từ một mạng ở Hoa Kỳ và có thể khác ở các khu vực khác. Synergy có ba sản phẩm với các gói[^sfeatures] và ShareMouse có ba phiên bản[^smshop], nên một ô không thể chứa mọi trường hợp; các trang được liên kết nêu sản phẩm, gói hoặc phiên bản cho từng nhận định.

## Cái nào cho ai

- **Chỉ có máy Mac và iPad, trên một Apple Account, ba thiết bị trở xuống:** Universal Control. Nó là một phần của macOS và iPadOS và hỗ trợ iPad[^uc].
- **Chỉ có PC Windows, bốn máy trở xuống:** Mouse Without Borders, là một phần của Microsoft PowerToys[^mwb].
- **Một chuột và bàn phím Logitech được Flow hỗ trợ, trên Windows và macOS:** Logitech Flow, một tính năng của ứng dụng Logi Options+[^flow].
- **Một công ty có hỗ trợ khách hàng, hoặc giấy phép doanh nghiệp với hỗ trợ ưu tiên và trợ giúp cài đặt trên nhiều máy tính:** Synergy[^sdeskflow].
- **Miễn phí và mã nguồn mở trên nhiều hệ điều hành, gồm FreeBSD và Mac dùng chip Intel, hoặc các máy tính đã chạy một chương trình liên quan:** Deskflow, tương thích mạng với Input Leap, Barrier và Synergy 1[^dreadme].
- **Linux với một gói từ bản phân phối của bạn, và không cần bảng nhớ tạm dùng chung:** Lan Mouse[^lmreadme].
- **Windows và macOS với văn bản có định dạng và hình ảnh trong bảng nhớ tạm, và chấp nhận một phiên bản trả phí:** ShareMouse[^smfeatures].
- **Input Leap hoặc Barrier đã được cài và làm đúng điều bạn cần:** bạn có thể ở lại với nó, nhưng hãy đọc thông báo lưu trữ của Input Leap[^ilreadme] và ghi chú bảo trì của Barrier[^b240] trước.
- **Máy Mac, PC Windows và desktop Linux dùng Wayland cùng nhau, miễn phí, với mã hóa luôn bật và không phải nhập địa chỉ:** RoamKey.

![RoamKey: Cửa sổ của máy tính chính với một chiếc Mac ở giữa và bốn máy tính đã kết nối xung quanh: hai máy chạy Windows, một máy chạy Linux và một chiếc Mac nữa](/media/window-cross.en.webp)

## Khi nào RoamKey không phải lựa chọn đúng

RoamKey không hợp với mọi bàn làm việc, và tốt hơn là biết điều đó trước khi cài.

- Không có phiên bản cho điện thoại hay máy tính bảng.
- Hình ảnh và văn bản có định dạng không được đồng bộ; bảng nhớ tạm mang văn bản thuần và tệp.
- Dưới X11, một máy tính Linux có thể được điều khiển nhưng không thể làm máy tính chính.
- Chưa có gói cho Linux và chưa có bộ cài cho Mac dùng chip Intel; cả hai được dựng từ mã nguồn.
- Linux chưa hỗ trợ sao chép tệp, và trên Windows nó còn mới và cần thử nghiệm thêm.
- RoamKey không tự cập nhật.

[Hỗ trợ hệ điều hành](/docs/os-support/) có danh sách đầy đủ. Nếu bản thân ý tưởng còn mới với bạn, hãy bắt đầu với [KVM phần mềm là gì?](/guides/what-is-a-software-kvm/). Để thử RoamKey, hãy đến [trang tải xuống](/download/).

[^rk]: README của RoamKey cho phiên bản 0.19.2, <https://github.com/xanto-ai/roamkey/blob/v0.19.5/README.md>; ngày phát hành nằm trên trang phát hành, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.2>.
[^spurchase]: Trang web Synergy, trang mua hàng, <https://symless.com/synergy/purchase>.
[^sfeatures]: Trang web Synergy, tính năng theo sản phẩm và gói, <https://symless.com/synergy/features>.
[^sdownload]: Trang web Synergy, trang tải xuống, <https://symless.com/synergy/download>.
[^sdeskflow]: Trang web Synergy, trang về Synergy và Deskflow, <https://symless.com/synergy/deskflow>.
[^dreadme]: Kho mã Deskflow, README, <https://github.com/deskflow/deskflow>.
[^dconfig]: Kho mã Deskflow, tài liệu cấu hình, <https://github.com/deskflow/deskflow/blob/master/docs/Configuration.md>.
[^dforks]: Wiki của Deskflow, "Project Forks", <https://github.com/deskflow/deskflow/wiki/Project-Forks>.
[^dlatest]: Giao diện GitHub, bản phát hành mới nhất của Deskflow, <https://api.github.com/repos/deskflow/deskflow/releases/latest>.
[^ilreadme]: Kho mã Input Leap, README và thông báo lưu trữ, <https://github.com/input-leap/input-leap>.
[^illicense]: Kho mã Input Leap, tệp giấy phép, <https://github.com/input-leap/input-leap/blob/master/LICENSE>.
[^illatest]: Giao diện GitHub, bản phát hành mới nhất của Input Leap, <https://api.github.com/repos/input-leap/input-leap/releases/latest>.
[^breadme]: Kho mã Barrier, README, <https://github.com/debauchee/barrier>.
[^blicense]: Kho mã Barrier, tệp giấy phép, <https://github.com/debauchee/barrier/blob/master/LICENSE>.
[^b240]: Barrier, ghi chú phát hành của v2.4.0, <https://github.com/debauchee/barrier/releases/tag/v2.4.0>.
[^blatest]: Giao diện GitHub, bản phát hành mới nhất của Barrier, <https://api.github.com/repos/debauchee/barrier/releases/latest>.
[^lmreadme]: Kho mã Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Kho mã Lan Mouse, tệp giấy phép, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmlatest]: Giao diện GitHub, bản phát hành mới nhất của Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^pt]: Microsoft Learn, Microsoft PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/>.
[^mwb]: Microsoft Learn, Mouse Without Borders, <https://learn.microsoft.com/en-us/windows/powertoys/mouse-without-borders>.
[^ptinstall]: Microsoft Learn, cài đặt PowerToys, <https://learn.microsoft.com/en-us/windows/powertoys/install>.
[^ptlicense]: Kho mã PowerToys, tệp giấy phép, <https://github.com/microsoft/PowerToys/blob/main/LICENSE>.
[^ptlatest]: Giao diện GitHub, bản phát hành mới nhất của PowerToys, <https://api.github.com/repos/microsoft/PowerToys/releases/latest>.
[^flow]: Logitech, trang sản phẩm Flow, <https://www.logitech.com/en-us/software/flow.html>.
[^lplus]: Logitech Support, bài viết về Logi Options+, <https://support.logi.com/hc/en-us/articles/1500006416522>.
[^lold]: Logitech Support, bài viết "Logitech Flow" về phần mềm Logitech Options trước đó, <https://support.logi.com/hc/en-us/articles/360023188134-Logitech-Flow>.
[^lplusapi]: Logitech Support, bài viết về Logi Options+ qua giao diện trung tâm trợ giúp, <https://support.logi.com/api/v2/help_center/en-us/articles/1500006416522.json>.
[^uc]: Apple Support, bài viết 102459 về Universal Control, <https://support.apple.com/en-us/102459>.
[^smhome]: Trang web ShareMouse, trang chủ, <https://www.sharemouse.com/>.
[^smshop]: Trang web ShareMouse, trang mua hàng với bảng các phiên bản, <https://www.sharemouse.com/shop/>.
[^smdl]: Trang web ShareMouse, trang tải xuống, <https://www.sharemouse.com/download/>.
[^smfaq]: Trang web ShareMouse, câu hỏi thường gặp, <https://www.sharemouse.com/faq/>.
[^smfeatures]: Trang web ShareMouse, tính năng, <https://www.sharemouse.com/features/>.
[^smnet]: Tài liệu ShareMouse, cài đặt mạng, <https://www.sharemouse.com/doc/settings/network/>.
