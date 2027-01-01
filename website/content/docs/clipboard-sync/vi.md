---
title: "Đồng bộ bảng nhớ tạm giữa các máy tính hoạt động thế nào"
description: "Đồng bộ bảng nhớ tạm của RoamKey gửi những gì, công tắc cho từng chiều và từng máy tính, cách loại trình quản lý mật khẩu ra khỏi đó, và các giới hạn."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về đồng bộ bảng nhớ tạm, cạnh logo RoamKey trên nền tối"
product: 0.19.5
order: 6
guide: [clipboard-sync]
related: [docs/copying-files, docs/configuration, docs/encryption]
---

Sao chép văn bản trên một máy tính rồi dán trên máy khác: RoamKey đồng bộ bảng nhớ tạm theo cả hai chiều giữa các máy tính đã kết nối. Nó áp dụng cho văn bản thuần tối đa 100 MiB mỗi lần sao chép, và trên macOS và Windows còn cho cả tệp và thư mục. Các kết nối mới được bật sẵn, và mỗi chiều có thể được tắt riêng cho từng cặp máy tính.

![Văn bản sao chép trên một chiếc Mac được dán vào một cửa sổ trên máy tính Windows](/media/clipboard.en.webp)

## Những gì được đồng bộ

- **Văn bản** trên macOS, Windows và Linux. Nó được gửi ngay khi bạn sao chép.
- **Tệp và thư mục** trên macOS và Windows. Chúng chỉ được gửi khi bạn dán; xem [Sao chép và kéo tệp](/docs/copying-files/).

Văn bản trong bảng nhớ tạm cũng đến được các máy tính không nằm cạnh máy tính chính trong phần sắp xếp. Một máy tính vẫn đang chờ được thêm thì không nhận được gì; xem [Thêm một máy tính](/docs/adding-a-computer/).

## Mỗi chiều một công tắc

Mỗi chiều được kiểm soát riêng, và cả hai đầu đều phải cho phép thì văn bản bảng nhớ tạm mới đi theo chiều đó.

| Chiều | Khóa trong `config.toml` | Ở đâu | Trong cửa sổ cài đặt |
| --- | --- | --- | --- |
| Đi | `clipboard_send` | mỗi mục `[[clients]]` | **Chia sẻ bảng nhớ tạm với máy tính đó** |
| Đến | `clipboard_receive` | mỗi mục `[authorized_fingerprints]` | **Nhận bảng nhớ tạm từ máy tính đó** |

Khi `clipboard_send` bật, những gì bạn sao chép trên máy này được gửi tới máy tính kia. Khi `clipboard_receive` bật, văn bản bảng nhớ tạm từ máy tính kia được áp dụng vào bảng nhớ tạm của máy này.

![Mỗi chiều của bảng nhớ tạm có công tắc riêng: khi tắt một chiều, nội dung sao chép ngừng đi theo chiều đó nhưng vẫn đến được theo chiều kia](/media/clipboard-direction.webp)

Tệp có cặp công tắc riêng, `file_send` và `file_receive`, ở cùng hai chỗ. Văn bản được xét theo các khóa `clipboard_*` và tệp theo các khóa `file_*`, nên tắt tệp vẫn để đồng bộ văn bản chạy, và ngược lại. Cả hai đầu đều được kiểm tra theo từng chiều.

