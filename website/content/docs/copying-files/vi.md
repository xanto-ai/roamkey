---
title: "Sao chép và kéo tệp giữa máy Mac và máy tính Windows"
description: "Sao chép tệp trên một máy tính rồi dán sang máy khác, hoặc kéo chúng qua cạnh màn hình. Cách truyền hoạt động, tệp đến đâu, và các giới hạn."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về việc sao chép tệp, cạnh logo RoamKey trên nền tối"
product: 0.19.0
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Sao chép tệp hoặc thư mục trong Finder trên macOS hay trong File Explorer trên Windows, chuyển sang máy tính khác rồi dán. Tệp chỉ được gửi khi bạn dán. Bạn cũng có thể kéo chúng qua cạnh màn hình. Tính năng này hoạt động giữa các máy Mac và máy tính Windows. Trên Windows nó còn mới và cần được thử nghiệm thêm, còn Linux chưa hỗ trợ.

![Hai tệp sao chép trên một chiếc Mac xuất hiện trong thư mục trên một chiếc Mac khác sau khi dán](/media/files.en.webp)

## Sao chép và dán

Tệp và thư mục, một hay nhiều, dung lượng bao nhiêu cũng được, đều dán được trên máy tính khác. Việc sao chép chỉ thông báo danh sách tệp. Các byte được chuyển khi bạn nhấn **⌘V** (macOS) hoặc **Ctrl+V** (Windows) trên máy tính nhận.

Trên macOS:

1. RoamKey giữ lại phím ⌘V và tải các tệp vào `~/Library/Caches/RoamKey/received/`.
2. Nó đặt chúng lên pasteboard dưới dạng URL tệp thông thường rồi chuyển tiếp ⌘V cho ứng dụng. Finder, hoặc bất kỳ ứng dụng nào nhận tệp được dán, sao chép chúng tới đích.
3. Nếu việc tải mất hơn 15 giây, RoamKey không tự động dán. Nó hiện một thông báo; hãy nhấn ⌘V lần nữa để dán.

