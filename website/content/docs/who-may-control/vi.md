---
title: "Ai được điều khiển một máy tính, và khi nào nó hỏi trước"
description: "Khi nào một máy tính tự tham gia máy tính chính, khi nào nó hỏi bạn trước, Ngắt kết nối làm gì, và chuyện gì xảy ra khi máy tính chính ngoại tuyến hoặc thay đổi."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về việc tham gia máy tính chính, cạnh logo RoamKey trên nền tối"
product: 0.19.2
order: 3
guide: [who-may-control-a-computer]
related: [docs/adding-a-computer, docs/changing-the-host, docs/encryption]
---

Một máy tính chỉ tự tham gia một máy tính chính trong đúng một tình huống: nó chưa từng tham gia máy tính chính nào, nó thấy đúng một máy, và nó chưa thấy máy tính chính nào khác kể từ lúc RoamKey khởi động. Trong mọi tình huống khác, nó hỏi bạn, hoặc không làm gì. Một máy tính đã từng tham gia một máy tính chính chỉ chấp nhận máy tính chính đó.

![Cửa sổ của một máy tính được điều khiển: đã kết nối với máy tính chính, có các nút “Ngắt kết nối” và “Tiếp quản làm máy tính chính”](/media/window-member.en.webp)

## Chuyện gì xảy ra trong từng tình huống

Bảng mô tả máy tính sẽ bị điều khiển. Trong các thông báo, NAME là tên của máy tính chính.

| Tình huống | Chuyện gì xảy ra |
| --- | --- |
| Nó chưa từng tham gia máy tính chính nào và thấy đúng một máy, và chưa thấy máy tính chính nào khác kể từ lúc RoamKey khởi động | Nó tự động tham gia máy tính chính đó, sau khi quan sát khoảng 3 giây phòng khi có máy tính chính khác xuất hiện cùng lúc. |
| Nó chưa từng tham gia máy tính chính nào, thấy đúng một máy, nhưng đã thấy từ hai máy trở lên kể từ lúc RoamKey khởi động | Nó không tự tham gia. Nó hỏi, như với một máy tính chính mới khi **Hỏi trước khi kết nối với máy tính chính** đang bật: “Máy tính chính “NAME” muốn điều khiển máy tính này. Chuyển sang kết nối với máy đó?” với **Kết nối** và **Không kết nối**. |
| Nó chưa từng tham gia máy tính chính nào và thấy nhiều máy | Nó liệt kê chúng (“Có nhiều máy tính chính ở gần. Hãy chọn một máy”) và chờ bạn chọn một máy bằng **Kết nối**. Nếu bạn từ chối một máy, các máy còn lại vẫn không được tự động tham gia. |
| Nó đã từng tham gia một máy tính chính | Nó chỉ chấp nhận máy tính chính đó. Khi máy tính chính trở lại, kết nối tự tiếp tục. |
| Một máy tính chính khác xuất hiện | Nó không tham gia. Nó hỏi: “Máy tính chính “NAME” muốn điều khiển máy tính này. Chuyển sang kết nối với máy đó?” với **Kết nối** và **Không kết nối**. Nếu bạn tham gia, máy tính chính trước mất quyền truy cập ngay lập tức. **Không kết nối** được ghi nhớ cho đến khi RoamKey khởi động lại. |
| **Hỏi trước khi kết nối với máy tính chính** đang bật | Mọi máy tính chính mới đều được hỏi trước. Các máy tính chính mà nó đã thuộc về kết nối lại mà không hỏi. |
| Bạn đã bấm **Ngắt kết nối** | Máy tính chính mất quyền truy cập ngay lập tức và máy tính trở về màn hình chính. Nó không bao giờ tự kết nối lại: khi máy tính chính đó có trong mạng, màn hình chính đưa ra “Kết nối lại với “NAME””, và chỉ việc bấm vào đó mới khôi phục kết nối. Bấm **Đặt làm máy tính chính** trên máy này cũng kết thúc trạng thái đã ngắt kết nối. |

![Câu hỏi mà một máy tính đặt ra trước khi kết nối với một máy tính chính mà nó chưa thuộc về, có các nút “Không kết nối” và “Kết nối”](/media/window-stranger-host.en.webp)

## Hỏi trước khi kết nối với máy tính chính

Công tắc **Hỏi trước khi kết nối với máy tính chính** nằm trong **Cài đặt**, ở nhóm Kết nối đến. Hãy bật nó nếu một máy tính không bao giờ được tham gia một máy tính chính mới mà không có câu trả lời của bạn. Cho đến khi bạn trả lời, máy tính đó không hiện trong cửa sổ của máy tính chính ấy.

![Công tắc “Hỏi trước khi kết nối với máy tính chính” trong cửa sổ Cài đặt, đã được bật](/media/window-ask-before.en.webp)

Bản ghi về các máy tính chính mà một máy tính đã thấy chỉ được giữ khi RoamKey còn chạy. Lý do được giải thích trong [RoamKey mã hóa kết nối như thế nào](/docs/encryption/#how-a-computer-decides-to-join).

## Khi máy tính chính ngoại tuyến hoặc thôi làm máy tính chính

Nếu máy tính chính biến mất khỏi mạng vì nó đã thoát hoặc đi ngủ, máy tính được điều khiển ở lại màn hình của nó và hiện “Máy tính chính đang ngoại tuyến”. Nó tự phục hồi khi máy tính chính trở lại.

Nếu máy tính chính thôi làm máy tính chính, máy tính trở về màn hình chính nhưng vẫn nhớ nó, và tham gia lại khi nó trở thành máy tính chính lần nữa.

## Hai máy tính chính cùng lúc

Một máy tính tự nó đang là máy tính chính thì không bao giờ tham gia máy tính chính khác. Nếu hai máy tính được đặt làm máy tính chính vào khoảng cùng lúc, cả hai vẫn là máy tính chính và các máy khác hỏi bạn để chọn.

![Cửa sổ của một máy tính thấy hai máy tính chính ở gần và hỏi nên kết nối với máy nào](/media/window-choose-host.en.webp)

Để chủ động chuyển vai trò máy tính chính từ máy này sang máy khác, xem [Đổi máy tính chính](/docs/changing-the-host/). Cách máy tính chính đối xử với một máy tính tự thông báo được mô tả trong [Thêm một máy tính](/docs/adding-a-computer/).
