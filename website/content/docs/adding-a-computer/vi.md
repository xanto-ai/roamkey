---
title: "Thêm máy tính: kéo vào, dùng Tìm hoặc nhập địa chỉ IP"
description: "Cách kéo một máy tính mới vào phần sắp xếp trên máy tính chính hoặc loại nó ra, khi nào bấm Tìm, và cách thêm máy bằng địa chỉ IP nếu không tìm thấy nó."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về việc thêm máy tính, cạnh logo RoamKey trên nền tối"
product: 0.19.5
order: 2
guide: [adding-a-new-computer, discover, adding-a-computer-by-ip-address]
related: [docs/who-may-control, docs/arranging-computers, docs/encryption]
---

Một máy tính mới hiện trên máy tính chính dưới dạng một thẻ ở mục **Máy tính đang chờ được thêm**. Kéo thẻ vào phần sắp xếp để kết nối nó, hoặc đóng thẻ (**Không thêm**) để loại nó ra. Nếu thiếu một máy, hãy bấm **Tìm** để tìm lại. Nếu vẫn không tìm thấy, hãy thêm máy bằng địa chỉ IP trong **Cài đặt**.

![Bấm “Đặt làm máy tính chính”, rồi kéo thẻ của hai máy tính vào phần sắp xếp; hai máy đó trở thành các ô đã kết nối](/media/setup.en.webp)

## Kéo một máy tính mới vào phần sắp xếp

Một máy tính chưa từng được thêm trên máy tính chính này và thông báo “tôi thuộc về bạn” thì không được kết nối. Nó được hiện dưới dạng một thẻ trong mục **Máy tính đang chờ được thêm** của cửa sổ máy tính chính, bên dưới khung sắp xếp. Thẻ trông giống một ô: nó có hình nền của máy tính, được làm mờ cho đến khi máy được thêm, cùng tên, hệ điều hành, địa chỉ và trạng thái “Đang chờ được thêm”. Cho đến khi bạn kéo máy tính đầu tiên vào, một hoạt ảnh ngắn cho thấy cách làm.

![Cửa sổ của máy tính chính với một máy tính đã kết nối trên khung sắp xếp, và bên dưới là thẻ của hai máy mới đang chờ được thêm](/media/window-allow.en.webp)

Kéo thẻ vào phần sắp xếp rồi thả ra. Đường viền nét đứt cho thấy máy tính sẽ nằm ở đâu; vị trí này cũng có thể ở giữa hai máy tính. Nếu bạn thả nó lên một máy tính đã có ở đó, nó đi tới chỗ trống gần nhất và không làm gì khác xê dịch. Nếu bạn thả ra ngoài phần sắp xếp hoặc nhấn Esc, không có gì được thêm và thẻ vẫn ở đó.

![Một thẻ đang được kéo tới chỗ trống trên khung sắp xếp; đường viền nét đứt cho thấy máy tính sẽ nằm ở đâu](/media/window-drag-card.en.webp)

