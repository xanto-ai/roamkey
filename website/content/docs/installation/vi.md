---
title: "Cài đặt RoamKey trên macOS, Windows và Linux, và nâng cấp"
description: "Cài RoamKey bằng bộ cài cho macOS hoặc Windows, hoặc trên Linux; cấp quyền hệ thống, mở cổng tường lửa, tự khởi động khi đăng nhập và nâng cấp từ các bản cũ."
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: "Tiêu đề của trang này về cài đặt và nâng cấp, cạnh logo RoamKey trên nền tối"
product: 0.19.2
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Hãy lấy bộ cài cho macOS hoặc Windows từ [trang tải xuống](/download/) rồi chạy nó. Trên Linux chưa có gói cài sẵn, nên bạn dựng RoamKey từ mã nguồn. RoamKey không tự cập nhật: để nâng cấp, hãy thoát RoamKey và cài phiên bản mới đè lên bản cũ, trên mọi máy tính. Cài đặt, các kết nối và quyền đã cấp được giữ nguyên.

## macOS

1. Tải tệp `.dmg`. Cần chip Apple và macOS 15 trở lên. Trên Mac dùng chip Intel, hãy [dựng từ mã nguồn](/docs/building-from-source/).
2. Mở tệp `.dmg` và kéo `RoamKey.app` vào `Applications`.
3. Khởi chạy ứng dụng. Các bản phát hành được ký bằng Developer ID và được Apple công chứng (notarize), nên macOS mở ứng dụng mà không hiện cảnh báo dành cho ứng dụng của nhà phát triển chưa xác định.
4. Cấp các quyền hệ thống mà RoamKey cần. Khi quyền Trợ năng chưa được cho phép, cửa sổ **Thiết lập RoamKey** sẽ mở ra. Cửa sổ liệt kê Trợ năng và Giám sát đầu vào cùng trạng thái hiện tại, mỗi mục có một nút **Mở Cài đặt hệ thống** dẫn thẳng tới đúng phần trong Cài đặt hệ thống. Cửa sổ tự làm mới, và khi mọi quyền đã được cho phép, RoamKey tự khởi động lại.

![Cửa sổ thiết lập trên Mac với hai quyền RoamKey yêu cầu là “Trợ năng” và “Giám sát đầu vào”, cả hai đều chưa được cho phép](/media/window-permissions.en.webp)

Về các quyền:

