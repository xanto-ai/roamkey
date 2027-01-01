---
title: "RoamKey mã hóa kết nối như thế nào"
description: "RoamKey mã hóa những gì, máy tính chính kiểm tra gì trước khi kết nối, vì sao bạn tự thêm từng máy tính mới, và những rủi ro còn lại trên mạng không đáng tin."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về mã hóa, cạnh logo RoamKey trên nền tối"
product: 0.19.5
order: 9
guide: [encryption, security-of-automatic-joining]
related: [docs/who-may-control, docs/adding-a-computer, docs/clipboard-sync]
---

RoamKey mã hóa thao tác bàn phím và chuột bằng DTLS và tệp bằng TLS, và mỗi máy tính có chứng chỉ riêng. Mọi kết nối đều được mã hóa. Một máy tính vừa được tìm thấy không nhận được gì cho đến khi bạn thêm nó trên máy tính chính. Các thông báo trên mạng cục bộ không được xác thực, nên chỉ dùng RoamKey trên mạng mà bạn tin tưởng.

## Những gì được mã hóa

RoamKey dùng bản cài đặt DTLS của [WebRTC.rs](https://github.com/webrtc-rs/webrtc). Hiện chưa có biện pháp nào chống tấn công kênh kề thời gian (timing side-channel).

Một máy tính tự tham gia vào một máy tính chính được bảo vệ y hệt một máy bạn đã cấp quyền bằng tay: cùng mã hóa DTLS cho bàn phím, chuột và văn bản bảng nhớ tạm ngắn, và cùng TLS cho tệp và văn bản dài hơn. Việc tham gia chỉ quyết định dấu vân tay nào được ghi vào danh sách đã cấp quyền. Các thiết lập mã hóa là như nhau.

![Thao tác gõ phím và nội dung bảng nhớ tạm đi giữa máy tính chính và các máy khác qua kết nối được mã hóa trong mạng cục bộ; không có đường nào dẫn ra đám mây bên ngoài](/media/local-only.webp)

Khi máy tính chính kết nối với một máy tính đã tham gia, nó kiểm tra xem dấu vân tay chứng chỉ của máy đó có đúng là dấu vân tay mà máy đó đã thông báo không. Nếu không khớp, kết nối bị đóng, ô hiện Ngoại tuyến, và một cảnh báo được ghi vào nhật ký. Các kết nối không có dấu vân tay đã ghi, tức những kết nối được thêm bằng địa chỉ IP, không được kiểm tra.

## Vì sao bạn tự thêm từng máy tính mới

Máy tính chính không tự kết nối với một máy tính mới. Một máy tính thông báo “tôi thuộc về bạn” chỉ được hiện dưới dạng một thẻ trong mục **Máy tính đang chờ được thêm** cho đến khi bạn kéo nó vào phần sắp xếp, hoặc chọn **Thêm** trong menu của nó. Trước đó máy tính chính không kết nối với nó, không cho nó phía nào, không gửi cho nó thao tác bàn phím hay chuột, văn bản bảng nhớ tạm hay thông báo tệp nào, và không cho nó thay đổi bảng nhớ tạm của máy tính chính. Đây là biện pháp bảo vệ chính trước một thiết bị chỉ tuyên bố rằng nó thuộc về máy tính chính.

Thêm một máy tính nghĩa là đồng ý chia sẻ. Một máy tính bạn thêm được kết nối ngay và chia sẻ văn bản bảng nhớ tạm và tệp theo các công tắc thông thường ngay từ đầu; máy tính chính không chờ con trỏ vào máy đó. Điều này được ghi nhớ trong cấu hình của máy tính chính (`entered = true`). Việc chuyển tiếp bàn phím và chuột, và việc kéo tệp giữa các máy Mac, không bị ảnh hưởng.

**Không thêm**, cũng như **Xóa**, được lưu trong cấu hình, nên thẻ cũng không quay lại sau khi khởi động lại. **Tìm** hoặc việc trở thành máy tính chính lần nữa sẽ đưa nó trở lại. Cửa sổ máy tính chính không gửi thông báo khi nó không hiển thị, nên một thẻ đang chờ có thể không được để ý. Các bước nằm trong [Thêm một máy tính](/docs/adding-a-computer/).

![Cửa sổ của máy tính chính với một máy tính đã kết nối trên khung sắp xếp, và bên dưới là thẻ của hai máy mới đang chờ được thêm](/media/window-allow.en.webp)

## Một máy tính quyết định tham gia thế nào

- Một máy tính đã thuộc về một máy tính chính sẽ không bao giờ để máy tính chính khác điều khiển nó mà không có câu trả lời của bạn trên máy đó.
- Một máy tính không thuộc về máy tính chính nào chỉ tự tham gia khi nó đã thấy đúng một máy tính chính kể từ lúc RoamKey khởi động. Nó nhớ mọi máy tính chính nó thấy trong một lần chạy (tối đa 32; vượt quá thì được tính là đã thấy nhiều máy). Khi đã thấy từ hai máy trở lên, nó hỏi thay vì tự tham gia, kể cả khi chỉ còn lại một máy: một câu hỏi với **Kết nối** và **Không kết nối** khi có một máy tính chính trong mạng, một danh sách để chọn khi có nhiều máy.
- Bộ nhớ này bị xóa khi RoamKey khởi động lại. Việc tự bấm **Kết nối** hoặc **Kết nối lại** không bao giờ bị nó chặn.

Mọi tình huống được liệt kê trong [Ai được điều khiển một máy tính](/docs/who-may-control/).

## Các thông báo không được xác thực

Các thông báo trên mạng cục bộ không được xác thực, nên RoamKey không tin chúng một cách mù quáng. Nếu nhiều thông báo cùng nhận một dấu vân tay chứng chỉ mà lại mâu thuẫn nhau, máy tính chính coi máy đó là đang bị tranh chấp. Cho đến khi chúng khớp lại, nó không tạo kết nối cho máy đó, không tắt nó, không đổi địa chỉ của nó và không tiếp nhận một kết nối cũ dựa trên các thông báo ấy. Một máy tính chỉ hiện là ngoại tuyến sau khi mọi thông báo nhận dấu vân tay của nó đã biến mất.

Điều này chỉ bảo vệ trước sự can thiệp vụng về. Một thiết bị sao chép y nguyên thông báo của máy tính khác, hoặc rút nó đi nhân danh máy đó, vẫn có thể khiến máy đó hiện là ngoại tuyến, đã tắt hoặc không tới được trên máy tính chính. Nó không thể giành quyền điều khiển bất cứ thứ gì theo cách đó, vì máy tính chính vẫn kiểm tra dấu vân tay chứng chỉ khi kết nối.

## Kết nối từ các phiên bản trước

Các kết nối mà máy tính chính tự tạo ở phiên bản chưa hỏi về máy tính mới được coi là đã cho phép và không hỏi. Chúng giữ quy tắc cũ: một máy tính như vậy không nhận văn bản bảng nhớ tạm hay tệp cho đến khi bạn đã di chuyển con trỏ sang nó một lần, khi kết nối đã hoạt động và bước bắt tay phiên bản đã xong. Lần di chuyển đầu tiên sang đó mở cả hai chiều, và máy tính chính gửi cho nó một lần đoạn văn bản bảng nhớ tạm gần nhất mà nó đã ghi.

Các máy tính bạn thêm bằng địa chỉ IP, và các kết nối cũ mà máy tính chính tiếp nhận khi máy tính đó tự thông báo, không bị giữ lại. Máy tính chính áp dụng quy tắc này; máy tính được điều khiển không kiểm tra nó.

## Đổi máy tính chính

Việc bàn giao vai trò máy tính chính được máy tính chính cũ thông báo qua kết nối được mã hóa của nó, và chỉ tới các máy tính thuộc về nó. Một máy tính được điều khiển chỉ đi theo một máy tính chính mới nằm trong phần sắp xếp mà nó đã lưu, và không đi theo sau khi bạn đã bấm **Ngắt kết nối**. Các máy tính có trong phần sắp xếp được bàn giao được tính là đã được thêm trên máy tính chính mới. Các máy tính xuất hiện sau đó vẫn phải được thêm, mọi máy tính sau một lần **Ngắt kết nối** rồi **Đặt làm máy tính chính** cũng vậy. Xem [Đổi máy tính chính](/docs/changing-the-host/).

## Hình nền và danh sách đã cấp quyền

Hình nền của một máy tính rời khỏi nó dưới hai dạng. 40 màu trung bình trong thông báo mạng của nó có thể được đọc bởi mọi thiết bị trong mạng cục bộ. Bản thu nhỏ sắc nét (cạnh dài nhất 640 pixel) chỉ đi qua kết nối được mã hóa tới máy tính chính mà máy này đang kết nối, và nằm trong bộ nhớ. Chi tiết nằm trong [Sắp xếp các máy tính](/docs/arranging-computers/#wallpaper-on-the-tiles).

Việc xóa một máy tính khỏi danh sách đã cấp quyền, trong **Cài đặt** (Kết nối đến) hoặc bằng cách sửa tệp cấu hình, đóng ngay kết nối đang mở của máy tính đó tới máy này và dừng ngay các lần truyền tệp đang chạy.

## Rủi ro đã biết

Việc tham gia là tự động ở phía được điều khiển, và việc tự tìm dựa vào các thông báo mà bất kỳ thiết bị nào trong mạng cục bộ cũng gửi được. RoamKey hạn chế những gì một thiết bị như vậy làm được, nhưng không loại bỏ được rủi ro.

- **Trên máy tính chính.** Máy tính chính vẫn tin một thông báo nói “tôi thuộc về bạn”, nên một thiết bị không đáng tin có thể xuất hiện trong mục **Máy tính đang chờ được thêm**. Cho đến khi bạn thêm nó, nó không nhận được gì. Rủi ro còn lại là bạn thêm một kẻ mạo danh. Tên và địa chỉ trên thẻ có thể bị làm giả: kẻ mạo danh có thể dùng cùng tên với một trong các máy tính của bạn. Dấu vân tay chứng chỉ không thể làm giả, nhưng thẻ không hiển thị nó. Khi đã được thêm, thiết bị được đối xử như mọi máy tính được điều khiển: nó nhận thao tác bàn phím và chuột của bạn và chia sẻ bảng nhớ tạm và tệp ngay lập tức, và nó có thể giữ con trỏ của bạn kẹt trên nó cho đến khi bạn nhấn tổ hợp phím nhả hoặc đẩy ngược lại. Chỉ thêm những máy tính bạn nhận ra.
- **Các kết nối bỏ qua bước này.** Các kết nối được thêm bằng địa chỉ IP ở phiên bản trước không chờ được thêm. Kết nối thủ công cũ mà tính năng tự tìm tiếp nhận lần đầu máy tính tự thông báo cũng vậy, và kết nối mà máy tính chính tạo ở phiên bản chưa hỏi về máy tính mới cũng vậy. Một máy tính mà máy này từng tham gia làm máy tính chính của nó trước đó là một trường hợp riêng; xem [Các máy tính không bị hỏi](/docs/adding-a-computer/#computers-that-are-not-asked-about).
- **Trên một máy tính không thuộc về máy tính chính nào.** Một máy tính chưa từng tham gia máy tính chính nào sẽ tham gia máy tính chính duy nhất mà nó thấy sau khi khởi động. Nếu máy tính chính của kẻ tấn công xuất hiện trước, hoặc máy tính chính thật bị ngăn không xuất hiện, máy tính đó sẽ tham gia máy tính chính của kẻ tấn công. Thấy từ hai máy tính chính trở lên khiến nó hỏi thay vì tự tham gia, nhưng điều đó chỉ bảo vệ khi bạn để ý đến câu hỏi. Hãy bật **Hỏi trước khi kết nối với máy tính chính** (**Cài đặt**, Kết nối đến) trên máy tính đó để bịt kẽ hở này.
- **Trên mạng không đáng tin**, như Wi-Fi khách hay mạng công cộng. Các kiểm tra ở trên giảm thiệt hại; chúng không làm các mạng này an toàn. Một thiết bị vẫn có thể can thiệp vào việc tự tìm, chẳng hạn làm một máy tính trông như ngoại tuyến hoặc làm ngập mục **Máy tính đang chờ được thêm** bằng các thẻ. Đó là từ chối dịch vụ, không phải giành quyền điều khiển. Chỉ dùng RoamKey trên mạng mà bạn tin tưởng. Nơi không thể tránh, hãy bật **Hỏi trước khi kết nối với máy tính chính**, đóng thẻ của các máy tính bạn không nhận ra (**Không thêm**), và xóa một máy tính trong **Cài đặt** (Kết nối đi) nếu nó đã được thêm nhầm.

Xóa không phải vĩnh viễn. Nó có nghĩa là máy tính đó không còn được thêm nữa. Máy tính chính quên rằng bạn đã xóa một máy tính khi bạn bấm **Tìm** hoặc đặt máy này làm máy tính chính lần nữa; khởi động lại không đưa nó trở lại. Nếu lúc đó thiết bị vẫn thông báo rằng nó thuộc về bạn, nó hiện lại trong mục **Máy tính đang chờ được thêm** và phải được thêm lại.