Máy tính chính kết nối ngay với máy tính, đặt nó vào chỗ bạn thả và ghi nhớ nó. Bản ghi chính là kết nối đó trong cấu hình của máy tính chính. Khi máy đó khởi động lại hoặc đổi địa chỉ, hoặc khi bạn thôi làm máy tính chính rồi làm lại, nó kết nối lại mà không hỏi. Bảng nhớ tạm và tệp được chia sẻ theo các công tắc thông thường kể từ lúc kết nối (xem [Mặc định chia sẻ](/docs/configuration/#sharing-defaults)); bạn không cần đưa con trỏ sang máy đó trước. Những gì bạn đã sao chép trước khi thêm máy sẽ không được gửi sau đó; hãy sao chép lại.

Thêm một máy tính nghĩa là nó nhận thao tác bàn phím và chuột của bạn, đồng thời chia sẻ bảng nhớ tạm và tệp với máy tính này. Chỉ thêm những máy tính bạn nhận ra.

## Thêm bằng menu, hoặc loại ra

Menu của một thẻ mở ra khi bấm chuột phải, hoặc khi nhấn Enter lúc thẻ đang được chọn bằng bàn phím.

- **Thêm** làm điều tương tự mà không cần kéo. Máy tính đi tới vị trí tự động được mô tả trong [Sắp xếp các máy tính](/docs/arranging-computers/#where-a-new-computer-lands).
- **Không thêm** không kết nối và gỡ thẻ đi. Nút đóng hiện ở góc thẻ khi con trỏ nằm trên thẻ cũng làm điều tương tự. Một máy tính bạn đã chọn không thêm sẽ im lặng, kể cả khi nó ngoại tuyến rồi trở lại hoặc đổi địa chỉ, cho đến khi bạn bấm **Tìm** hoặc đặt máy này làm máy tính chính lần nữa. Lựa chọn được lưu trong cấu hình, nên nó vẫn giữ sau khi RoamKey khởi động lại.

![Menu đang mở của một thẻ, có hai mục “Thêm” và “Không thêm”](/media/window-card-menu.en.webp)

Nhiều máy tính có thể cùng chờ một lúc, và mỗi máy được thêm hoặc loại ra riêng. Không có lệnh dòng lệnh nào tương đương với việc thêm hoặc loại ra.

## Trước khi bạn thêm máy

Cho đến khi bạn thêm nó, máy tính chính không kết nối với máy đó và không cho nó chỗ nào trên khung sắp xếp. Máy tính chính không gửi cho nó thao tác bàn phím hay chuột, văn bản bảng nhớ tạm hay thông báo tệp nào, và bỏ qua mọi thay đổi bảng nhớ tạm mà máy đó cố thực hiện.

Thẻ ở đó cho đến khi bạn xử lý; nó không hết hạn. Nó biến mất khi máy tính rời khỏi mạng (khoảng mười giây sau khi các thông báo của máy ngừng) và quay lại nếu máy vẫn đang chờ. Cửa sổ máy tính chính không hiển thị thì không bật lên và không gửi thông báo; thẻ có sẵn khi bạn mở cửa sổ. Thôi làm máy tính chính sẽ xóa mọi thẻ. Các máy tính bạn đã chọn không thêm vẫn giữ nguyên như vậy cho đến lần **Tìm** tiếp theo.

Trên máy tính đang chờ được thêm, vốn đã kết nối với máy tính chính này, cửa sổ ghi “Đang chờ máy tính chính kết nối”. Bên dưới là một dòng có tên máy tính chính nằm giữa dấu ngoặc kép: “Trên “…”, hãy kéo máy tính này vào phần sắp xếp”. Cùng dòng này cũng hiện khi máy tính chính chưa gọi tới, nên không phải lúc nào nó cũng có nghĩa là đang có thẻ chờ.

![Cửa sổ của một máy tính đã tham gia máy tính chính và đang chờ được kéo vào phần sắp xếp ở đó](/media/window-member-waiting.en.webp)

Một máy tính chưa chấp nhận tham gia máy tính chính này, vì câu hỏi của chính nó về việc tham gia vẫn còn mở, thì không hiện trong cửa sổ máy tính chính. Thẻ của nó xuất hiện khi nó chấp nhận.

## Các máy tính không bị hỏi

Các máy tính mà máy tính chính này đã kết nối ở phiên bản chưa hỏi về máy tính mới, và các máy tính bạn đã thêm bằng địa chỉ IP, kết nối mà không có thẻ như vậy. Xem [RoamKey mã hóa kết nối như thế nào](/docs/encryption/#known-risks).

Việc phải thêm máy tính bảo vệ trước những máy tính mà máy tính chính chưa từng tin cậy. Nó không thu hồi sự tin cậy mà máy này đã trao trước đó. Một máy tính mà máy này từng kết nối làm máy tính chính của nó vẫn nằm trong danh sách máy tính đã cấp quyền của máy này (**Cài đặt**, Kết nối đến) cho đến khi bạn ngắt kết nối với nó hoặc kết nối với máy tính chính khác. Đặt máy này làm máy tính chính không xóa nó, nên máy tính chính cũ đó vẫn có thể kết nối vào mà không cần được thêm lại. Hãy xóa nó khỏi danh sách nếu không muốn nó kết nối được nữa.

## Hoàn tác việc thêm máy tính

Chọn **Xóa** trên ô của máy tính, hoặc xóa máy tính trong **Cài đặt** ở mục Kết nối đi. Máy đó được hỏi lại sau lần **Tìm** tiếp theo, hoặc lần tới khi máy này trở thành máy tính chính.

## Tìm lại bằng Tìm

**Tìm** tìm lại và hiện “Đang tìm các máy tính ở gần…”. Việc tìm kết thúc sau 15 giây, hoặc sớm hơn khi đã tìm thấy máy tính mới và 4 giây không có gì mới xuất hiện. Sau đó nó báo một trong các kết quả sau:

- “Đã tìm thấy N máy tính”, hoặc “Không có máy tính mới ở gần”. Câu thứ hai không hiện khi vẫn còn máy tính chờ được thêm, nên nó không bao giờ nằm cạnh các thẻ của chúng.
- “Đã tìm thấy N máy tính mới; kéo vào phần sắp xếp để thêm” khi tất cả các máy tính mới đều chờ được thêm, hoặc “Đã tìm thấy N máy tính mới, M máy đang chờ được thêm” khi chỉ một số máy chờ. Khi bạn đã thêm hoặc loại ra tất cả, dòng này đổi thành “Đã tìm thấy N máy tính”.

Các máy tính đã có trong cửa sổ giữ nguyên vị trí và kết nối. Một máy tính bạn đã xóa khỏi khung sắp xếp hoặc xóa trong **Cài đặt** sẽ không tự được tạo lại. Nó quay lại vào lần tới bạn bấm **Tìm** hoặc đặt máy tính làm máy tính chính, và phải được thêm lại. Bấm **Tìm** cũng đưa lại thẻ của các máy tính bạn đã chọn không thêm.

Thẻ chuyển sang màu xám ngay sau khi bạn thả nó ra. Nếu máy tính không được thêm, có thể dùng lại thẻ sau năm giây.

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
