---
title: RoamKey 0.19.5
description: Điều khiển lại máy Mac sau khi dịch vụ màn hình khởi động lại và giữ con trỏ trên màn hình thật thay vì màn hình ảo không nhìn thấy.
author: team
published: 2026-12-30
updated: 2026-12-30
coverAlt: Dòng chữ RoamKey 0.19.5 cạnh logo RoamKey
product: 0.19.5
related: [docs/installation, docs/arranging-computers, guides/roamkey-on-linux]
---

RoamKey 0.19.5 được phát hành vào 2026-12-30. Bản này sửa hai lỗi macOS có thể khiến bạn không vào được máy Mac đang được điều khiển hoặc đưa con trỏ đến một màn hình bạn không nhìn thấy. Phiên bản công khai trước đó là 0.19.2.

![Cửa sổ Mac được điều khiển cho thấy Studio Mac đã kết nối với MacBook, cùng các nút Disconnect và Make This the Host Instead](/media/window-member.en.webp)

## Có thể điều khiển lại Mac sau khi dịch vụ màn hình khởi động lại

Nếu màn hình Mac chuyển sang màu đen và macOS yêu cầu mật khẩu mà Mac chưa được khởi động lại, RoamKey có thể vẫn chạy nhưng mất kết nối hoạt động với màn hình của Mac đó. Con trỏ sau đó không thể đi vào Mac, và thoát RoamKey hoặc cài bản mới hơn cũng không thay thế tiến trình nền còn sót lại.

Trong 0.19.5, tiến trình nền kết thúc cùng ứng dụng đã khởi động nó, và RoamKey thay thế tiến trình còn sót lại khi khởi động. Hãy cài bản này trên Mac mà bạn di chuyển con trỏ vào, đặc biệt nếu Mac đó từng gặp lỗi này.

## Con trỏ chỉ ở trên màn hình bạn nhìn thấy

Một số chương trình điều khiển từ xa thêm màn hình ảo cạnh màn hình thật. Các bản RoamKey trước đây có thể đưa con trỏ đến đó, nơi thao tác nhấp vẫn hoạt động nhưng không nhìn thấy gì. RoamKey 0.19.5 chỉ dùng màn hình thật và màn hình AirPlay. Mac không có màn hình vẫn dùng màn hình ảo của nó nên vẫn có thể được điều khiển.

## Nâng cấp mọi máy tính

Cài 0.19.5 trên tất cả máy tính để chúng chạy cùng phiên bản. Bản phát hành này không có thay đổi mới trên Windows, nhưng giữ mọi máy tính cùng phiên bản sẽ tránh khác biệt giữa máy chủ và các máy bị điều khiển.

Bộ cài macOS đã được Apple công chứng. Bộ cài Windows, chương trình chính và trình gỡ cài đặt đều được ký và có dấu thời gian. Tải bộ cài từ [trang tải xuống](/download/) hoặc xem [bản phát hành trên GitHub](https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5)[^release]. RoamKey giữ lại cài đặt và kết nối khi bạn cài đè lên phiên bản cũ.

[^release]: Ghi chú phát hành và tệp của RoamKey 0.19.5, <https://github.com/xanto-ai/roamkey/releases/tag/v0.19.5>.