- Nếu Trợ năng đã bật nhưng Giám sát đầu vào vẫn báo “không được phép” sau khoảng mười giây, cửa sổ sẽ hiện nút **Khởi động lại RoamKey**. Chỉ cần Trợ năng là RoamKey đã hoạt động được.
- Đóng cửa sổ sớm cũng không sao. Lần khởi chạy tiếp theo sẽ kiểm tra lại và hiện lại cửa sổ nếu vẫn còn thiếu quyền Trợ năng.
- Lần đầu bạn dán trong Finder các tệp đã sao chép trên một máy tính khác, macOS còn hỏi có cho phép RoamKey điều khiển Finder hay không; xem [Sao chép và kéo tệp](/docs/copying-files/#copy-and-paste).
- Bản dùng cho phát triển, không chạy từ một gói `.app`, sẽ yêu cầu bạn tự thoát và mở lại thay vì tự khởi động lại.

Ứng dụng đã cài chạy như một ứng dụng trên thanh menu và không giữ biểu tượng hiển thị trong Dock. Hãy dùng mục trên thanh menu để mở cửa sổ RoamKey hoặc thoát RoamKey.

### Trình bảo vệ màn hình và Mac bị khóa

Khi Mac này đang điều khiển một máy tính khác, RoamKey ngăn macOS bật trình bảo vệ màn hình lúc rảnh hoặc tắt màn hình. Điều này kết thúc ngay khi con trỏ quay về Mac này.

Nếu Mac vẫn bị khóa sau khi một máy được điều khiển ngủ hoặc ngắt kết nối, RoamKey nhả quyền đọc thao tác nhập và hiện trạng thái phục hồi đã xác nhận trên máy đó. Hãy dùng bàn phím gắn trực tiếp vào Mac: Shift là phím đánh thức vô hại. Sau đó chờ trạng thái, và chỉ gõ mật khẩu Mac khi máy kia vẫn báo **đã khóa**. Hộp thoại không có ô nhập mật khẩu, và RoamKey không bao giờ đọc hay truyền mật khẩu. Nếu trạng thái chuyển thành **không khả dụng**, hãy chuyển màn hình sang Mac, hoặc dùng Touch ID, Apple Watch hay bộ chuyển đổi đầu vào phần cứng của bạn.

## Windows

1. Tải tệp `-setup.exe` và chạy nó. Cần Windows 10 trở lên bản 64-bit; bộ cài cài cho người dùng hiện tại vào `%LOCALAPPDATA%\Programs\RoamKey` và không cần quyền quản trị.
2. Khởi động RoamKey từ trang cuối của bộ cài hoặc từ menu Start.

Chạy bộ cài mới hơn sẽ thay thế phiên bản đã cài và đóng RoamKey trước. Gỡ cài đặt vẫn giữ nguyên cài đặt của bạn.

**Vùng thông báo.** Đóng cửa sổ RoamKey không làm RoamKey thoát. Nó ẩn xuống vùng thông báo (“khay hệ thống”) và tiếp tục chia sẻ thao tác nhập.

- Bấm chuột trái vào biểu tượng ở khay để hiện hoặc ẩn cửa sổ RoamKey.
- Bấm chuột phải để có **Mở RoamKey** và **Thoát RoamKey**. Thoát từ menu đó là cách duy nhất để dừng chia sẻ thao tác nhập.
- Theo mặc định, Windows 11 đưa các biểu tượng khay mới vào ngăn tràn (mũi tên `^`). Hãy kéo biểu tượng RoamKey từ ngăn đó ra thanh tác vụ để nó luôn hiển thị, hoặc tìm nó trong Cài đặt → Cá nhân hóa → Thanh tác vụ → Các biểu tượng khác trên khay hệ thống.

**Tường lửa Windows.** Khi RoamKey khởi động mà tường lửa chưa có quy tắc cho chương trình này, RoamKey xin xác nhận quyền quản trị một lần và thêm quy tắc đến cho phép `roamkey.exe` qua TCP và UDP. Nếu bạn từ chối, RoamKey không hỏi lại. Hãy chạy `roamkey firewall` từ một cửa sổ lệnh có quyền quản trị để thêm quy tắc sau; `roamkey firewall --remove` xóa quy tắc, còn `--dry-run` in ra các lệnh.

**Khởi động cùng Windows.** RoamKey tự đăng ký để khởi động khi bạn đăng nhập; bạn không phải thiết lập gì bằng tay. Xem [Mở khi đăng nhập](#launch-at-login).

## Linux

RoamKey chưa được đóng gói trong kho phần mềm của các bản phân phối (Arch, Fedora, nixpkgs). Hãy dựng từ mã nguồn, hoặc dùng Nix flake, được mô tả trong [README của flake](https://github.com/xanto-ai/roamkey/blob/v0.19.2/nix/README.md). Các bước nằm trong [Dựng RoamKey từ mã nguồn](/docs/building-from-source/).

Sau khi dựng xong, các lệnh tùy chọn dưới đây cài chương trình, biểu tượng ứng dụng, mục desktop entry và một quy tắc cho firewalld. Quy tắc này chỉ áp dụng cho UDP; để dùng văn bản dài, hãy tự cho phép thêm cùng số cổng đó qua TCP.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Mở khi đăng nhập

RoamKey khởi động ở chế độ nền khi bạn đăng nhập, nên một máy chỉ được điều khiển vẫn sẵn sàng sau khi khởi động lại mà không cần ai mở ứng dụng. Nó khởi động với `--hidden`: không có cửa sổ chính, chỉ có biểu tượng trên thanh menu hoặc khay. Trên macOS, cửa sổ **Thiết lập RoamKey** vẫn hiện ra nếu thiếu một quyền hệ thống.

Tính năng này bật theo mặc định. Hãy tắt bằng **Mở khi đăng nhập** trong mục Cài đặt chung của cửa sổ cài đặt, hoặc bằng `launch_at_login = false` trong `config.toml`. Mỗi lần khởi động, dịch vụ nền so sánh mục đăng nhập với cài đặt và đường dẫn chương trình hiện tại, rồi sửa mục đó nếu ứng dụng đã bị di chuyển.

![Nhóm “Cài đặt chung” trong cửa sổ Cài đặt: ngôn ngữ, tên máy và cổng, dấu vân tay chứng chỉ và “Mở khi đăng nhập”](/media/window-general.en.webp)

| Hệ điều hành | Mục đăng nhập nằm ở đâu |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, mở gói `.app` bằng `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Giá trị `RoamKey` dưới `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, chạy `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (mặc định `~/.config/autostart/`), chạy `roamkey --hidden` |

Giới hạn:

- Bản Flatpak không tự đăng ký khởi động khi đăng nhập, vì sandbox che thư mục cấu hình và đường dẫn chương trình khỏi môi trường desktop. Nếu muốn, hãy dùng phần cài đặt tự khởi động của môi trường desktop.
- Nếu bạn tự đặt `launch_at_login` thành `false` trong `config.toml`, mục đăng nhập chỉ bị xóa vào lần RoamKey khởi động tiếp theo. Công tắc trong cửa sổ cài đặt có hiệu lực ngay lập tức.
- Trên Windows, khi đường dẫn chương trình chứa ký tự không phải ASCII (ví dụ tên người dùng bằng tiếng Trung), RoamKey không đọc đáng tin cậy được kết quả của `reg` và `netsh`. Khi đó nó ghi lại mục đăng nhập mỗi lần khởi động, và lời nhắc tường lửa một lần có thể hiện lại dù quy tắc đã có. Mọi thứ vẫn hoạt động.
- Bản chạy từ thư mục mã nguồn đã tải về (đường dẫn chương trình nằm dưới thư mục `target`, hoặc trên macOS là bất kỳ đâu ngoài một gói `.app`) sẽ không bao giờ được đăng ký.

`--hidden` dùng được ở mọi lần khởi chạy (`roamkey --hidden`), và biến môi trường `ROAMKEY_HIDDEN` có tác dụng tương tự. Trên Windows, nếu không tạo được biểu tượng khay, cửa sổ chính vẫn được hiển thị để ứng dụng luôn truy cập được. Dịch vụ nền bỏ qua cờ này.

## Nâng cấp lên phiên bản mới

RoamKey không tự cập nhật. Hãy thoát RoamKey, cài phiên bản mới đè lên bản cũ, và làm tương tự trên các máy tính khác. Hãy dùng cùng một phiên bản trên mọi máy tính.

### Từ phiên bản có kết nối thiết lập bằng tay

Các kết nối và quyền bạn đã có vẫn hoạt động, và không phải thiết lập lại gì. RoamKey chọn màn hình dựa trên nội dung cấu hình:

- Máy tính có kết nối đi sẽ mở ra như **máy tính chính**, kể cả khi nó cũng có các máy tính đến đã được cấp quyền.
- Máy tính chỉ có quyền cấp cho kết nối đến sẽ mở ra như **được điều khiển**.
- Máy tính không có cả hai sẽ mở ở màn hình chính.

Một máy tính đã được cấp quyền được tính là máy tính chính mà máy này đã thuộc về: nó kết nối lại mà không hỏi, còn mọi máy tính chính khác phải hỏi bạn trước. Khi một máy tính chính như vậy xuất hiện, kết nối và tự giới thiệu là máy tính chính, RoamKey ghi nhận nó là máy tính chính của máy này.

Giờ đây máy tính chính chủ động giữ kết nối tới mọi kết nối đang bật, kể cả những kết nối bạn đã thêm bằng tay. Trước đây, kết nối chỉ được tạo khi con trỏ lần đầu di chuyển sang phía đó. Vì vậy mỗi ô hiện đúng trạng thái đã kết nối hay ngoại tuyến. Máy tính không phải máy tính chính hoạt động như trước.

Có thể quay lại phiên bản cũ hơn. Phiên bản cũ bỏ qua các khóa cấu hình mới và đọc tệp như bình thường, nhưng ngay khi nó lưu cấu hình thì các khóa đó bị mất. Nếu sau đó bạn nâng cấp lại, vai trò sẽ được tính lại từ nội dung, và các dấu vân tay đã ghi trên kết nối sẽ được học lại. Các khóa này được mô tả trong [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.2/DOC.md).

### Từ phiên bản chưa có khung sắp xếp

Không phải thiết lập lại gì cả. Lần đầu một máy tính chính khởi động, RoamKey dựng phần sắp xếp từ những gì đang có: máy tính chính nằm ở giữa, và mỗi kết nối đi vào ô ở phía mà nó từng có (`position`). Nếu hai kết nối cùng một phía, kết nối thứ hai được đặt tự động. Phần sắp xếp được lưu ngay.

Các kết nối đã có được tính là đã thêm, nên chúng kết nối mà không cần được kéo vào. Các máy tính bạn từng loại ra và chưa thêm sẽ được hỏi lại một lần, vì trước đây lựa chọn đó chỉ được giữ khi RoamKey còn chạy.

RoamKey tiếp tục ghi `position` là phía cạnh máy tính chính, và giữ nguyên giá trị đó với máy tính không nằm cạnh máy tính chính. Nhờ vậy phiên bản chưa có khung sắp xếp vẫn tìm thấy các máy tính chạm vào máy tính chính ở đúng những phía chúng từng ở. Quay lại một phiên bản như vậy có những hệ quả sau:

- Các máy tính không chạm vào máy tính chính không thể được đặt ở đó. Mỗi máy hiện ở phía mà lần cuối nó chạm vào máy tính chính, có thể chồng lên một máy khác, và chỉ một trong hai máy cùng một phía được bật.
- Bảng `[arrangement]` và các khóa mới khác bị bỏ qua, và mất ngay khi phiên bản cũ lưu cấu hình. Khi bạn nâng cấp lại, phần sắp xếp được dựng lại từ `position` như trên, nên các máy tính ở xa hơn phải được di chuyển lại.
- Nếu bạn quay lại một phiên bản hỏi về máy tính mới bằng **Cho phép** và **Bỏ qua** nhưng chưa có khung sắp xếp, các máy tính bạn đã chọn không thêm sẽ được hỏi lại sau khi khởi động lại. Các máy tính đi theo trong một lần đổi máy tính chính và chưa kết nối sẽ hiện “Đang chờ bạn cho phép” ở đó.

## Nâng cấp từ Mousehop

RoamKey và Mousehop dùng mã định danh giao thức khác nhau và không kết nối được với nhau. Hãy thay Mousehop bằng RoamKey trên tất cả máy tính của bạn cùng lúc.

RoamKey lưu cài đặt trong `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` trên Windows). Mousehop, bản phát hành trước, dùng thư mục `mousehop`. Khi khởi động, RoamKey nhập cài đặt của Mousehop nếu thỏa hai điều kiện:

- RoamKey chưa có cấu hình riêng: không có `roamkey.pem`, và `config.toml` không tồn tại hoặc trống.
- Thư mục của Mousehop tồn tại.

Khi đó RoamKey sao chép `config.toml` của Mousehop và chứng chỉ của nó, đổi tên thành `roamkey.pem`. Thư mục của Mousehop được để nguyên. Nếu việc sao chép thất bại, các tệp dở dang bị xóa và việc nhập được thử lại ở lần khởi động sau. Không có gì được nhập khi bạn truyền `--config`, hoặc khi RoamKey đã có chứng chỉ hoặc `config.toml` không trống.

Vì chứng chỉ được mang sang, dấu vân tay giữ nguyên, và các kết nối cùng quyền đã cấp giữ nguyên cài đặt của chúng. Xem [Mặc định chia sẻ](/docs/configuration/#sharing-defaults).
