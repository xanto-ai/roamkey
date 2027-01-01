---
title: "Cách thiết lập RoamKey trên hai máy tính trở lên"
description: "Mở RoamKey trên mọi máy tính, đặt một máy làm máy tính chính, kéo các máy còn lại vào rồi vượt qua cạnh màn hình. Kèm ba vai trò mà một máy tính có thể có."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về lần thiết lập đầu tiên, cạnh logo RoamKey trên nền tối"
product: 0.19.5
order: 1
guide: [getting-started, roles]
related: [docs/adding-a-computer, docs/arranging-computers, docs/who-may-control]
---

Hãy mở RoamKey trên mọi máy tính. Trên máy có bàn phím và chuột, bấm **Đặt làm máy tính chính**. Các máy tính còn lại tự hiện ra, và bạn kéo từng máy mà bạn nhận ra vào phần sắp xếp. Sau đó, đẩy con trỏ qua cạnh màn hình để điều khiển máy tính kế bên. Bạn không phải nhập địa chỉ nào.

## Trước khi bắt đầu

Cài RoamKey trên mọi máy tính; xem [Cài đặt RoamKey](/docs/installation/). Các máy tính phải ở cùng một mạng cục bộ. Chỉ dùng RoamKey trên mạng mà bạn tin tưởng; lý do có trong [RoamKey mã hóa kết nối như thế nào](/docs/encryption/).

![Cửa sổ RoamKey khi chưa kết nối gì: tên và địa chỉ của máy tính này, cùng nút “Đặt làm máy tính chính”](/media/window-home.en.webp)

## Thiết lập máy tính chính và kết nối các máy còn lại

1. Mở RoamKey trên mọi máy tính. Mỗi máy hiện cùng một cửa sổ nhỏ: tên máy, địa chỉ của máy trong mạng cục bộ, nút **Đặt làm máy tính chính** và dòng gợi ý “Máy tính chính là máy tính có bàn phím và chuột”. Dòng trạng thái ghi “Đang chờ máy tính chính…”.
2. Trên máy tính có gắn bàn phím và chuột, bấm **Đặt làm máy tính chính**. Cửa sổ lớn ra và bắt đầu “Đang tìm các máy tính ở gần…”.
3. Các máy tính còn lại lần lượt hiện trong cửa sổ đó dưới dạng thẻ, ở mục **Máy tính đang chờ được thêm** bên dưới khung sắp xếp. Trạng thái trên mỗi thẻ ghi “Đang chờ được thêm”. Một máy tính chưa từng kết nối với máy tính chính nào thì không có gì để xác nhận ở phía nó, nhưng máy tính chính cũng chưa kết nối với nó.
4. Kéo thẻ của từng máy tính mà bạn nhận ra vào phần sắp xếp ở trên, và thả ở chỗ bạn muốn đặt máy đó. Máy tính chính kết nối với máy đó, đặt ô của nó ở đó, và ghi nhớ nó. Từ đó trở đi máy tự kết nối và bạn không bị hỏi lại. Nút đóng trên thẻ (**Không thêm**) giữ máy đó ở trạng thái chưa kết nối và gỡ thẻ đi.
5. Kéo các ô cho đến khi chúng khớp với cách các máy tính được đặt trên bàn của bạn.
6. Di chuyển con trỏ qua cạnh màn hình, nơi ô của một máy tính chạm vào ô của máy này. Lúc này bàn phím và chuột điều khiển máy tính đó. Bạn có thể đi tiếp: muốn tới một ô nằm xa hơn thì vượt qua cạnh của chính máy đó.

![Bấm “Đặt làm máy tính chính”, rồi kéo thẻ của hai máy tính vào phần sắp xếp; hai máy đó trở thành các ô đã kết nối](/media/setup.en.webp)

Bước 3 và 4 được mô tả chi tiết trong [Thêm một máy tính](/docs/adding-a-computer/), bước 5 trong [Sắp xếp các máy tính](/docs/arranging-computers/). Một máy tính đã thuộc về máy tính chính khác, hoặc máy hỏi trước, sẽ hoạt động khác; xem [Ai được điều khiển một máy tính](/docs/who-may-control/).

## Sau lần thiết lập đầu tiên

Đóng cửa sổ không làm mất kết nối nào: RoamKey vẫn chạy trong thanh menu hoặc khay hệ thống.

Một máy tính mở RoamKey sau đó, khi cửa sổ máy tính chính đang hiển thị, sẽ tự hiện ra dưới dạng một thẻ đang chờ được thêm. Bấm **Tìm** nếu có máy bị sót.

Nếu tính năng tự tìm không thấy một máy tính, chẳng hạn trên Wi-Fi khách chặn các thiết bị nhìn thấy nhau, hãy thêm máy đó bằng tay. Xem [Thêm máy tính bằng địa chỉ IP](/docs/adding-a-computer/#add-a-computer-by-ip-address).

## Ba vai trò

Mỗi máy tính luôn ở đúng một trong ba trạng thái.

| Vai trò | Bạn thấy gì | Ý nghĩa |
| --- | --- | --- |
| Chờ | Màn hình chính có nút **Đặt làm máy tính chính** | Chưa chia sẻ gì cả. Máy tính chính có thể tìm thấy máy này. |
| Máy tính chính | Cửa sổ lớn hơn với khung sắp xếp (mỗi máy tính một ô), bên dưới là mục **Máy tính đang chờ được thêm** với mỗi máy tính mới một thẻ, cùng **Tìm** và **Thôi làm máy tính chính** | Bàn phím và chuột được gắn vào máy này. Chỉ bàn phím và chuột của máy tính chính mới chuyển sang được các máy tính khác. Máy tính chính giữ kết nối mở tới mọi máy tính đang bật, nên mỗi ô cho biết máy đó có đang kết nối hay không. Máy tính chưa được thêm thì không được kết nối. |
| Được điều khiển | “Đã kết nối với máy tính chính”, tên máy tính chính, **Tiếp quản làm máy tính chính** và **Ngắt kết nối** | Một máy tính chính đang điều khiển máy này; bàn phím, chuột, bảng nhớ tạm và tệp được chia sẻ. Bàn phím và chuột của chính máy này chỉ điều khiển máy này. |

![Cửa sổ của một máy tính được điều khiển: đã kết nối với máy tính chính, có các nút “Ngắt kết nối” và “Tiếp quản làm máy tính chính”](/media/window-member.en.webp)

Để chuyển vai trò máy tính chính sang một máy đang được điều khiển, xem [Đổi máy tính chính](/docs/changing-the-host/).

## Thôi làm máy tính chính

**Thôi làm máy tính chính** đưa máy tính chính về màn hình chính, còn các máy nó đang điều khiển trở về trạng thái chờ. Các kết nối mà máy tính chính đã tạo vẫn nằm trong cài đặt của nó, ở trạng thái tắt, và phần sắp xếp cũng vậy. Các vị trí vẫn còn đó vào lần sau máy này trở thành máy tính chính.

Các kết nối bạn đã cấu hình bằng tay ở phiên bản trước vẫn hoạt động hai chiều như trước; xem [Nâng cấp](/docs/installation/#upgrade-to-a-new-version).
