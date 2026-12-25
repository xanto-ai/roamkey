---
title: "Sao chép và kéo tệp giữa máy Mac và máy tính Windows"
description: "Sao chép tệp trên một máy tính rồi dán sang máy khác, hoặc kéo chúng qua cạnh màn hình. Cách truyền hoạt động, tệp đến đâu, và các giới hạn."
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: "Tiêu đề của trang này về việc sao chép tệp, cạnh logo RoamKey trên nền tối"
product: 0.19.2
order: 7
guide: [copying-files]
related: [docs/clipboard-sync, docs/arranging-computers, docs/os-support]
---

Sao chép tệp hoặc thư mục trong Finder trên macOS hay trong File Explorer trên Windows, chuyển sang máy tính khác rồi dán. Tệp chỉ được gửi khi bạn dán. Bạn cũng có thể kéo chúng qua cạnh màn hình. Tính năng này hoạt động giữa các máy Mac và máy tính Windows. Trên Windows nó còn mới và cần được thử nghiệm thêm, còn Linux chưa hỗ trợ.

![Hai tệp sao chép trên một chiếc Mac xuất hiện trong thư mục trên một chiếc Mac khác sau khi dán](/media/files.en.webp)

## Sao chép và dán

Tệp và thư mục, một hay nhiều, dung lượng bao nhiêu cũng được, đều dán được trên máy tính khác. Việc sao chép chỉ thông báo danh sách tệp. Các byte được chuyển khi bạn nhấn **⌘V** (macOS) hoặc **Ctrl+V** (Windows) trên máy tính nhận.

Trên macOS, hãy nhấn ⌘V một lần trong cửa sổ Finder hoặc trên màn hình nền rồi tiếp tục làm việc khác. RoamKey hỏi Finder xem lúc đó đang mở thư mục nào, tải ở chế độ nền và đưa các tệp vào đó, dù mất bao lâu. Lần đầu tiên, macOS hỏi có cho phép RoamKey điều khiển Finder hay không. Nếu bạn không cho phép, việc dán trong Finder hoạt động như trong các ứng dụng khác, được mô tả bên dưới, chỉ khác là trong lần đầu này bạn phải nhấn ⌘V thêm một lần nữa. Bạn có thể thay đổi điều này sau trong Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Tự động hóa. Một cửa sổ Finder không hiển thị thư mục thật, như Gần đây, kết quả tìm kiếm hay một thẻ, không thể nhận tệp trực tiếp: dán ở đó cũng hoạt động như trong các ứng dụng khác.

Trong mọi ứng dụng khác trên macOS:

1. RoamKey giữ lại phím ⌘V và tải các tệp vào `~/Library/Caches/RoamKey/received/`.
2. Nó đặt chúng lên pasteboard dưới dạng URL tệp thông thường rồi chuyển tiếp ⌘V cho ứng dụng.
3. Nếu việc tải mất hơn 15 giây, RoamKey không tự động dán, vì lúc đó có thể bạn đang làm việc khác. Nó báo cho bạn khi các tệp đã sẵn sàng; hãy nhấn ⌘V lần nữa để dán.

