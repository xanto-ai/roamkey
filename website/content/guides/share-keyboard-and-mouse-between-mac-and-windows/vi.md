---
title: "Cách dùng chung một bàn phím và chuột giữa Mac và PC Windows"
description: "Từng bước, từ lúc tải về đến lần chuyển đầu tiên. Cài RoamKey trên Mac và PC Windows, chọn máy tính chính, kéo máy kia vào rồi chuyển sang."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của hướng dẫn này cạnh logo RoamKey"
topic: t003
product: 0.19.2
related: [docs/getting-started, guides/computers-cannot-connect, guides/copy-and-paste-between-computers]
---

Cài RoamKey trên cả hai máy tính và mở nó trên cả hai. Trên máy có bàn phím và chuột, bấm **Đặt làm máy tính chính**. Khi máy tính kia xuất hiện, hãy kéo nó vào phần sắp xếp. Sau đó đẩy con trỏ qua cạnh màn hình: nó tiếp tục trên máy tính kia, và bàn phím đi theo. RoamKey miễn phí.

![Con trỏ di chuyển từ một chiếc Mac sang một máy tính Windows, văn bản được gõ ở đó bằng cùng một bàn phím, rồi con trỏ quay trở lại](/media/mac-windows.webp)

## Bạn cần gì

- Một chiếc Mac chip Apple và macOS 15 trở lên. Trên Mac dùng chip Intel, RoamKey phải được dựng từ mã nguồn; xem [Dựng từ mã nguồn](/docs/building-from-source/).
- Một PC chạy Windows 10 trở lên bản 64-bit.
- Cả hai máy tính ở cùng một mạng cục bộ, bằng cáp hoặc Wi-Fi. Hãy dùng mạng mà bạn tin tưởng.
- Một màn hình cho mỗi máy tính. RoamKey chia sẻ bàn phím và chuột, không chia sẻ hình ảnh.
- Cùng một phiên bản RoamKey trên cả hai.

## Bước 1: Cài RoamKey trên Mac

1. Lấy tệp `.dmg` từ [trang tải xuống](/download/).
2. Mở nó và kéo RoamKey vào Applications.
3. Khởi động RoamKey. Ứng dụng được ký bằng Developer ID và được Apple công chứng (notarize).
4. Cửa sổ **Thiết lập RoamKey** liệt kê hai quyền, Trợ năng và Giám sát đầu vào, mỗi quyền có một nút **Mở Cài đặt hệ thống**. Hãy cho phép chúng trong Cài đặt hệ thống. RoamKey tự khởi động lại khi các quyền đã được cho phép. Chỉ cần Trợ năng là RoamKey đã hoạt động được.

![Cửa sổ thiết lập trên Mac với hai quyền RoamKey yêu cầu là “Trợ năng” và “Giám sát đầu vào”, cả hai đều chưa được cho phép](/media/window-permissions.en.webp)

RoamKey chạy trên thanh menu và không có biểu tượng trong Dock. Hãy dùng mục trên thanh menu để mở cửa sổ của nó.

## Bước 2: Cài RoamKey trên PC Windows

1. Lấy tệp `-setup.exe` từ [trang tải xuống](/download/) và chạy nó. Nó cài cho người dùng hiện tại và không cần quyền quản trị.
2. Khởi động RoamKey từ trang cuối của bộ cài hoặc từ menu Start.
3. Ở lần khởi động đầu, RoamKey xin xác nhận quyền quản trị một lần để thêm một quy tắc vào Tường lửa Windows. Hãy xác nhận. Nếu không có quy tắc này, hai máy tính có thể không tới được nhau.

Đóng cửa sổ không làm RoamKey thoát. Nó ở lại vùng thông báo. Windows 11 đưa các biểu tượng mới vào ngăn tràn sau mũi tên nhỏ; bạn có thể kéo biểu tượng RoamKey ra thanh tác vụ.

## Bước 3: Chọn máy tính chính

Cả hai máy tính giờ hiện cùng một cửa sổ nhỏ: tên máy tính, địa chỉ của nó trong mạng cục bộ và nút **Đặt làm máy tính chính**.

