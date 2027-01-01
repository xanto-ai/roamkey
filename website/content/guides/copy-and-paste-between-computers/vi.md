---
title: "Cách sao chép và dán giữa hai máy tính bằng RoamKey"
description: "Đồng bộ bảng nhớ tạm của RoamKey làm gì, giới hạn của nó (văn bản thuần tới 100 MiB, tệp trên macOS và Windows), và cách tắt nó cho một máy tính."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của hướng dẫn này cạnh logo RoamKey"
topic: t004
product: 0.19.5
related: [docs/clipboard-sync, docs/copying-files, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

Sao chép văn bản trên một máy tính, di chuyển con trỏ sang máy khác rồi dán: RoamKey gửi văn bản đi cùng. Nó xử lý văn bản thuần tối đa 100 MiB mỗi lần sao chép, và trên macOS và Windows còn cả tệp và thư mục. Việc chia sẻ được bật sẵn cho các kết nối mới, và mỗi chiều có công tắc riêng cho từng máy tính, nên bạn có thể tắt nó.

## Sao chép văn bản

1. Chọn văn bản trên một máy tính và sao chép như thường lệ.
2. Di chuyển con trỏ sang máy tính kia.
3. Dán như thường lệ.

![Văn bản sao chép trên một chiếc Mac được dán vào một cửa sổ trên máy tính Windows](/media/clipboard.en.webp)

Nó hoạt động theo cả hai chiều, và giữa các hệ điều hành khác nhau. Nó cũng hoạt động với một máy tính không nằm cạnh máy tính chính. Giữa hai máy tính được điều khiển, văn bản đi qua máy tính chính.

Việc chia sẻ bắt đầu khi một máy tính kết nối. Bạn không phải đưa con trỏ sang đó trước. Một chi tiết: văn bản bạn đã sao chép trước khi thêm một máy tính sẽ không được gửi sau đó. Hãy sao chép lại.

## Sao chép tệp trên macOS và Windows

1. Sao chép tệp hoặc thư mục trong Finder hoặc trong File Explorer.
2. Di chuyển con trỏ sang máy tính kia.
3. Nhấn Command+V trên macOS hoặc Ctrl+V trên Windows.

Việc sao chép chỉ thông báo danh sách tệp. Bản thân các tệp được gửi, có mã hóa, khi bạn dán. Điều này nghĩa là máy tính bạn sao chép từ đó phải vẫn đang kết nối, và vẫn còn các tệp, vào lúc đó.

![Hai tệp sao chép trên một chiếc Mac xuất hiện trong thư mục trên một chiếc Mac khác sau khi dán](/media/files.en.webp)

- Trên máy Mac, hãy dán một lần trong cửa sổ Finder hoặc trên màn hình nền rồi tiếp tục làm việc khác. Các tệp hiện ra trong thư mục đó khi đã nhận đủ. Lần đầu tiên, macOS hỏi có cho phép RoamKey điều khiển Finder hay không.
- Trong mọi ứng dụng khác trên máy Mac, RoamKey không tự dán nếu việc tải mất hơn 15 giây. Nó báo cho bạn khi các tệp đã sẵn sàng, và bạn nhấn Command+V lần nữa.
- Trên máy Mac, một cửa sổ nhỏ ở góc trên bên phải cho thấy thứ gì đang đến, kèm một nút để hủy. Trên Windows, một lần tải trên 50 MB hiện thông báo khi bắt đầu.
- Chỉ phím tắt dán thuần được xử lý theo cách này. Dán từ menu hoạt động như bình thường.

![Cửa sổ nhỏ ở góc màn hình máy Mac: một lượt truyền đang chạy kèm thanh tiến trình, và một lượt đã xong](/media/window-transfer.en.webp)

Việc sao chép tệp đến và đi từ Windows còn mới và cần được thử nghiệm thêm. Linux chưa hỗ trợ sao chép tệp. Chi tiết nằm trong [Sao chép tệp](/docs/copying-files/).

## Các giới hạn

- **Chỉ văn bản thuần.** Định dạng không được giữ. Hình ảnh không được đồng bộ, văn bản có định dạng cũng vậy.
- **Tối đa 100 MiB mỗi lần sao chép.** Giới hạn tính theo byte UTF-8, không phải ký tự: một chữ cái tiếng Anh chiếm một byte và hầu hết chữ Hán chiếm ba byte. Văn bản dài hơn không được gửi, và một thông báo cho biết điều đó. Nó vẫn nằm trong bảng nhớ tạm của máy tính nơi bạn sao chép.
- **Văn bản dài cần thêm vài điều kiện.** Việc sao chép văn bản dài hơn vài kilobyte còn mới và chỉ được kiểm tra trên macOS, chưa được kiểm tra trên Windows hay Linux. Cả hai máy tính đều cần phiên bản hỗ trợ văn bản dài, và cổng TCP của RoamKey phải được mở. Trên Linux nó có một số giới hạn riêng. Xem [Văn bản dài](/docs/clipboard-sync/#long-text).
- **Máy tính kia phải đang kết nối.** Một lần sao chép trên máy tính được điều khiển lúc máy tính chính không kết nối sẽ không được giữ lại cho sau.
- **Các lần sao chép rất nhanh.** RoamKey xem bảng nhớ tạm theo từng khoảng thời gian ngắn. Hai lần sao chép gần như cùng lúc có thể đến như một.

## Tắt cho một máy tính

Mỗi kết nối có bốn công tắc. Văn bản và tệp tách biệt, hai chiều cũng vậy.

| Công tắc trong Cài đặt | Nó cho phép gì |
| --- | --- |
| **Chia sẻ bảng nhớ tạm với máy tính đó** | Văn bản bạn sao chép trên máy này được gửi tới máy tính kia |
| **Nhận bảng nhớ tạm từ máy tính đó** | Văn bản sao chép trên máy tính kia được đặt vào bảng nhớ tạm của máy này |
| **Gửi tệp** | Tệp bạn sao chép hoặc kéo trên máy này có thể đi tới máy tính kia |
| **Nhận tệp** | Tệp được sao chép hoặc kéo trên máy tính kia có thể đến máy này |

Để đổi chúng trên máy tính chính:

1. Trong cửa sổ máy tính chính, mở menu trên ô của máy tính và chọn **Chi tiết…**. Cài đặt mở ra với dòng của máy tính đó được mở rộng.
2. Tắt các công tắc bạn không muốn.

![Bốn công tắc chia sẻ của một kết nối trong cửa sổ Cài đặt: hai cho bảng nhớ tạm và hai cho tệp, tất cả đều đã bật](/media/window-sharing.en.webp)

Thay đổi có hiệu lực ngay và được giữ sau khi khởi động lại. Cả hai máy tính đều được kiểm tra cho mỗi chiều, nên một chiều bị đóng ngay khi một trong hai máy tắt nó. Trên một máy tính được điều khiển, các công tắc cho máy tính chính nằm trong **Cài đặt**, ở mục Kết nối đến.

Tắt các công tắc văn bản vẫn để việc sao chép tệp chạy, và ngược lại. Với một máy tính không nhận được tệp, chẳng hạn máy Linux, **Gửi tệp** và **Nhận tệp** bị làm xám.

## Giữ mật khẩu ngoài việc này

Một số lần sao chép không bao giờ nên rời khỏi máy tính.

- Trong **Cài đặt**, ở mục Quyền riêng tư của bảng nhớ tạm, chọn **Quản lý** và chọn các ứng dụng mà các lần sao chép không bao giờ được chia sẻ, chẳng hạn một trình quản lý mật khẩu. RoamKey xem ứng dụng nào đang ở phía trước vào lúc sao chép.
- Trên macOS, các lần sao chép mà ứng dụng đánh dấu là ẩn được bỏ qua tự động. Hầu hết các trình quản lý mật khẩu đánh dấu như vậy cho các lần sao chép của chúng.

![Cửa sổ “Quyền riêng tư của bảng nhớ tạm” với hai ứng dụng bị loại trừ và bộ chọn để thêm ứng dụng khác](/media/window-clipboard-privacy.en.webp)

Danh sách được giữ riêng cho từng máy tính, nên hãy đặt nó trên mọi máy tính nơi bạn sao chép mật khẩu.

## Đọc thêm ở đâu

- [Đồng bộ bảng nhớ tạm](/docs/clipboard-sync/) mô tả mọi công tắc và các khóa tương ứng trong tệp cấu hình.
- [Sao chép tệp](/docs/copying-files/) nói về việc kéo tệp qua cạnh màn hình và các giới hạn trên Windows.
- [Mã hóa](/docs/encryption/) giải thích kết nối giữa các máy tính được bảo vệ như thế nào.
