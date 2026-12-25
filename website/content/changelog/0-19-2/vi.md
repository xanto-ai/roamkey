---
title: "RoamKey 0.19.2"
description: "Kéo máy tính mới vào đúng chỗ, sao chép văn bản tới 100 MiB, nhận tệp trên Mac ở chế độ nền, và gõ phím khi kết nối kém mà không mất phím."
author: team
published: 2026-12-25
updated: 2026-12-25
coverAlt: "Dòng chữ RoamKey 0.19.2 cạnh logo RoamKey"
product: 0.19.2
related: [docs/adding-a-computer, docs/clipboard-sync, docs/copying-files]
---

RoamKey 0.19.2 được phát hành ngày 25 tháng 12 năm 2026. Phiên bản này cải thiện bốn việc: thêm máy tính, sao chép văn bản dài, nhận tệp trên máy Mac và gõ phím khi kết nối kém. Phiên bản công khai trước đó là 0.19.0.

[Nhật ký thay đổi trong mã nguồn](https://github.com/xanto-ai/roamkey/blob/v0.19.2/roamkey/CHANGELOG.md) còn ghi một phiên bản nằm giữa hai phiên bản này, với hai bản sửa cho những máy tính chuyển sang mạng khác. Phiên bản đó chưa bao giờ được phát hành riêng. Các bản sửa của nó đến cùng bản phát hành này, và mọi điều dưới đây đều là mới kể từ 0.19.0.

## Kéo máy tính mới vào đúng chỗ

Kéo thẻ của máy tính mới từ **Máy tính đang chờ được thêm** vào phần sắp xếp rồi thả ra. Máy tính kết nối và nằm ở nơi bạn thả, kể cả giữa hai máy khác. Cách này thay cho hai nút **Cho phép** và **Bỏ qua**.

![Một thẻ đang được kéo tới chỗ trống trên khung sắp xếp; đường viền nét đứt cho thấy máy tính sẽ nằm ở đâu](/media/window-drag-card.en.webp)

Nếu không muốn thêm một máy tính, hãy đóng thẻ của nó (**Không thêm**). Để thêm mà không cần kéo, chọn **Thêm** trong menu của thẻ. Xem thêm trong [Thêm máy tính](/docs/adding-a-computer/).

## Sao chép văn bản tới 100 MiB

Giờ đây có thể sao chép văn bản tới 100 MiB sang máy tính khác. Ở 0.19.0, văn bản dài hơn khoảng 4 KB bị mất mà không có thông báo nào. Văn bản dài đi qua cùng kết nối mã hóa với các tệp.

- Một thông báo cho bạn biết khi văn bản quá dài, khi máy tính kia chạy phiên bản quá cũ, và khi văn bản không tới nơi. Trong lúc một lượt truyền chậm đang chạy, một thông báo cho biết văn bản đang được nhận, và thông báo tiếp theo cho biết bạn có thể dán nó.
- Cả hai máy tính đều cần 0.19.2. Máy tính chạy phiên bản cũ hơn vẫn nhận được văn bản ngắn.
- Việc sao chép văn bản dài đến nay chỉ được kiểm tra trên macOS, chưa được kiểm tra trên Windows hay Linux.

Các điều kiện và giới hạn có trong [Đồng bộ bảng nhớ tạm hoạt động thế nào](/docs/clipboard-sync/#long-text).

## Tệp đến máy Mac ở chế độ nền

Thả tệp vào một cửa sổ Finder hoặc lên màn hình nền của máy Mac, hoặc nhấn ⌘V một lần ở đó, rồi tiếp tục làm việc khác. Các tệp hiện ra trong thư mục đó khi đã nhận đủ. Lần đầu tiên bạn dán theo cách này, macOS hỏi có cho phép RoamKey điều khiển Finder hay không.

![Các tệp được thả vào một thư mục, công việc tiếp tục ở chỗ khác, và các tệp hiện ra trong thư mục khi đã nhận đủ](/media/files-background.webp)

Một cửa sổ nhỏ ở góc màn hình cho thấy thứ gì đang đến, từ máy tính nào và đã nhận được bao nhiêu, kèm một nút để hủy. Sau đó nó cho biết các tệp đã đi đâu, hoặc vì sao chúng không tới nơi. Cửa sổ này thuộc về chính RoamKey, nên không phụ thuộc vào thiết lập thông báo của máy Mac. Xem thêm trong [Sao chép và kéo tệp](/docs/copying-files/#the-transfer-window-on-a-mac).

![Cửa sổ nhỏ ở góc màn hình máy Mac: một lượt truyền đang chạy kèm thanh tiến trình, và một lượt đã xong](/media/window-transfer.en.webp)

## Gõ phím khi kết nối kém

Khi bạn điều khiển một máy tính khác, mỗi lần nhấn phím và mỗi cú bấm chuột đều được gửi lặp lại cho đến khi máy đó xác nhận. Vì vậy, một lần mất mạng ngắn không còn làm mất phím hay lặp phím: những gì bạn đã gõ được thực hiện đúng thứ tự.

- Nếu kết nối bị mất quá 5 giây, chuột và bàn phím quay về máy tính chính. Một thông báo cho biết có bao nhiêu lần nhấn phím chưa tới nơi và của máy tính nào. Chúng không tự được gõ lại sau đó.
- Phím tắt để lấy lại chuột luôn hoạt động, kể cả khi kết nối đang mất.
- Cả hai máy tính đều cần 0.19.2. Nếu một trong hai bên chạy phiên bản cũ hơn, phím hoạt động như trước.
- Tính năng này đã được kiểm tra giữa các máy Mac, chưa được kiểm tra trên máy tính Windows hay Linux thật.

Chi tiết có trong [Gõ phím khi kết nối kém](/docs/arranging-computers/#typing-over-a-poor-connection).

## Các thay đổi và bản sửa khác

- **Chuyển mạng.** Các máy tính tự kết nối lại sau khi chuyển sang mạng khác hoặc quay về. Ở 0.19.0, đôi khi phải khởi động lại RoamKey để được như vậy.
- **Các kết nối có từ trước khi có tính năng tự động tìm.** Chúng tìm lại được máy tính của mình khi tên máy của nó đổi theo mạng, và không còn nhầm nó với một máy tính khác trùng tên.
- **Đặt một máy tính vào giữa hai máy khác.** Một ô được thả vào giữa hai ô khác giờ chen vào giữa chúng chỉ sau một lần kéo. Nếu thả vào phần giữa của một ô, hai ô vẫn đổi chỗ cho nhau.
- **Con trỏ trên máy Mac được điều khiển.** Nó không còn bị kẹt ở đó khi tín hiệu nhả nút chuột phải, nút giữa hoặc nút bên bị mất trên đường truyền.
- **Tệp thả vào cửa sổ Finder.** Trên các phiên bản macOS gần đây, chúng bị mất khi bạn chạm vào chuột hoặc bàn phím trong lúc truyền. Điều này không còn xảy ra.
- **Tệp thả vào ứng dụng khác trên máy Mac.** Nếu một cú bấm chuột, một lần nhấn phím hoặc thao tác cuộn làm hủy việc bàn giao, các tệp giờ được giữ trong một ngày thay vì bị xóa.
- **Ổ đĩa exFAT.** Trên máy Mac, giờ có thể đưa tệp vào một thư mục trên ổ đĩa exFAT.
- **Các máy tính chưa chấp nhận tham gia.** Chúng không còn hiện trong cửa sổ máy tính chính. Thẻ của chúng xuất hiện khi chúng chấp nhận.

## Giới hạn đã biết

- Việc sao chép tệp đến và đi từ Windows vẫn còn mới. Tính năng này chưa được kiểm tra từ đầu đến cuối trên màn hình nền Windows thật.
- Trên Windows, lệnh gửi bằng `roamkey cli` có thể bị mất.

## Nâng cấp

Hãy nâng cấp tất cả các máy tính của bạn cùng lúc. Việc sao chép văn bản dài và gửi lại các lần nhấn phím bị mất chỉ hoạt động khi cả hai máy tính đều có 0.19.2.

RoamKey không kiểm tra xem có phiên bản mới hay không và không tự cập nhật. Hãy lấy bộ cài từ [trang tải xuống](/download/), thoát RoamKey, cài phiên bản này đè lên bản cũ, và làm tương tự trên các máy tính khác. Cài đặt và các kết nối được giữ nguyên. Trên Linux và Mac dùng chip Intel, hãy dựng từ mã nguồn; xem [Dựng từ mã nguồn](/docs/building-from-source/).