Windows hoạt động tương tự với Ctrl+V. Các tệp được tải vào `%LOCALAPPDATA%\RoamKey\Cache\received\`, đặt lên bảng nhớ tạm dưới dạng danh sách tệp, rồi Ctrl+V được chuyển tiếp cho chương trình.

Một lần tải trên 50 MB hiện thông báo khi bắt đầu. Các lỗi cũng hiện thông báo và được ghi vào nhật ký.

## Các công tắc cho tệp

Việc sao chép tệp và kéo chúng qua cạnh màn hình do hai công tắc cho mỗi cặp máy tính quản lý: **Gửi tệp** (`file_send`) và **Nhận tệp** (`file_receive`). Chúng độc lập với các công tắc của văn bản bảng nhớ tạm; xem [Mỗi chiều một công tắc](/docs/clipboard-sync/#one-switch-for-each-direction).

![Bốn công tắc chia sẻ của một kết nối trong cửa sổ Cài đặt: hai cho bảng nhớ tạm và hai cho tệp, tất cả đều đã bật](/media/window-sharing.en.webp)

Tệp đi cùng đường với văn bản. Điều này gồm cả trường hợp máy tính chính chuyển tiếp giữa hai máy tính được điều khiển.

## Việc truyền hoạt động thế nào

- **Phím tắt.** Chỉ ⌘V (macOS) hoặc Ctrl+V (Windows) thuần mới bị giữ lại. ⌘⇧V, Ctrl+Shift+V và Edit → Paste trong menu hoạt động như bình thường.
- **Đường truyền.** Tệp đi qua TLS trên TCP, cùng số cổng với lưu lượng nhập UDP (mặc định `4252`). Máy tính gọi kết nối nhập cũng mở kết nối TCP, nên không cần ghép đôi thêm. Kết nối được xác thực bằng chính các chứng chỉ đó; chứng chỉ máy chủ phải khớp với chứng chỉ thấy được trên phiên nhập đang hoạt động.
- **Chuyển tiếp.** Một máy tính ở giữa truyền tệp thẳng qua và không ghi chúng lên đĩa của nó.
- **Dung lượng.** Tệp được truyền theo từng khối, nên dung lượng không ảnh hưởng đến mức dùng bộ nhớ. Việc truyền chạy trên các luồng riêng, nên thao tác nhập vẫn phản hồi tốt khi sao chép lớn.
- **Tệp đã nhận.** Hai lần tải gần nhất nằm lại trong bộ nhớ đệm cho đến khi khởi động lại, nên dán lại cùng các tệp đó không phải tải lần thứ hai.
- **Tình trạng sẵn có.** Máy tính nguồn phải vẫn đang kết nối và vẫn giữ các tệp đã sao chép khi bạn dán.

## Những máy tính nào tham gia được

macOS và Windows có tính năng truyền tệp, ở mọi tổ hợp. Máy tính kia thông báo điều này khi kết nối. Linux không tham gia việc chào tệp hay kéo tệp, và máy tính Windows chạy phiên bản trước tính năng này cũng vậy. Bàn phím, chuột và bảng nhớ tạm văn bản vẫn hoạt động bình thường với chúng.

Với một máy tính như vậy, cửa sổ cài đặt làm xám **Gửi tệp** và **Nhận tệp** và ghi “Máy tính đó chưa hỗ trợ truyền tệp”, hoặc “Máy tính này chưa hỗ trợ truyền tệp” khi chính máy này là máy không làm được. Giá trị của các công tắc không bị thay đổi.

Nếu bạn kéo tệp tới một máy tính không nhận được chúng, bạn sẽ có một thông báo (thông báo macOS, hoặc bong bóng ở khay trên Windows). Nếu một máy tính thông báo đã sao chép tệp tới một máy tính không nhận được tệp, một ghi chú hiện trong cửa sổ cài đặt.

## Kéo tệp qua cạnh màn hình

Sao chép và kéo tệp trên Windows còn mới và cần được thử nghiệm thêm. Hãy chuẩn bị gặp những chỗ chưa mượt, và xin [báo lại những gì bạn gặp](https://github.com/xanto-ai/roamkey/issues).

Trên Windows, hãy chọn tệp hoặc thư mục trong File Explorer hoặc trên màn hình nền, giữ nút trái và vượt qua cạnh màn hình đã cấu hình. Một biểu tượng nhỏ kèm tên và số lượng đi theo con trỏ trên máy tính kia. Thả trên cửa sổ File Explorer hoặc màn hình nền thì các tệp được sao chép vào đó. Nhấn Esc trước khi thả để hủy. Các tệp nguồn ở nguyên chỗ, và bảng nhớ tạm không bị động tới.

![Giữa hai máy Mac: một tệp được kéo từ thư mục qua cạnh màn hình rồi thả vào một thư mục trên máy tính kia; tệp gốc vẫn ở nguyên chỗ cũ](/media/drag-file.webp)

Việc kéo hoạt động theo cả hai chiều, giữa Windows và macOS và giữa hai máy tính Windows.

## Thả vào cửa sổ chương trình trên Windows

Thả vào cửa sổ chương trình, chẳng hạn vùng tải lên của trình duyệt hay cửa sổ trò chuyện, là **thử nghiệm**. RoamKey bàn giao các tệp khi tất cả đã đến. Hãy giữ cửa sổ và con trỏ ở nơi bạn thả, trong phạm vi vài pixel. Một cú bấm, lần nhấn phím hay cuộn mới, một cửa sổ khác ở phía trước, hoặc con trỏ đã di chuyển đi đều hủy việc bàn giao. Trên macOS, có thể di chuyển con trỏ đi sau khi thả; trên Windows thì không.

Sau một lần bàn giao bị hủy, các tệp được giữ trong `%LOCALAPPDATA%\RoamKey\Cache\drops\` và hiện trong File Explorer. Các thư mục ở đó được dọn sau một ngày. Điều tương tự xảy ra khi bạn thả trên thanh tác vụ hoặc nơi khác không nhận được tệp. Các chương trình chạy với quyền quản trị cũng không thả vào được.

## Tên tệp và liên kết trên Windows

- **Tên tệp.** Những tên mà Windows không cho phép được đổi khi đến: các ký tự bị cấm thành `_`, các tên dành riêng như `CON` được thêm `_`, dấu cách và dấu chấm ở cuối bị bỏ, và tên quá dài được rút ngắn. Một tên đã tồn tại được thêm số (`report (1).txt`). Một thông báo liệt kê những gì đã được đổi tên. Nếu đường dẫn cuối cùng dài hơn 259 ký tự, việc truyền thất bại và báo như vậy.
- **Liên kết tượng trưng** và junction không được truyền. Một thư mục được kéo mà chứa liên kết sẽ không được truyền chút nào, và một thông báo nêu lý do. Khi dán, các liên kết bị bỏ ra và phần còn lại đến nơi kèm một thông báo.

## Giới hạn trên Windows

- **Thông báo cần cửa sổ hoặc biểu tượng ở khay.** Thông báo Windows là bong bóng ở khay do ứng dụng RoamKey hiển thị. Khi chỉ có dịch vụ nền đang chạy (`roamkey daemon`) chúng không hiện; nhật ký chỉ ghi rằng một thông báo không được hiển thị, mà không có nội dung của nó.
- **Truy cập thư mục được kiểm soát.** Nếu *Truy cập thư mục được kiểm soát* trong Bảo mật Windows được bật (mặc định tắt), Windows có thể chặn RoamKey ghi vào Desktop hoặc Documents và hiện lời nhắc riêng của nó. Điều này chưa được kiểm tra.
- **Thẻ File Explorer và các vị trí đặc biệt.** Thả vào cửa sổ File Explorer có thẻ (Windows 11) chỉ hoạt động khi RoamKey biết được thẻ nào nằm dưới con trỏ. Nếu không biết, hoặc nếu cửa sổ hiện Home, This PC, một thư viện, Thùng rác, kết quả tìm kiếm hay bên trong một tệp zip, các tệp đi vào thư mục nhận (`%LOCALAPPDATA%\RoamKey\Cache\drops\`) và hiện trong File Explorer. Thả trên biểu tượng thư mục con thì các tệp đi vào thư mục mà cửa sổ đang hiển thị, không phải vào thư mục con. Các biểu tượng thả trên màn hình nền do Windows đặt, không phải tại vị trí con trỏ.
- **Các lần thả lớn** hiện thông báo “đang nhận” khi đã đến 50 MB, mà không có tổng dung lượng.

## Giới hạn trên mọi hệ điều hành

- **Không nằm cạnh máy tính chính.** Kéo tệp từ một máy tính được điều khiển không nằm cạnh máy tính chính về phía máy tính chính không được hỗ trợ, vì con trỏ sẽ phải đi qua một máy tính được điều khiển khác. Hãy dùng sao chép và dán. Hai giới hạn khác của việc kéo nằm trong [Sắp xếp các máy tính](/docs/arranging-computers/#limits).
- **Dữ liệu đầu tiên chậm.** Một lần truyền không nhận được gì trong 30 giây bị coi là mất kết nối; điều này cũng áp dụng giữa các máy Mac. Dữ liệu đầu tiên của một lần truyền có thể mất tới 2 phút, để hệ thống có thời gian hỏi quyền truy cập. Các tệp chỉ có trên đám mây (OneDrive, iCloud) và mất nhiều thời gian hơn thế để hệ thống tải xuống có thể bị báo là mất kết nối.
- **Văn bản.** Các giới hạn của văn bản bảng nhớ tạm nằm trong [Đồng bộ bảng nhớ tạm hoạt động thế nào](/docs/clipboard-sync/#limits).