Windows hoạt động tương tự với Ctrl+V. Các tệp được tải vào `%LOCALAPPDATA%\RoamKey\Cache\received\`, đặt lên bảng nhớ tạm dưới dạng danh sách tệp, rồi Ctrl+V được chuyển tiếp cho chương trình.

Trên Windows, một lần tải trên 50 MB hiện thông báo khi bắt đầu, và khi thất bại cũng vậy. Trên macOS, một cửa sổ nhỏ hiển thị cả hai; nó được mô tả trong phần tiếp theo. Các lỗi cũng được ghi vào nhật ký.

## Cửa sổ truyền tệp trên máy Mac

Một lượt truyền mất hơn một giây sẽ hiện trong một cửa sổ nhỏ ở góc trên bên phải màn hình của máy Mac nhận: thứ gì đang đến, từ máy tính nào, đã nhận được bao nhiêu, và một nút để hủy. Nhiều lượt truyền có thể chạy cùng lúc, mỗi lượt một dòng riêng; tối đa năm dòng được hiển thị, các lượt đang chạy đứng trước. Cửa sổ cho biết các tệp đã đi đâu rồi biến mất sau vài giây; một lỗi thì ở lại cho đến khi bạn đóng nó. Cửa sổ này thuộc về chính RoamKey, nên không phụ thuộc vào thiết lập thông báo của máy Mac.

![Cửa sổ nhỏ ở góc màn hình máy Mac: một lượt truyền đang chạy kèm thanh tiến trình, và một lượt đã xong](/media/window-transfer.en.webp)

Không bao giờ có nửa tệp nằm trong thư mục. Các tệp được gom trong bộ nhớ đệm riêng của RoamKey trước, rồi mới được chuyển vào thư mục, nên một lượt truyền bị hủy hay bị ngắt không để lại gì ở đó. Nếu trong lúc đó thư mục bị xóa hoặc đổi tên, hoặc ổ đĩa của nó bị đầy hay bị rút ra, các tệp được giữ trong `~/Library/Caches/RoamKey/drops/` trong một ngày, và cửa sổ cho biết điều đó. Với thư mục trên ổ đĩa khác, ổ đĩa khởi động cũng cần đủ dung lượng trống, và các tệp được sao chép thêm một lần nữa ở bước cuối.

## Các công tắc cho tệp

Việc sao chép tệp và kéo chúng qua cạnh màn hình do hai công tắc cho mỗi cặp máy tính quản lý: **Gửi tệp** (`file_send`) và **Nhận tệp** (`file_receive`). Chúng độc lập với các công tắc của văn bản bảng nhớ tạm; xem [Mỗi chiều một công tắc](/docs/clipboard-sync/#one-switch-for-each-direction).

![Bốn công tắc chia sẻ của một kết nối trong cửa sổ Cài đặt: hai cho bảng nhớ tạm và hai cho tệp, tất cả đều đã bật](/media/window-sharing.en.webp)

Tệp đi cùng đường với văn bản. Điều này gồm cả trường hợp máy tính chính chuyển tiếp giữa hai máy tính được điều khiển.

## Việc truyền hoạt động thế nào

- **Phím tắt.** Chỉ ⌘V (macOS) hoặc Ctrl+V (Windows) thuần mới bị giữ lại. ⌘⇧V, Ctrl+Shift+V và Edit → Paste trong menu hoạt động như bình thường.
- **Đường truyền.** Tệp đi qua TLS trên TCP, cùng số cổng với lưu lượng nhập UDP (mặc định `4252`). Máy tính gọi kết nối nhập cũng mở kết nối TCP, nên không cần ghép đôi thêm. Kết nối được xác thực bằng chính các chứng chỉ đó; chứng chỉ máy chủ phải khớp với chứng chỉ thấy được trên phiên nhập đang hoạt động.
- **Chuyển tiếp.** Một máy tính ở giữa truyền tệp thẳng qua và không ghi chúng lên đĩa của nó.
- **Dung lượng.** Tệp được truyền theo từng khối, nên dung lượng không ảnh hưởng đến mức dùng bộ nhớ. Việc truyền chạy trên các luồng riêng, nên thao tác nhập vẫn phản hồi tốt khi sao chép lớn.
- **Tệp đã nhận.** Hai lần tải gần nhất nằm lại trong bộ nhớ đệm cho đến khi khởi động lại, nên dán lại cùng các tệp đó không phải tải lần thứ hai. Dán trong Finder trên macOS không để lại gì trong bộ nhớ đệm và lần sau sẽ tải lại.
- **Tình trạng sẵn có.** Máy tính nguồn phải vẫn đang kết nối và vẫn giữ các tệp đã sao chép khi bạn dán.

## Những máy tính nào tham gia được

macOS và Windows có tính năng truyền tệp, ở mọi tổ hợp. Máy tính kia thông báo điều này khi kết nối. Linux không tham gia việc chào tệp hay kéo tệp, và máy tính Windows chạy phiên bản trước tính năng này cũng vậy. Bàn phím, chuột và bảng nhớ tạm văn bản vẫn hoạt động bình thường với chúng.

Với một máy tính như vậy, cửa sổ cài đặt làm xám **Gửi tệp** và **Nhận tệp** và ghi “Máy tính đó chưa hỗ trợ truyền tệp”, hoặc “Máy tính này chưa hỗ trợ truyền tệp” khi chính máy này là máy không làm được. Giá trị của các công tắc không bị thay đổi.

Nếu bạn kéo tệp tới một máy tính không nhận được chúng, bạn sẽ có một thông báo (thông báo macOS, hoặc bong bóng ở khay trên Windows). Nếu một máy tính thông báo đã sao chép tệp tới một máy tính không nhận được tệp, một ghi chú hiện trong cửa sổ cài đặt.

## Kéo tệp qua cạnh màn hình

Sao chép và kéo tệp trên Windows còn mới. Bản thân việc truyền tệp đã được kiểm tra giữa một máy Mac và một máy tính Windows, nhưng việc sao chép, kéo và dán chưa được kiểm tra từ đầu đến cuối trên màn hình nền Windows thật. Hãy chuẩn bị gặp những chỗ chưa mượt, và xin [báo lại những gì bạn gặp](https://github.com/xanto-ai/roamkey/issues).

Trên Windows, hãy chọn tệp hoặc thư mục trong File Explorer hoặc trên màn hình nền, giữ nút trái và vượt qua cạnh màn hình đã cấu hình. Một biểu tượng nhỏ kèm tên và số lượng đi theo con trỏ trên máy tính kia. Thả trên cửa sổ File Explorer hoặc màn hình nền thì các tệp được sao chép vào đó. Nhấn Esc trước khi thả để hủy. Các tệp nguồn ở nguyên chỗ, và bảng nhớ tạm không bị động tới.

Trên máy Mac, việc kéo hoạt động tương tự. Hãy thả trên cửa sổ Finder, biểu tượng thư mục hoặc màn hình nền rồi tiếp tục công việc. Bấm chuột, gõ phím, cuộn, chuyển ứng dụng hay đóng cửa sổ đều không ảnh hưởng: các tệp hiện ra ở đó khi đã nhận đủ. Tên đã tồn tại sẽ được thêm số. Một cửa sổ Finder không hiển thị thư mục thật, như Gần đây, kết quả tìm kiếm hay một thẻ, không nhận được thao tác thả: khi đó các tệp ở lại trong thư mục nhận (`~/Library/Caches/RoamKey/drops/`) trong một ngày.

![Các tệp được thả vào một thư mục, công việc tiếp tục ở chỗ khác, và các tệp hiện ra trong thư mục khi đã nhận đủ](/media/files-background.webp)

Việc kéo hoạt động theo cả hai chiều, giữa Windows và macOS và giữa hai máy tính Windows.

![Giữa hai máy Mac: một tệp được kéo từ thư mục qua cạnh màn hình rồi thả vào một thư mục trên máy tính kia; tệp gốc vẫn ở nguyên chỗ cũ](/media/drag-file.webp)

## Thả vào cửa sổ chương trình

Thả vào cửa sổ chương trình, chẳng hạn vùng tải lên của trình duyệt hay cửa sổ trò chuyện, là **thử nghiệm**, trên cả macOS lẫn Windows. Chương trình cần các tệp hoàn chỉnh, nên RoamKey bàn giao chúng khi tất cả đã đến. Một cú bấm, lần nhấn phím hay cuộn mới trước lúc đó sẽ hủy việc bàn giao. Trên Windows, một cửa sổ khác ở phía trước hoặc con trỏ đã di chuyển đi quá vài pixel cũng hủy việc này, nên hãy giữ cửa sổ và con trỏ ở nơi bạn thả. Trên macOS, có thể di chuyển con trỏ đi sau khi thả, nhưng chỗ bạn thả phải luôn nhìn thấy được: nếu có cửa sổ khác che chỗ đó vào lúc các tệp đã đến, việc bàn giao cũng bị hủy.

Sau một lần bàn giao bị hủy, các tệp được giữ trong một ngày. Trên macOS, chúng nằm trong `~/Library/Caches/RoamKey/drops/`, và cửa sổ truyền tệp cho phép hiển thị chúng trong Finder. Trên Windows, chúng nằm trong `%LOCALAPPDATA%\RoamKey\Cache\drops\` và hiện trong File Explorer. Trên Windows, điều tương tự xảy ra khi bạn thả trên thanh tác vụ hoặc nơi khác không nhận được tệp. Các chương trình chạy với quyền quản trị cũng không thả vào được.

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
