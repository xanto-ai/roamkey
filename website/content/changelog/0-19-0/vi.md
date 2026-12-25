---
title: "RoamKey 0.19.0"
description: "Bản phát hành công khai đầu tiên của RoamKey. Các ô hiện hình nền thật của từng máy tính, có biểu tượng mới, và bộ cài kèm giấy phép. Có các giới hạn đã biết."
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: "Dòng chữ RoamKey 0.19.0 cạnh logo RoamKey"
product: 0.19.0
related: [blog/introducing-roamkey, docs/installation, docs/arranging-computers]
---

RoamKey 0.19.0 được phát hành ngày 22 tháng 12 năm 2026. Đây là bản phát hành công khai đầu tiên của RoamKey: một bàn phím và chuột cho mọi máy tính trên bàn của bạn. Danh sách dưới đây nói điều gì đã thay đổi kể từ 0.18.1.

![Cửa sổ của máy tính chính với một chiếc Mac ở giữa và bốn máy tính đã kết nối xung quanh: hai máy chạy Windows, một máy chạy Linux và một chiếc Mac nữa](/media/window-cross.en.webp)

## Mới

- **Hình nền thật trên các ô.** Một ô giờ hiện hình nền thật của máy tính của nó, mặc định là nét sắc. Khi con trỏ nằm trên một ô, hình nền chuyển thành kính mờ. Màn hình đầu tiên và cửa sổ của một máy tính được điều khiển cũng làm như vậy. Cho đến khi hình nền đến nơi, hoặc khi không lấy được, ô giữ các khối màu hoặc dải chuyển màu.
- **Hình nền đi thế nào.** Máy tính chính lấy một bản thu nhỏ của hình nền, tối đa 640 pixel ở cạnh dài nhất, từ mỗi máy tính đã kết nối qua kết nối được mã hóa. Bản thu nhỏ nằm trong bộ nhớ và không thuộc thông báo trên mạng cục bộ. Cả hai máy tính đều cần phiên bản này.
- **Sáng và tối.** Một hình nền có bản sáng và bản tối được hiện theo bản mà màn hình làm việc đang dùng, và nó theo việc chuyển giữa chế độ sáng và tối.
- **Biểu tượng mới** cho ứng dụng, khay hệ thống và thanh menu: một phím bấm chia đôi giữa hai máy tính, với con trỏ băng qua đường nối.
- **Giấy phép trong bộ cài.** Bộ cài chứa giấy phép của RoamKey và của các thư viện mà chúng đi kèm.

## Đã sửa

- Một sự kiện gửi tới cửa sổ lớn hơn bộ đệm socket không còn bị cắt ngắn.
- Một cửa sổ ngừng đọc bị ngắt kết nối thay vì làm chậm các cửa sổ khác.

## Giới hạn đã biết

- Văn bản dài hơn khoảng 4 KB không được sao chép sang máy tính kia.
- Việc sao chép tệp đến và đi từ Windows còn mới và cần được thử nghiệm thêm.
- Trên Windows, lệnh gửi bằng `roamkey cli` có thể bị mất.

## Nâng cấp

RoamKey chưa tự cập nhật. Hãy thoát RoamKey, cài phiên bản này đè lên bản cũ, và làm tương tự trên các máy tính khác. Cài đặt và các kết nối được giữ nguyên.

## Tải xuống

Bộ cài nằm trên [trang tải xuống](/download/).

| Hệ điều hành | Yêu cầu |
| --- | --- |
| macOS | Chip Apple, macOS 15 trở lên |
| Windows | Windows 10 trở lên bản 64-bit, không cần quyền quản trị |
| Linux và Mac dùng chip Intel | Dựng từ mã nguồn; xem [Dựng từ mã nguồn](/docs/building-from-source/) |

Cả hai bộ cài đều được ký, và bộ cài macOS được Apple công chứng (notarize). Giá trị băm SHA-256 của chúng nằm trong tệp `SHA256SUMS.txt` của bản phát hành. Chúng được dựng từ mã nguồn của phiên bản này, theo giấy phép GPL-3.0-or-later. RoamKey là một bản chỉnh sửa của [Mousehop](https://github.com/jondkinney/mousehop).
