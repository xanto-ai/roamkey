---
title: "So sánh RoamKey và Lan Mouse"
description: "RoamKey là bản chỉnh sửa của Mousehop, một nhánh của Lan Mouse. Hai chương trình có gì chung, khác nhau ở đâu, và chương trình nào hợp với bàn làm việc nào."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bản so sánh này cạnh logo RoamKey"
checked: 2026-12-24
related: [compare/software-kvm-overview, guides/roamkey-on-linux, docs/os-support]
---

RoamKey và Lan Mouse có chung cội nguồn: RoamKey là bản chỉnh sửa của Mousehop, bản thân nó là một nhánh của lan-mouse[^roamkey]. RoamKey không liên kết với hay được xác nhận bởi cả hai dự án và không kết nối được với chúng. Khác biệt chính là những gì được thêm vào phía trên. RoamKey tự tìm các máy tính, sắp xếp số lượng tùy ý chúng trên một khung sắp xếp, và đồng bộ văn bản bảng nhớ tạm và tệp; Lan Mouse có gói trong nhiều bản phân phối Linux và chưa hỗ trợ bảng nhớ tạm[^lmreadme]. Lan Mouse dành cho những người muốn dự án gốc, trước hết là trên Linux. RoamKey dành cho những bàn làm việc hỗn hợp gồm máy Mac và PC Windows cũng cần sao chép và dán.

## Hai bên có gì chung

Cả hai đều là phần mềm tự do theo GPL, phiên bản 3[^lmlicense]. Cả hai đều mã hóa thao tác bàn phím và chuột bằng DTLS, và README của Lan Mouse mang cùng ghi chú như hướng dẫn của RoamKey: hiện chưa có biện pháp nào chống tấn công kênh kề thời gian (timing side-channel)[^lmreadme]. Cả hai liệt kê cùng các desktop Linux, và ở cả hai, một máy tính Linux dưới X11 chỉ có thể ở phía nhận[^lmreadme]. Cả hai đều có giao diện dòng lệnh và chế độ nền[^lmreadme].

## So sánh cạnh nhau

| | RoamKey | Lan Mouse |
| --- | --- | --- |
| Giá và giấy phép | Miễn phí. GPL-3.0-or-later. | Miễn phí và mã nguồn mở. Tệp giấy phép là GNU GPL phiên bản 3[^lmlicense], và `Cargo.toml` ghi `GPL-3.0-or-later`[^lmcargo]. |
| Hệ điều hành | Bộ cài cho macOS 15 trở lên trên chip Apple và cho Windows 10 trở lên bản 64-bit. Linux được dựng từ mã nguồn: GNOME 45 trở lên, KDE Plasma 6.1 trở lên và hầu hết các compositor dựa trên wlroots. Dưới X11, một máy tính Linux có thể được điều khiển nhưng không điều khiển được máy tính khác. | GNOME >= 45; KDE Plasma >= 6.1; hầu hết các compositor dựa trên wlroots, gồm Sway (>= 1.8), Hyprland và Wayfire; Windows; macOS. X11 chỉ có phần thực hiện thao tác nhập, nên chỉ có thể ở phía nhận. README nói ứng dụng macOS không được Apple công chứng. Nó cũng nêu một ứng dụng thử nghiệm ý tưởng cho Android và iOS của một tác giả khác, có thể dùng làm điều khiển từ xa[^lmreadme]. Phiên bản Windows và macOS thấp nhất: Chưa xác minh. |
| Tài khoản hoặc phần cứng đặc biệt | Không tài khoản. Máy tính chính là máy tính có gắn bàn phím và chuột. | Có cần tài khoản hay không: Chưa xác minh. Một kết nối được thiết lập bằng cách cấp quyền cho dấu vân tay chứng chỉ của máy tính kia, với **Authorize** trong giao diện[^lmreadme]. |
| Bảng nhớ tạm và tệp | Văn bản thuần, tối đa 4 KiB mỗi lần sao chép. Tệp và thư mục trên macOS và Windows (mới trên Windows, cần thử nghiệm thêm; chưa có trên Linux). Hình ảnh và văn bản có định dạng không được đồng bộ. | Bảng nhớ tạm chưa được hỗ trợ: "Clipboard support" là một mục còn mở trong lộ trình ở README[^lmreadme]. Truyền tệp: Chưa xác minh; README không nhắc đến. |
| Mã hóa | Luôn bật: DTLS cho thao tác bàn phím và chuột, TLS cho tệp. | Mọi lưu lượng mạng đều được mã hóa, bằng bản cài đặt DTLS của WebRTC.rs[^lmreadme]. |
| Thiết lập | Bấm **Đặt làm máy tính chính** trên máy tính có bàn phím và chuột. Các máy còn lại tự được tìm thấy; bấm **Cho phép** với từng máy. Kéo các ô sang phía nào cũng được, với số lượng tùy ý. Thêm máy tính bằng địa chỉ IP là cách dự phòng. | Trong giao diện, bấm **Add** và nhập tên máy của máy tính kia; máy tính nhận cấp quyền cho dấu vân tay. Một tệp cấu hình, `$XDG_CONFIG_HOME/lan-mouse/config.toml`, có các vị trí trái, phải, trên và dưới. Có giao diện dòng lệnh và chế độ nền, `lan-mouse daemon`. Cổng UDP 4242, hoặc cổng bạn chọn, phải được mở trong tường lửa[^lmreadme]. Tự tìm: Chưa xác minh. |
| Bảo trì | Phiên bản 0.19.0, phát hành ngày 2026-12-22, là bản phát hành công khai đầu tiên. | Vào 2026-12-24 lúc 15:23 UTC, bản phát hành mới nhất trên GitHub là v0.11.0, đăng ngày 2026-06-12[^lmlatest]; bản trước đó, v0.10.0, là từ 2024-11-07[^lmreleases]. Kho mã cũng có một tag v0.12.0[^lmtags], trên một commit từ 2026-12-24, 12:48 UTC, với thông điệp "chore: Release"[^lmcommits], và crates.io hiển thị 0.12.0 là phiên bản ổn định mới nhất[^lmcrates]. Vào lúc đó danh sách bản phát hành trên GitHub chưa có v0.12.0[^lmreleases]. Kho mã không bị lưu trữ (archive), và lần đẩy mã cuối cùng là từ 2026-12-24[^lmrepo]. |

