---
title: "Đổi máy tính chính sang máy khác mà không mất bố cục"
description: "Bấm Tiếp quản làm máy tính chính trên một máy được điều khiển để chuyển vai trò máy tính chính sang đó. Các máy còn lại làm gì, và cách xử lý khi máy tính chính ngoại tuyến."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về việc đổi máy tính chính, cạnh logo RoamKey trên nền tối"
product: 0.19.2
order: 5
guide: [changing-the-host]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Trên một máy tính được điều khiển, hãy bấm **Tiếp quản làm máy tính chính**. Máy này trở thành máy tính chính và máy tính chính cũ trở thành máy được điều khiển. Phần sắp xếp giữ nguyên: mọi máy tính giữ vị trí tương đối của mình. Các máy tính còn lại tự đi theo máy tính chính mới.

![Một máy tính được điều khiển trở thành máy tính chính chỉ với một cú bấm và hiện đúng bố cục cũ](/media/handover.en.webp)

## Các máy tính còn lại làm gì

Máy tính chính cũ báo cho các máy còn lại qua các kết nối được mã hóa của nó, và chỉ các máy thuộc về nó mới được báo. Các máy đó kết nối với máy tính chính mới mà không hỏi, với hai điều kiện: máy tính chính mới nằm trong phần sắp xếp mà chúng đã lưu, và bạn chưa bấm **Ngắt kết nối** trên chúng.

- Một máy tính đã bật **Hỏi trước khi kết nối với máy tính chính** thì hỏi thay vào đó: “Máy tính chính đã bàn giao cho “…”. Kết nối với máy đó?”, với tên máy tính chính mới nằm giữa dấu ngoặc kép.
- Một máy tính đang ngoại tuyến vào lúc đó sẽ đi theo khi nó trở lại.

![Câu hỏi hiện trên một máy tính được điều khiển sau khi máy tính chính đã bàn giao cho máy khác, có các nút “Không kết nối” và “Kết nối”](/media/window-handed-over.en.webp)

## Những máy tính nào được tính là đã cho phép

Các máy tính đã có trong phần sắp xếp được coi là đã cho phép trên máy tính chính mới. Chúng không hiện “Đang chờ được thêm”, kết nối ngay, và giữ các ô cũ.

Các máy tính xuất hiện sau khi bàn giao chờ được thêm như thường lệ, và bạn kéo chúng vào. Xem [Thêm một máy tính](/docs/adding-a-computer/).

## Khi máy tính chính cũ ngoại tuyến

Khi máy tính chính cũ ngoại tuyến, nút bị vô hiệu hóa và ghi “Máy tính chính đang ngoại tuyến. Hãy ngắt kết nối trước, rồi đặt máy này làm máy tính chính”.

1. Bấm **Ngắt kết nối**.
2. Bấm **Đặt làm máy tính chính**.

![Cửa sổ của một máy tính được điều khiển có máy tính chính đang ngoại tuyến](/media/window-host-offline.en.webp)

Đây không phải là bàn giao, nên các máy tính còn lại phải được thêm lại trên máy tính chính mới.

## Các thông báo khác

- “Không tiếp quản được: máy tính chính không phản hồi”
- “Không tiếp quản được: máy tính chính đã từ chối”
- “Máy tính chính chạy phiên bản RoamKey cũ hơn, không thể bàn giao”
- “Máy tính chính đang bàn giao cho một máy tính khác”

## Giới hạn

Một máy tính chạy phiên bản có trước khung sắp xếp không thể tiếp quản hay bị tiếp quản làm máy tính chính. Các giới hạn khác của phần sắp xếp được liệt kê trong [Sắp xếp các máy tính](/docs/arranging-computers/#limits).

Việc một máy tính được điều khiển làm gì khi một máy tính chính khác xuất hiện mà không có bàn giao được mô tả trong [Ai được điều khiển một máy tính](/docs/who-may-control/).
