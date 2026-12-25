---
title: "Thêm máy tính bằng Cho phép, Tìm hoặc địa chỉ IP"
description: "Một máy tính mới vào máy tính chính bằng cách nào. Cho phép và Bỏ qua làm gì, khi nào bấm Tìm, và cách thêm máy bằng địa chỉ IP khi không tìm thấy nó."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về việc thêm máy tính, cạnh logo RoamKey trên nền tối"
product: 0.19.0
order: 2
guide: [allowing-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Một máy tính mới hiện trên máy tính chính ở mục **Tìm thấy máy tính mới**. Bấm **Cho phép** để kết nối nó, hoặc **Bỏ qua** để loại nó ra. Nếu thiếu một máy, hãy bấm **Tìm** để tìm lại. Nếu vẫn không tìm thấy, hãy thêm máy bằng địa chỉ IP trong **Cài đặt**.

![Bấm “Đặt làm máy tính chính”, rồi bấm “Cho phép” trên hai máy tính vừa được tìm thấy; hai máy đó hiện thành các ô đã kết nối](/media/setup.en.webp)

## Cho phép hoặc bỏ qua một máy tính mới

Một máy tính chưa từng được cho phép trên máy tính chính này và thông báo “tôi thuộc về bạn” thì không được kết nối. Nó được liệt kê trong mục **Tìm thấy máy tính mới** của cửa sổ máy tính chính. Mục này giải thích: “Sau khi được cho phép, máy tính đó sẽ nhận thao tác bàn phím và chuột của bạn, đồng thời chia sẻ bảng nhớ tạm và tệp với máy tính này. Chỉ cho phép những máy tính bạn nhận ra.” Mỗi dòng hiện tên và địa chỉ của máy, cùng hai nút.

- **Cho phép** kết nối ngay với máy tính, đặt nó lên khung sắp xếp và ghi nhớ nó. Bản ghi chính là kết nối đó trong cấu hình của máy tính chính. Khi máy đó khởi động lại hoặc đổi địa chỉ, hoặc khi bạn thôi làm máy tính chính rồi làm lại, nó kết nối lại mà không hỏi. Bảng nhớ tạm và tệp được chia sẻ theo các công tắc thông thường kể từ lúc kết nối (xem [Mặc định chia sẻ](/docs/configuration/#sharing-defaults)); bạn không cần đưa con trỏ sang máy đó trước. Những gì bạn đã sao chép trước khi bấm **Cho phép** sẽ không được gửi sau đó; hãy sao chép lại. Ô nằm ở đâu được mô tả trong [Sắp xếp các máy tính](/docs/arranging-computers/).
- **Bỏ qua** không kết nối và xóa lời nhắc. Một máy tính bạn đã bỏ qua sẽ im lặng, kể cả khi nó ngoại tuyến rồi trở lại hoặc đổi địa chỉ, cho đến khi bạn bấm **Tìm** hoặc đặt máy này làm máy tính chính lần nữa. Lựa chọn được lưu trong cấu hình, nên nó vẫn giữ sau khi RoamKey khởi động lại.

Nhiều máy tính có thể cùng chờ một lúc, và mỗi máy được cho phép hoặc bỏ qua riêng. Không có lệnh dòng lệnh nào tương đương **Cho phép** và **Bỏ qua**.

![Cửa sổ của máy tính chính với một máy tính đã kết nối và hai máy mới trong danh sách bên dưới, mỗi máy có nút “Bỏ qua” và nút “Cho phép”](/media/window-allow.en.webp)

## Trước khi bấm Cho phép

Cho đến khi bạn bấm **Cho phép**, máy tính chính không kết nối với máy đó và không cho nó chỗ nào trên khung sắp xếp. Máy tính chính không gửi cho nó thao tác bàn phím hay chuột, văn bản bảng nhớ tạm hay thông báo tệp nào, và bỏ qua mọi thay đổi bảng nhớ tạm mà máy đó cố thực hiện.

Lời nhắc ở đó cho đến khi bạn xử lý; nó không hết hạn. Nó biến mất khi máy tính rời khỏi mạng (khoảng mười giây sau khi các thông báo của máy ngừng) và quay lại nếu máy vẫn đang chờ. Cửa sổ máy tính chính không hiển thị thì không bật lên và không gửi thông báo; lời nhắc có sẵn khi bạn mở cửa sổ. Thôi làm máy tính chính sẽ xóa mọi lời nhắc. Các máy tính bạn đã bỏ qua vẫn bị bỏ qua cho đến lần **Tìm** tiếp theo.

Trên máy tính sắp được cho phép, vốn đã kết nối với máy tính chính này, cửa sổ ghi “Đang chờ máy tính chính kết nối”. Bên dưới là một dòng có tên máy tính chính nằm giữa dấu ngoặc kép: “Nếu “…” hiện lời nhắc, hãy bấm “Cho phép” ở máy đó”. Cùng dòng này cũng hiện khi máy tính chính chưa gọi tới, nên không phải lúc nào nó cũng có nghĩa là đang có lời nhắc chờ.

![Cửa sổ của một máy tính đã tham gia máy tính chính và đang chờ cho tới khi bấm “Cho phép” ở máy tính chính](/media/window-member-waiting.en.webp)

## Các máy tính không bị hỏi

Các máy tính mà máy tính chính này đã kết nối ở phiên bản trước khi có **Cho phép**, và các máy tính bạn đã thêm bằng địa chỉ IP, không bị hỏi. Xem [RoamKey mã hóa kết nối như thế nào](/docs/encryption/#known-risks).

**Cho phép** bảo vệ trước những máy tính mà máy tính chính chưa từng tin cậy. Nó không thu hồi sự tin cậy mà máy này đã trao trước đó. Một máy tính mà máy này từng kết nối làm máy tính chính của nó vẫn nằm trong danh sách máy tính đã cấp quyền của máy này (**Cài đặt**, Kết nối đến) cho đến khi bạn ngắt kết nối với nó hoặc kết nối với máy tính chính khác. Đặt máy này làm máy tính chính không xóa nó, nên máy tính chính cũ đó vẫn có thể kết nối vào mà không cần **Cho phép**. Hãy xóa nó khỏi danh sách nếu không muốn nó kết nối được nữa.

## Thu hồi một lần Cho phép

Chọn **Xóa** trên ô của máy tính, hoặc xóa máy tính trong **Cài đặt** ở mục Kết nối đi. Máy đó được hỏi lại sau lần **Tìm** tiếp theo, hoặc lần tới khi máy này trở thành máy tính chính.

## Tìm lại bằng Tìm

**Tìm** tìm lại và hiện “Đang tìm các máy tính ở gần…”. Việc tìm kết thúc sau 15 giây, hoặc sớm hơn khi đã tìm thấy máy tính mới và 4 giây không có gì mới xuất hiện. Sau đó nó báo một trong các kết quả sau:

- “Đã tìm thấy N máy tính”, hoặc “Không có máy tính mới ở gần”. Câu thứ hai không hiện khi vẫn còn máy tính chờ bạn bấm **Cho phép**, nên nó không bao giờ nằm cạnh các lời nhắc của chúng.
- “Đã tìm thấy N máy tính mới đang chờ bạn cho phép” khi các máy tính mới chờ bạn bấm **Cho phép**, hoặc “Đã tìm thấy N máy tính mới, M máy đang chờ bạn cho phép” khi chỉ một số máy chờ. Khi bạn đã cho phép hoặc bỏ qua tất cả, dòng này đổi thành “Đã tìm thấy N máy tính”.

Các máy tính đã có trong cửa sổ giữ nguyên vị trí và kết nối. Một máy tính bạn đã xóa khỏi khung sắp xếp hoặc xóa trong **Cài đặt** sẽ không tự được tạo lại. Nó quay lại vào lần tới bạn bấm **Tìm** hoặc đặt máy tính làm máy tính chính, và phải được cho phép lại. Bấm **Tìm** cũng đưa lại lời nhắc cho các máy tính bạn đã bỏ qua.

Nếu bạn bấm một nút mà trong năm giây không có gì xảy ra, các nút lại bấm được để bạn thực hiện lại lựa chọn.

## Nếu không tìm thấy máy tính nào

RoamKey hiện “Không tìm thấy máy tính nào khác” kèm ba điều cần kiểm tra:

- Hãy đảm bảo các máy đó ở cùng mạng với máy tính này.
- Hãy đảm bảo RoamKey đang mở trên các máy đó.
- Bạn cũng có thể thêm máy bằng địa chỉ IP.

![Cửa sổ của máy tính chính khi tìm không thấy máy tính nào khác, kèm những điều cần kiểm tra và một liên kết để thêm máy bằng địa chỉ IP](/media/window-not-found.en.webp)

Hãy kiểm tra thêm rằng **Khám phá mDNS** đã bật trong **Cài đặt** (Khám phá mạng) trên mọi máy tính, và không có gì chặn multicast trên mạng cục bộ. Tường lửa của mỗi máy tính cũng phải cho RoamKey đi qua; xem [Tường lửa và cổng](/docs/command-line/#firewall-and-ports).

## Thêm máy tính bằng địa chỉ IP

Đây là cách dự phòng khi tính năng tự tìm không thấy máy tính. Đó là quy trình thủ công của các phiên bản trước.

1. Trên máy tính chính, mở **Cài đặt**, và ở mục Kết nối đi bấm **Thêm**. Nhập tên máy hoặc địa chỉ IP của máy tính kia (cùng cổng và phía, nếu được hỏi).
2. Trên máy tính kia, mở **Cài đặt**, và ở mục Kết nối đến bấm **Cấp quyền**. Nhập dấu vân tay chứng chỉ của máy tính chính, được hiện ở mục Cài đặt chung của máy đó.

Kết nối được thêm theo cách này không có dấu vân tay đã ghi, nên máy tính chính không kiểm tra máy nào đang trả lời; nó hoạt động như ở các phiên bản trước. Máy tính đó hiện trong cửa sổ máy tính chính như mọi máy tính khác.