## Khi nào Lan Mouse là lựa chọn tốt hơn

- **Bạn muốn một gói cho Linux.** Lan Mouse có trong kho chính thức của Arch, trong nixpkgs và trong kho Terra cho Fedora, và trên Windows có thể cài bằng winget[^lmreadme]. RoamKey chưa có gói cho Linux và được dựng từ mã nguồn.
- **Linux là hệ điều hành chính của bạn.** Lan Mouse bao gồm nhiều desktop Linux, đặc biệt là các compositor dựa trên wlroots như Sway và Hyprland, và README của nó mô tả một dịch vụ systemd[^lmreadme]. RoamKey liệt kê cùng các desktop, nhưng các phần mới hơn của nó có giới hạn ở đó: sao chép tệp chưa được hỗ trợ trên Linux, và việc sắp xếp nhiều máy tính chưa được kiểm tra trên Linux.
- **Bạn muốn dự án gốc.** Lan Mouse là nơi mã này bắt đầu, và kho mã của nó có một tag mới, v0.12.0, trên một commit từ ngày chúng tôi kiểm tra[^lmtags][^lmcommits]. RoamKey tồn tại nhờ công việc đó.
- **Bạn không cần bảng nhớ tạm dùng chung.** Nếu bạn chỉ muốn di chuyển con trỏ và gõ phím, Lan Mouse làm được điều đó với mã hóa cho mọi lưu lượng[^lmreadme].

## Khi nào RoamKey là lựa chọn tốt hơn

- **Bạn muốn sao chép và dán giữa các máy tính.** RoamKey đồng bộ văn bản bảng nhớ tạm, tối đa 4 KiB mỗi lần sao chép, và sao chép tệp và thư mục giữa macOS và Windows. Ở Lan Mouse, hỗ trợ bảng nhớ tạm vẫn là một mục lộ trình còn mở[^lmreadme].
- **Bạn không muốn nhập tên máy.** Trong RoamKey, máy tính chính tự tìm các máy tính khác trong mạng cục bộ, và một máy tính mới không nhận được gì cho đến khi bạn bấm **Cho phép**.
- **Bạn muốn đặt các máy tính tự do.** RoamKey có một khung sắp xếp nơi bạn kéo các ô sang phía nào cũng được, và con trỏ có thể đi qua nhiều máy tính liên tiếp. Tệp cấu hình của Lan Mouse có bốn vị trí: trái, phải, trên và dưới[^lmreadme].
- **Bạn dùng Mac.** Ứng dụng RoamKey cho macOS được ký bằng Developer ID và được Apple công chứng (notarize). README của Lan Mouse nói ứng dụng macOS của nó không được công chứng[^lmreadme].
- **Bạn muốn giao diện bằng ngôn ngữ của mình.** RoamKey có 18 ngôn ngữ và chuyển giữa chúng mà không cần khởi động lại.

## Cách chuyển sang

RoamKey không kết nối được với lan-mouse, nên mọi máy tính đổi cùng lúc[^roamkey].

1. Cài RoamKey trên mọi máy tính: [trang tải xuống](/download/) có các bộ cài, và [Dựng từ mã nguồn](/docs/building-from-source/) nói về Linux.
2. Bấm **Đặt làm máy tính chính** trên máy tính có bàn phím và chuột, rồi **Cho phép** trên từng máy còn lại; xem [Bắt đầu](/docs/getting-started/).

RoamKey dùng cổng riêng, mặc định 4252: UDP cho thao tác nhập, và cùng số đó qua TCP cho tệp. Hãy kiểm tra quy tắc tường lửa nếu bạn đã tạo bằng tay. [RoamKey trên Linux](/guides/roamkey-on-linux/) nói chi tiết hơn về Linux, và [tổng quan](/compare/software-kvm-overview/) có các chương trình khác.

[^roamkey]: README của RoamKey cho phiên bản 0.19.0, mục "Credits and license", <https://github.com/xanto-ai/roamkey/blob/v0.19.0/README.md>.
[^lmreadme]: Kho mã Lan Mouse, README, <https://github.com/feschber/lan-mouse>.
[^lmlicense]: Kho mã Lan Mouse, tệp giấy phép, <https://github.com/feschber/lan-mouse/blob/main/LICENSE>.
[^lmcargo]: Kho mã Lan Mouse, `Cargo.toml`, <https://github.com/feschber/lan-mouse/blob/main/Cargo.toml>.
[^lmlatest]: Giao diện GitHub, bản phát hành mới nhất của Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases/latest>.
[^lmreleases]: Giao diện GitHub, các bản phát hành của Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/releases>.
[^lmtags]: Giao diện GitHub, các tag của Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/tags>.
[^lmcommits]: Giao diện GitHub, các commit của Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse/commits>.
[^lmcrates]: Giao diện crates.io, crate lan-mouse, <https://crates.io/api/v1/crates/lan-mouse>.
[^lmrepo]: Giao diện GitHub, kho mã Lan Mouse, <https://api.github.com/repos/feschber/lan-mouse>.
