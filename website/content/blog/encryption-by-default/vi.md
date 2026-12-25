---
title: "Mã hóa theo mặc định: RoamKey bảo vệ gì và không bảo vệ gì"
description: "RoamKey mã hóa mọi kết nối giữa các máy tính của bạn. Điều đó bao gồm những gì, việc tự tham gia cho phép và không cho phép gì, và những rủi ro nào còn lại."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của bài viết này cạnh logo RoamKey"
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Một chương trình chia sẻ bàn phím mang mọi thứ bạn gõ từ máy tính này sang máy tính khác, kể cả mật khẩu. RoamKey mã hóa toàn bộ lưu lượng này. Mã hóa là một phần của phiên bản miễn phí duy nhất; nó không phải bản bổ sung và không tốn gì. Bài viết này mô tả những gì được bảo vệ, các máy tính tham gia nhau như thế nào, và những rủi ro nào còn lại.

## Những gì được mã hóa

- **Thao tác bàn phím và chuột** đi qua DTLS. RoamKey dùng bản cài đặt DTLS của [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **Tệp** đi qua TLS. Văn bản bảng nhớ tạm dùng cùng kết nối với bàn phím và chuột, hoặc cùng kết nối với tệp nếu nó dài.
- **Hình nền trên một ô.** Máy tính chính lấy bản thu nhỏ hình nền của mỗi máy tính qua kết nối được mã hóa, và chỉ từ máy tính mà nó đang kết nối.

Mỗi máy tính có chứng chỉ riêng, và dấu vân tay của chứng chỉ là cách các máy tính nhận ra nhau.

Một máy tính tự tham gia một máy tính chính được bảo vệ y hệt một máy bạn thiết lập bằng tay. Việc tham gia chỉ quyết định dấu vân tay nào được ghi vào danh sách các máy tính đã cấp quyền. Mã hóa là như nhau.

![Thao tác gõ phím và nội dung bảng nhớ tạm đi giữa máy tính chính và các máy khác qua kết nối được mã hóa trong mạng cục bộ; không có đường nào dẫn ra đám mây bên ngoài](/media/local-only.webp)

## Những gì công khai trên mạng của bạn

Trước khi hai máy tính kết nối, chúng phải tìm thấy nhau. Mỗi máy tính tự thông báo trên mạng cục bộ, và các thông báo này là công khai và không được xác thực. Mọi thiết bị trong cùng mạng đều thấy được chúng, và mọi thiết bị đều gửi được một thông báo.

Một thông báo chứa tên và địa chỉ của máy tính, hệ điều hành và vai trò của nó, dấu vân tay chứng chỉ của nó và 40 màu trung bình của hình nền, mà máy tính chính dùng để vẽ một ô mờ. Từ 40 khối màu không thể đọc ra chữ hay khuôn mặt, nhưng các thiết bị khác trong mạng thấy được chúng.

## Việc tự tham gia cho phép gì

RoamKey tự thiết lập mà không cần nhập địa chỉ. Hai quy tắc giới hạn điều này cho phép.

**Máy tính chính không tự kết nối với một máy tính mới.** Một máy tính thông báo rằng nó thuộc về máy tính chính của bạn chỉ được hiện dưới dạng một thẻ trong mục **Máy tính đang chờ được thêm**. Cho đến khi bạn kéo nó vào phần sắp xếp, máy tính chính không kết nối với nó, không gửi cho nó thao tác bàn phím hay chuột, văn bản bảng nhớ tạm hay thông báo tệp nào, và không cho nó thay đổi bảng nhớ tạm của máy tính chính.

![Cửa sổ của máy tính chính với một máy tính đã kết nối trên khung sắp xếp, và bên dưới là thẻ của hai máy mới đang chờ được thêm](/media/window-allow.en.webp)

**Một máy tính được điều khiển chỉ tự tham gia trong một trường hợp.** Nó chưa từng tham gia máy tính chính nào, và đã thấy đúng một máy tính chính kể từ lúc RoamKey khởi động. Trong mọi trường hợp khác, nó hỏi bạn, hoặc không làm gì. Một máy tính đã thuộc về một máy tính chính sẽ không bao giờ để máy tính chính khác điều khiển nó mà không có câu trả lời của bạn trên máy đó. Việc đổi máy tính chính được xử lý riêng: máy tính chính cũ thông báo qua kết nối được mã hóa của nó, chỉ tới các máy tính thuộc về nó, và một máy tính được điều khiển chỉ đi theo một máy tính chính mới nằm trong phần sắp xếp mà nó đã lưu.

Khi máy tính chính kết nối với một máy tính đã tham gia, nó kiểm tra xem dấu vân tay chứng chỉ có đúng là dấu vân tay mà máy tính đó đã thông báo không. Nếu không, máy tính chính đóng kết nối, ô hiện Ngoại tuyến, và một cảnh báo được ghi vào nhật ký.

## Những gì nó không bảo vệ

- **Thêm nhầm máy tính.** Tên và địa chỉ trên thẻ có thể bị làm giả. Dấu vân tay không thể làm giả, nhưng thẻ không hiển thị nó. Khi bạn đã thêm nó, máy tính đó nhận thao tác bàn phím và chuột của bạn và chia sẻ bảng nhớ tạm và tệp ngay lập tức, và nó có thể giữ con trỏ của bạn kẹt trên nó cho đến khi bạn nhấn phím tắt nhả hoặc đẩy ngược lại.
- **Một máy tính chính giả xuất hiện trước.** Một máy tính chưa từng tham gia máy tính chính nào sẽ tham gia máy tính chính duy nhất mà nó thấy. Nếu máy tính chính của kẻ tấn công xuất hiện trước máy của bạn, hoặc máy của bạn bị ngăn không xuất hiện, máy tính đó sẽ tham gia máy tính chính của kẻ tấn công. Thấy từ hai máy tính chính trở lên khiến nó hỏi thay vì tự tham gia, nhưng điều đó chỉ bảo vệ khi bạn để ý đến câu hỏi.
- **Sự can thiệp trên mạng không đáng tin.** Một thiết bị có thể làm một máy tính trông như ngoại tuyến, hoặc làm ngập mục **Máy tính đang chờ được thêm** bằng các thẻ. Đó là từ chối dịch vụ, không phải giành quyền điều khiển. Các kiểm tra trong RoamKey giảm thiệt hại; chúng không làm một mạng như vậy an toàn.
- **Các máy tính được thêm bằng địa chỉ IP.** Một kết nối như vậy không có dấu vân tay đã ghi, nên máy tính chính không kiểm tra máy nào đang trả lời, và nó kết nối mà không chờ bạn thêm.
- **Tấn công dựa trên thời gian.** Hiện chưa có biện pháp nào chống tấn công kênh kề thời gian (timing side-channel).

## Bạn có thể làm gì

- Chỉ dùng RoamKey trên mạng mà bạn tin tưởng.
- Chỉ thêm những máy tính bạn nhận ra. Nếu bạn không chắc, hãy đóng thẻ (**Không thêm**).
- Trên một máy tính không bao giờ nên tự tham gia một máy tính chính, hãy bật **Hỏi trước khi kết nối với máy tính chính** trong Cài đặt, ở mục Kết nối đến. Khi đó mọi máy tính chính mới đều được hỏi trước.
- Nếu bạn đã thêm nhầm một máy tính, hãy xóa nó trong Cài đặt, ở mục Kết nối đi. Xóa không phải vĩnh viễn: nếu thiết bị đó vẫn thông báo rằng nó thuộc về bạn, nó hiện lại trong mục **Máy tính đang chờ được thêm** khi bạn bấm **Tìm** hoặc đặt máy này làm máy tính chính lần nữa, và phải được thêm lại. Khởi động lại không đưa nó trở lại. Trên một máy tính được điều khiển, việc xóa một máy tính chính khỏi danh sách các máy tính đã cấp quyền đóng kết nối của nó ngay lập tức.

Các quy tắc đầy đủ nằm trong tài liệu: [Mã hóa](/docs/encryption/) và [Ai được điều khiển một máy tính](/docs/who-may-control/). Các câu trả lời ngắn cho những câu hỏi thường gặp nằm trong [Hỏi đáp](/faq/).
