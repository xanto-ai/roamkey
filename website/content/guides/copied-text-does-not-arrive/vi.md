---
title: "Vì sao văn bản tôi sao chép không đến máy tính kia?"
description: "Khi văn bản đã sao chép không đến máy tính kia: một phép thử ngắn, rồi từng nguyên nhân một, từ các công tắc và ứng dụng bị loại trừ đến văn bản dài và cổng TCP."
author: team
published: 2026-12-29
updated: 2026-12-29
coverAlt: "Tiêu đề của hướng dẫn này cạnh logo RoamKey"
topic: t010
product: 0.19.2
related: [docs/clipboard-sync, guides/copy-and-paste-between-computers, guides/computers-cannot-connect]
---

Thường là do một trong các lý do sau: các máy tính không kết nối lúc bạn sao chép, một công tắc bảng nhớ tạm đang tắt trên một trong hai máy, ứng dụng nằm trong danh sách ứng dụng bị loại trừ, hoặc văn bản dài và cần thêm điều kiện. Trước tiên hãy sao chép lại một dòng ngắn. Việc nó có đến hay không cho bạn biết cần xem ở đâu.

## Bắt đầu bằng một dòng ngắn

Mở một trình soạn thảo văn bản thuần, sao chép vài từ, di chuyển con trỏ sang máy tính kia và dán ở đó.

![Một dòng văn bản sao chép trên một chiếc Mac được dán vào một tin nhắn trên máy tính Windows](/media/clipboard.en.webp)

| Điều xảy ra | Cần xem ở đâu |
| --- | --- |
| Dòng ngắn đến nơi, và văn bản của bạn cũng đến khi bạn sao chép lại | Lần sao chép đầu quá sớm. Xem “Sao chép quá sớm” |
| Dòng ngắn đến nơi, văn bản dài thì không | Xem “Văn bản dài” |
| Dòng ngắn đến nơi, nội dung sao chép từ một ứng dụng nhất định thì không | Xem “Ứng dụng bị loại trừ” và “Đó không phải văn bản thuần” |
| Chỉ đến theo một chiều | Xem “Một công tắc đang tắt” |
| Không có gì đến theo cả hai chiều | Xem “Các máy tính không kết nối”, rồi “Một công tắc đang tắt” |

## Các máy tính không kết nối

Văn bản chỉ đi giữa các máy tính đã kết nối. Hãy nhìn vào cửa sổ máy tính chính: ô của máy tính kia phải ghi “Đã kết nối”. Nếu ô ghi “Đang kết nối…”, “Đã ngắt kết nối” hoặc “Ngoại tuyến”, hãy giải quyết việc đó trước; các bước nằm trong [Các máy tính không tìm thấy nhau hoặc không kết nối](/guides/computers-cannot-connect/).

![Cửa sổ của máy tính chính với bốn máy tính xung quanh nó: một máy đã kết nối, một máy đang kết nối, một máy đã ngắt kết nối và một máy ngoại tuyến](/media/window-offline.en.webp)

Một máy tính vẫn đang chờ dưới dạng thẻ trong mục **Máy tính đang chờ được thêm** cũng không nhận được văn bản, và máy tính chính bỏ qua những gì được sao chép trên đó. Hãy kéo thẻ vào phần sắp xếp.

Khi bạn sao chép giữa hai máy tính được điều khiển, văn bản đi qua máy tính chính. Cả hai đều phải kết nối với máy tính chính.

## Sao chép quá sớm

RoamKey không gửi bù những gì nó đã bỏ lỡ. Phải sao chép lại văn bản trong các trường hợp sau:

- Bạn đã sao chép nó trước khi thêm máy tính kia.
- Bạn đã sao chép nó lúc máy tính kia đang ngủ, ngoại tuyến hoặc bị ngắt kết nối. Một lần sao chép như vậy không được giữ lại cho sau, theo cả hai chiều.
- Bạn đã sao chép hai thứ gần như cùng lúc. RoamKey xem bảng nhớ tạm theo từng khoảng thời gian, và hai lần sao chép rất nhanh có thể bị tính là một.