Trong `config.toml` viết bằng tay, khóa bảng nhớ tạm bị thiếu được tính là tắt, còn khóa tệp bị thiếu thì theo khóa bảng nhớ tạm. Mặc định của các kết nối mới nằm trong [Mặc định chia sẻ](/docs/configuration/#sharing-defaults).

## Bảng nhớ tạm từ một máy tính được điều khiển

Một máy tính chỉ được điều khiển không có mục `[[clients]]` cho máy tính điều khiển nó. Nó vẫn gửi được bảng nhớ tạm của mình: các lần sao chép đi ngược qua kết nối đến sẵn có của máy điều khiển. Nhờ vậy một máy tính ở giữa có thể điều khiển các máy khác, và bạn không phải cấu hình mọi máy tính làm máy khách của mọi máy khác. Cả hai đầu đều cho phép:

- **Máy tính được điều khiển**: `clipboard_send = true` trong mục `[authorized_fingerprints]` của máy điều khiển (trong cửa sổ cài đặt: **Gửi lại bảng nhớ tạm cho máy tính đó**).
- **Máy điều khiển**: `clipboard_receive = true` trong mục `[[clients]]` của máy tính đó (trong cửa sổ cài đặt: **Nhận bảng nhớ tạm từ máy tính đó**).

```toml
# on the controlled device
[authorized_fingerprints."<controller fingerprint>"]
description = "center"
clipboard_receive = true   # controller → this device
clipboard_send = true      # this device → controller
file_receive = true        # files: controller → this device
file_send = true           # files: this device → controller

# on the controller
[[clients]]
hostname = "studio-mac.local"
position = "right"
clipboard_send = true      # controller → device
clipboard_receive = true   # device → controller
file_send = true           # files: controller → device
file_receive = true        # files: device → controller
```

Máy điều khiển áp dụng văn bản và chuyển tiếp nó tới các máy bảng nhớ tạm khác của nó, nên cuối cùng mọi máy tính có cùng một bảng nhớ tạm. Các lần sao chép trên máy được điều khiển chỉ được gửi khi máy điều khiển đang kết nối. Một lần sao chép thực hiện lúc đang ngắt kết nối sẽ không được xếp hàng chờ.

## Loại ứng dụng ra khỏi bảng nhớ tạm

Danh sách loại trừ đánh dấu các ứng dụng mà nội dung bảng nhớ tạm không bao giờ được gửi đi, như trình quản lý mật khẩu, trình soạn thảo nhạy cảm hoặc Apple Messages. RoamKey kiểm tra ứng dụng đang ở phía trước vào lúc sao chép.

Trong cửa sổ cài đặt, hãy mở **Quyền riêng tư của bảng nhớ tạm → Quản lý**. Ở đó có bộ chọn tìm kiếm được gồm các ứng dụng đang chạy trên máy tính này, kèm tên và biểu tượng, và danh sách các ứng dụng đang bị loại trừ, mỗi ứng dụng xóa được bằng một cú bấm.

![Cửa sổ “Quyền riêng tư của bảng nhớ tạm” với hai ứng dụng bị loại trừ và bộ chọn để thêm ứng dụng khác](/media/window-clipboard-privacy.en.webp)

Trong `config.toml`, danh sách là `clipboard_suppress_apps`, với mỗi hệ điều hành một ô:

```toml
[clipboard_suppress_apps]
macos = ["com.1password.1password", "com.apple.MobileSMS"]
windows = ["1Password.exe"]
linux_wayland = ["org.keepassxc.KeePassXC"]
linux_x11 = ["KeePassXC"]
```

Mỗi máy tính chỉ đọc và ghi ô của hệ điều hành mình và để nguyên các ô khác. Vì vậy một tệp cấu hình có thể dùng trên nhiều máy tính, chẳng hạn qua kho dotfiles, mà không có máy nào ghi định danh của mình vào nhầm ô.

## Tự động loại trừ trên macOS

Ngoài danh sách của bạn, RoamKey trên macOS bỏ qua nội dung bảng nhớ tạm mang kiểu [`org.nspasteboard.ConcealedType`](https://nspasteboard.org/). Đây là quy ước của cộng đồng mà 1Password, Bitwarden, KeePassXC và hầu hết các trình quản lý mật khẩu hiện đại dùng, nên các lần sao chép của chúng bị loại trừ mà không cần mục nào trong danh sách.

## Ba máy tính trở lên

Mỗi lần sao chép mà RoamKey gửi đều mang dấu vân tay chứng chỉ của máy tính nơi nó bắt nguồn. RoamKey nhớ nguồn gốc và nội dung của mỗi lần sao chép trong 1 giây và không chuyển tiếp lại chính nó. Vì vậy với ba máy tính trở lên, một lần sao chép không quay về nơi nó bắt đầu: từ A sang B sang C không quay lại A.

## Văn bản dài

Việc sao chép văn bản dài còn mới. Đến nay nó chỉ được kiểm tra trên macOS, chưa được kiểm tra trên Windows hay Linux.

Văn bản ngắn đi cùng với thông báo về lần sao chép. Văn bản dài hơn vài kilobyte được máy tính kia lấy về ngay, qua chính kết nối TCP được mã hóa mà tệp sử dụng. Điều này hoạt động với các điều kiện sau:

- **Cả hai máy tính đều cần phiên bản hỗ trợ văn bản dài.** Máy tính chạy phiên bản cũ hơn vẫn nhận được văn bản ngắn.
- **Phải tới được cổng TCP.** Nó có cùng số với cổng UDP cho thao tác nhập, mặc định là `4252`; xem [Tường lửa và cổng](/docs/command-line/#firewall-and-ports).
- **Chỉ các công tắc bảng nhớ tạm có tác dụng.** Văn bản dài tuân theo `clipboard_send` và `clipboard_receive`, không theo các công tắc cho tệp.

Một thông báo cho bạn biết khi văn bản vượt quá giới hạn, khi một máy tính đã kết nối chạy phiên bản quá cũ so với văn bản dài, và khi một văn bản dài không tới nơi. Trong lúc một lượt truyền chậm đang chạy, một thông báo cho biết văn bản đang được nhận, và thông báo tiếp theo cho biết bạn có thể dán nó. Trên Windows và Linux, các thông báo này cần tiến trình cửa sổ RoamKey đang chạy; nếu chỉ có dịch vụ nền chạy thì chúng không hiện, và nhật ký chỉ ghi rằng một thông báo đã không được hiện, không kèm nội dung của nó.

Trên Linux, văn bản dài còn có một số giới hạn riêng:

- Bảng nhớ tạm được đọc toàn bộ hai lần mỗi giây trong khi nó chứa văn bản dài, vì Linux không có cách ít tốn kém nào để nhận ra thay đổi.
- Sao chép lại cùng một văn bản dài sẽ không gửi lại nó. Hãy sao chép thứ khác xen vào giữa.
- Danh sách loại trừ được kiểm tra sau khi văn bản đã được đọc, nên đừng chuyển khỏi một ứng dụng trong danh sách ngay sau khi sao chép văn bản dài.
- Dưới X11, một số chương trình có thể không dán được văn bản rất dài. Điều quyết định là kích thước yêu cầu tối đa của máy chủ X, thường vào khoảng 16 MiB.

## Giới hạn

- **Chỉ văn bản và tệp**, và tệp chỉ trên macOS và Windows. Hình ảnh và văn bản có định dạng (RTF, HTML) không được đồng bộ, bảng nhớ tạm chứa nhiều định dạng cùng lúc cũng vậy.
- **Văn bản tối đa 100 MiB mỗi lần sao chép.** Văn bản dài hơn không được gửi, và một thông báo cho biết điều đó. Bảng nhớ tạm của máy tính nơi bạn sao chép không bị ảnh hưởng.
- **Chỉ UTF-8.** Các chuỗi byte không hợp lệ bị từ chối.
- **Các lần sao chép rất nhanh có thể bị tính là một.** RoamKey nhận ra thay đổi bằng cách kiểm tra bảng nhớ tạm theo từng khoảng thời gian, vì macOS không có sự kiện gốc cho việc này. Hai lần sao chép liên tiếp rất nhanh, trong cùng một lần kiểm tra, có thể bị gộp lại.
- **Kết nối từ phiên bản trước.** Một kết nối mà máy tính chính tự tạo ở phiên bản chưa hỏi về máy tính mới sẽ không nhận văn bản bảng nhớ tạm cho đến khi con trỏ đã di chuyển sang máy tính đó một lần. Xem [RoamKey mã hóa kết nối như thế nào](/docs/encryption/#connections-from-earlier-versions).