Máy tính chính là máy tính có bàn phím và chuột. Mac hay PC Windows đều có thể làm máy tính chính. Hãy bấm **Đặt làm máy tính chính** trên máy đó. Cửa sổ của nó lớn ra và bắt đầu tìm các máy tính ở gần.

## Bước 4: Kéo máy tính kia vào

Máy tính kia xuất hiện trong cửa sổ máy tính chính dưới dạng một thẻ ở mục **Máy tính đang chờ được thêm**. Bạn không phải nhập địa chỉ. Hãy kéo thẻ vào phần sắp xếp ở phía trên và thả ở phía của máy tính chính mà máy tính kia đang đứng trên bàn của bạn. Máy tính chính kết nối với nó và đặt ô của nó ở đó. Từ đó nó tự kết nối, và bạn không bị hỏi lại.

![Bấm “Đặt làm máy tính chính”, rồi kéo thẻ của hai máy tính vào phần sắp xếp; hai máy đó trở thành các ô đã kết nối](/media/setup.en.webp)

Chỉ thêm những máy tính bạn nhận ra. Một máy tính bạn thêm sẽ nhận thao tác bàn phím và chuột của bạn và chia sẻ bảng nhớ tạm và tệp với máy tính chính.

## Bước 5: Kiểm tra phía

Nếu ô không nằm ở phía mà máy tính kia đang đứng, hãy kéo nó sang đúng phía của ô máy tính chính rồi thả ra. Đường viền nét đứt cho thấy vị trí nó sẽ nằm. Thay đổi có hiệu lực ngay và được lưu.

![Kéo ô của một máy tính sang phía khác trên khung sắp xếp; đường viền nét đứt cho thấy vị trí nó sẽ nằm](/media/arrange.en.webp)

## Bước 6: Chuyển sang

Đẩy con trỏ qua cạnh màn hình nơi hai ô chạm nhau. Nó tiếp tục trên máy tính kia, và những gì bạn gõ giờ đi tới đó. Đẩy ngược lại qua cùng cạnh để quay về.

Nếu con trỏ cứ ở lại máy tính kia, hãy nhấn phím tắt nhả. Mặc định là Ctrl + Shift + Alt + Super, và nó đưa bàn phím và chuột về máy tính chính.

## Mac và Windows: điều cần biết

- **Command và Control.** Nếu Mac là máy tính chính, bạn có thể bật **Dùng Command làm Control** cho PC Windows. Khi đó Command+C, V, A và Z đến Windows thành Ctrl+C, V, A và Z. Phím Control vẫn hoạt động như Control. Trên ô của PC Windows, hãy mở menu và chọn **Chi tiết…** để tìm công tắc. Mặc định nó tắt.
- **Con trỏ vô hình trên Windows.** Nếu PC Windows không có chuột thật nào được gắn, con trỏ ở đó vô hình khi một máy tính khác điều khiển nó. Đây là vấn đề đã biết.
- **Sao chép và dán.** Văn bản bạn sao chép trên một máy tính có thể được dán trên máy kia, tối đa 100 MiB mỗi lần sao chép. Việc sao chép văn bản dài còn mới và chưa được kiểm tra trên Windows. Xem [Sao chép và dán giữa các máy tính](/guides/copy-and-paste-between-computers/).
- **Tệp.** Hãy sao chép tệp trong Finder và dán trong File Explorer bằng Ctrl+V, hoặc ngược lại bằng Command+V. Máy Mac nhận chúng ở chế độ nền, nên bạn có thể tiếp tục làm việc khác. Việc sao chép tệp đến và đi từ Windows còn mới và cần được thử nghiệm thêm. Xem [Sao chép tệp](/docs/copying-files/).

## Nếu máy tính kia không xuất hiện

Hãy bấm **Tìm** trên máy tính chính. Nếu không tìm thấy gì, hãy xem [Các máy tính không tìm thấy nhau hoặc không kết nối](/guides/computers-cannot-connect/).

## Hơn hai máy tính

Các bước tương tự dùng được cho máy tính thứ ba và thứ tư. Xem [Ba máy tính trở lên](/guides/three-or-more-computers/).