**Hãy sao chép thứ khác xen vào giữa.** RoamKey không gửi cùng một văn bản ngắn hai lần liên tiếp, kể cả khi lần đầu chưa bao giờ đến nơi. Hãy sao chép một từ bất kỳ khác trước, chờ một giây, rồi sao chép lại văn bản của bạn. Điều này áp dụng cho mọi chỗ ghi “sao chép lại” trên trang này.

Có một trường hợp đặc biệt. Nếu máy tính chính đã tự kết nối với một máy tính ở phiên bản cũ, phiên bản chưa hỏi về máy tính mới, thì máy tính đó không nhận được văn bản cho đến khi bạn đã di chuyển con trỏ sang nó một lần.

## Một công tắc đang tắt

Mỗi chiều có công tắc riêng, và cả hai máy tính đều phải cho phép. Chỉ một công tắc tắt, ở bên nào cũng vậy, là chiều đó dừng lại, còn chiều kia vẫn hoạt động.

![Hai máy tính với một công tắc cho mỗi chiều của bảng nhớ tạm: khi tắt một công tắc, nội dung sao chép dừng lại trước một rào chắn, còn chiều kia vẫn mở](/media/clipboard-direction.webp)

Đây là các công tắc khi một máy tính là máy tính chính và điều khiển máy kia:

| Chiều | Trên máy tính chính | Trên máy tính được điều khiển |
| --- | --- | --- |
| Từ máy tính chính sang máy tính được điều khiển | **Chia sẻ bảng nhớ tạm với máy tính đó** | **Nhận bảng nhớ tạm từ máy tính đó** |
| Từ máy tính được điều khiển sang máy tính chính | **Nhận bảng nhớ tạm từ máy tính đó** | **Gửi lại bảng nhớ tạm cho máy tính đó** |

1. Trên máy tính chính, mở menu trên ô của máy tính và chọn **Chi tiết…**. Cài đặt mở ra với dòng của máy tính đó được mở rộng.
2. Trên máy tính được điều khiển, mở **Cài đặt** và mở rộng dòng của máy tính chính ở mục Kết nối đến.
3. Bật những công tắc còn thiếu. Thay đổi có hiệu lực ngay. Sau đó sao chép một từ khác, rồi sao chép lại văn bản của bạn.

Các kết nối mới bắt đầu với tất cả công tắc này được bật. Vẫn có ba điều có thể khiến chúng tắt: ai đó đã tắt chúng, kết nối có từ phiên bản trước 0.18.0, hoặc mục trong `config.toml` được viết bằng tay. Trong một mục như vậy, khóa bảng nhớ tạm bị thiếu được tính là tắt. Các khóa được liệt kê trong [Mặc định chia sẻ](/docs/configuration/#sharing-defaults).

Các công tắc **Gửi tệp** và **Nhận tệp** không ảnh hưởng đến văn bản.

## Ứng dụng bị loại trừ

RoamKey có thể giữ nội dung sao chép từ các ứng dụng được chọn ở lại máy tính nơi chúng được sao chép. Nó kiểm tra ứng dụng nào đang ở phía trước vào lúc bạn sao chép.

1. Trên máy tính nơi bạn đã sao chép, mở **Cài đặt**.
2. Ở mục Quyền riêng tư của bảng nhớ tạm, chọn **Quản lý**.
3. Nếu ứng dụng có trong danh sách mà không nên có, hãy xóa nó khỏi đó. Sau đó sao chép một từ khác, rồi sao chép lại văn bản của bạn. Danh sách này chỉ thuộc về máy tính này; máy tính kia có danh sách riêng.

Trên máy Mac còn có một lý do thứ hai. Nhiều trình quản lý mật khẩu đánh dấu các lần sao chép của chúng là ẩn, và RoamKey không bao giờ gửi chúng, kể cả khi ứng dụng không có trong danh sách. Đây là chủ ý, và không có gì cần sửa. Dấu này là [một quy ước giữa các ứng dụng Mac](https://nspasteboard.org/).

## Văn bản dài

Văn bản dài hơn vài kilobyte đi theo đường khác: máy tính kia lấy nó về qua kết nối TCP được mã hóa mà tệp cũng sử dụng. Văn bản ngắn không cần những thứ đó, vì vậy một dòng ngắn có thể đến nơi trong khi một tài liệu dài thì không. Hãy kiểm tra ba điều.

- **Phiên bản.** Cả hai máy tính đều cần RoamKey 0.19.2 trở lên. Trước đó, văn bản dài bị mất mà không có thông báo nào.
- **Cổng TCP.** TCP dùng cùng số với cổng UDP cho bàn phím và chuột, là 4252 trừ khi bạn đã đổi. Nếu tường lửa chỉ mở UDP thì con trỏ và văn bản ngắn hoạt động còn văn bản dài thì không. Cổng này phải được mở trên máy tính được điều khiển, cho cả hai chiều. Trên Windows, quy tắc mà RoamKey thêm vào cũng bao gồm TCP. Trên Linux, `sudo roamkey firewall` chỉ mở UDP, nên hãy tự cho phép cổng TCP. Xem [Tường lửa và cổng](/docs/command-line/#firewall-and-ports).
- **Kích thước.** Một lần sao chép có thể chứa tối đa 100 MiB văn bản. Dài hơn thì không được gửi. Hãy lưu nó thành tệp; giữa máy Mac và máy tính Windows, bạn có thể [sao chép tệp đó](/docs/copying-files/) thay cho văn bản.

Các thông báo giúp phân biệt những trường hợp này. Không thông báo nào nhắc đến cổng TCP, và nếu máy tính nơi bạn sao chép là máy có phiên bản cũ thì không có gì hiện ra.

| Thông báo | Hiện ở đâu | Cần làm gì |
| --- | --- | --- |
| “Văn bản này quá dài nên không sao chép sang các máy tính khác được” | Nơi bạn đã sao chép | Lưu văn bản thành tệp |
| “cần phiên bản RoamKey mới hơn để nhận văn bản dài” | Nơi bạn đã sao chép | Cập nhật RoamKey trên máy tính được nêu tên |
| “không đến được. Hãy sao chép lại.” | Nơi bạn muốn dán | Sao chép lại; nếu thông báo lại hiện ra, hãy kiểm tra cổng TCP |
| “Đang nhận văn bản dài từ” | Nơi bạn muốn dán | Chờ. Tiếp theo sẽ là “Văn bản dài đã đến. Bây giờ bạn có thể dán.” hoặc thông báo rằng văn bản không đến được |

Giữa hai máy tính được điều khiển, mọi thông báo trừ thông báo đầu tiên có thể hiện trên máy tính chính thay vào đó. Trên Windows và Linux, các thông báo này chỉ hiện khi tiến trình cửa sổ RoamKey đang chạy, không hiện khi chỉ có dịch vụ nền chạy.

Văn bản dài còn mới và đến nay chỉ được kiểm tra trên macOS, chưa được kiểm tra trên máy tính Windows hay Linux thật. Linux có một số giới hạn riêng: ở đó, cùng một văn bản dài cũng không được gửi hai lần liên tiếp, và dưới X11 một số chương trình có thể không dán được văn bản rất dài. Xem [Văn bản dài](/docs/clipboard-sync/#long-text).

## Đó không phải văn bản thuần

RoamKey đồng bộ văn bản thuần, và tệp giữa máy Mac và máy tính Windows. Hình ảnh, ảnh chụp màn hình và định dạng không được đồng bộ. Để gửi một hình ảnh giữa máy Mac và máy tính Windows, hãy lưu nó trước, rồi sao chép tệp đã lưu trong Finder hoặc File Explorer.

## Nếu vẫn không đến

Hãy ghi lại bạn dùng những hệ điều hành nào, phiên bản trên từng máy, chiều nào không hoạt động, và một dòng ngắn có đến được không. RoamKey giữ nhật ký trên mỗi máy tính; [Dòng lệnh](/docs/command-line/) cho biết nó nằm ở đâu. Với những chi tiết này, hãy [mở một issue trên GitHub](https://github.com/xanto-ai/roamkey/issues). Đừng kèm văn bản bạn đã sao chép nếu nó là riêng tư.
