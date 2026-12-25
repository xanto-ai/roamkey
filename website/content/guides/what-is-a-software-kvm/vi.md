---
title: "KVM phần mềm là gì, và nó khác bộ chuyển KVM như thế nào?"
description: "KVM phần mềm dùng chung một bàn phím và chuột giữa các máy tính qua mạng cục bộ. Nó khác bộ chuyển KVM phần cứng ở đâu, và nó không làm được gì."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của hướng dẫn này cạnh logo RoamKey"
topic: t001
product: 0.19.2
related: [compare/software-kvm-overview, docs/getting-started, guides/share-keyboard-and-mouse-between-mac-and-windows]
---

KVM phần mềm là một chương trình cho phép một bàn phím và chuột dùng được trên nhiều máy tính qua mạng cục bộ. Mỗi máy tính giữ màn hình riêng, và con trỏ chuyển từ máy này sang máy kế bên ở cạnh màn hình. Bộ chuyển KVM phần cứng là một chiếc hộp có dây cáp, chuyển bàn phím, chuột và màn hình cùng lúc.

## Các chữ cái có nghĩa gì

KVM là viết tắt của bàn phím, hình ảnh và chuột (keyboard, video, mouse). Một bộ chuyển KVM phần cứng thường là một chiếc hộp trên bàn. Một bàn phím, một chuột và một màn hình được cắm vào nó, và dây cáp dẫn từ hộp tới từng máy tính. Một nút trên hộp, hoặc một tổ hợp phím, chọn máy tính mà cả ba thứ được nối tới vào lúc đó. Các máy tính không biết nhau, và thường không cần cài chương trình nào trên chúng.

![Với bộ chuyển KVM, bấm một nút sẽ đưa máy tính còn lại lên màn hình dùng chung; với KVM phần mềm, cả hai máy giữ màn hình riêng và con trỏ băng qua cạnh giữa chúng](/media/switch-box.webp)

KVM phần mềm mượn cái tên nhưng chỉ xử lý hai trong ba chữ cái. Nó chia sẻ bàn phím và chuột. Nó không mang tín hiệu hình ảnh.

## KVM phần mềm hoạt động thế nào

RoamKey là một KVM phần mềm, nên nó là ví dụ ở đây.

1. RoamKey được cài và mở trên mọi máy tính.
2. Một máy tính là máy tính chính: máy có bàn phím và chuột gắn vào.
3. Máy tính chính đọc những gì bạn gõ và cách bạn di chuyển chuột. Khi con trỏ đang ở máy tính khác, máy tính chính gửi thao tác nhập này tới máy đó qua mạng cục bộ, và RoamKey ở đó phát lại nó.
4. Bạn cho máy tính chính biết các máy tính đứng ở đâu trên bàn bằng cách sắp xếp các ô trong cửa sổ của nó. Ở nơi hai ô có chung một cạnh, con trỏ chuyển từ màn hình này sang màn hình kia.

![Con trỏ rời khỏi chiếc Mac ở giữa, vào máy tính Windows bên phải, nơi văn bản được gõ, rồi đi tiếp sang chiếc MacBook bên trái, tất cả chỉ với một bàn phím và một chuột](/media/hero.en.webp)

Không có gì bị chuyển mạch. Mọi màn hình vẫn bật, và bàn phím đi theo con trỏ. Các bước nằm trong [Bắt đầu](/docs/getting-started/).

## Các khác biệt cạnh nhau

| | Bộ chuyển KVM phần cứng | KVM phần mềm như RoamKey |
| --- | --- | --- |
| Bạn cần gì | Một chiếc hộp, và một bộ dây cáp cho mỗi máy tính | Chương trình trên mỗi máy tính, và một mạng cục bộ |
| Màn hình | Thường một màn hình hiện một máy tính tại một thời điểm | Mỗi máy tính có màn hình riêng, và tất cả cùng thấy được |
| Đổi máy tính | Nhấn một nút hoặc một tổ hợp phím | Di chuyển con trỏ qua cạnh màn hình |
| Văn bản và tệp | Thường không được chuyển giữa các máy tính | Văn bản bảng nhớ tạm được chia sẻ; tệp có thể được sao chép giữa macOS và Windows |
| Trước khi hệ điều hành khởi động | Thường hoạt động, vì máy tính thấy một bàn phím thông thường | Không hoạt động, vì chương trình chưa chạy |
| Mạng | Thường không cần | Mọi máy tính phải ở cùng một mạng cục bộ |

## KVM phần mềm không làm được gì

- **Nó không chuyển hình ảnh.** Mỗi máy tính cần màn hình riêng. Nếu bạn muốn một màn hình cho hai máy tính, một bộ chuyển phần cứng, hoặc nút chọn đầu vào của màn hình, phải làm phần đó.
- **Mọi máy tính phải đang chạy.** RoamKey khởi động khi bạn đăng nhập vào máy tính. Khi một máy tính đang khởi động, trong phần thiết lập firmware, hoặc trước khi ai đó đăng nhập sau khi khởi động lại, RoamKey chưa chạy ở đó. Vào những lúc này bạn cần một bàn phím gắn vào máy tính đó.
- **Nó cần mạng.** Các máy tính phải ở cùng một mạng cục bộ. RoamKey không hoạt động qua internet, và không có máy chủ ở giữa. Con trỏ cho cảm giác nhanh hay chậm tùy vào mạng của bạn.
- **Nó phụ thuộc vào máy tính chính.** Nếu máy tính chính thoát hoặc đi ngủ, các máy tính khác hiện **Máy tính chính đang ngoại tuyến** và tự phục hồi khi nó trở lại. Bàn phím và chuột của mỗi máy tính vẫn hoạt động trên chính máy đó.
- **Nó hỗ trợ một số hệ điều hành, không phải tất cả.** RoamKey chạy trên macOS, Windows và Linux, với một số giới hạn trên Linux. Bảng nằm trong [Hỗ trợ hệ điều hành](/docs/os-support/). Bộ chuyển phần cứng thường không phụ thuộc vào hệ điều hành mà máy tính chạy.

## KVM phần mềm bổ sung gì

Vì các máy tính nói chuyện với nhau, một KVM phần mềm có thể làm những việc mà một chiếc hộp có dây cáp thường không làm được.

- Văn bản bạn sao chép trên một máy tính có thể được dán trên máy khác. Trong RoamKey đó là văn bản thuần, tối đa 100 MiB mỗi lần sao chép. Xem [Đồng bộ bảng nhớ tạm](/docs/clipboard-sync/).
- Tệp và thư mục có thể được sao chép trên một máy tính và dán trên máy khác. Trong RoamKey điều này hoạt động trên macOS và Windows; Linux chưa hỗ trợ. Xem [Sao chép tệp](/docs/copying-files/).
- Bố cục theo bàn của bạn: bao nhiêu máy tính cũng được, ở phía nào cũng được. Xem [Sắp xếp các máy tính](/docs/arranging-computers/).
- RoamKey miễn phí và mã nguồn mở, và kết nối giữa các máy tính được mã hóa.

## Cái nào phù hợp

Hãy chọn bộ chuyển KVM phần cứng khi các máy tính dùng chung một màn hình, khi bạn cần bàn phím trước khi hệ điều hành khởi động, hoặc khi các máy tính có thể không ở cùng một mạng hoặc không được cài thêm chương trình.

Hãy chọn KVM phần mềm khi mỗi máy tính có màn hình riêng, chẳng hạn một máy tính để bàn cạnh một laptop, và bạn muốn một bàn phím và chuột, một bảng nhớ tạm dùng chung và không thêm dây cáp.

## Các bước tiếp theo

- [Tải RoamKey](/download/) và làm theo [Bắt đầu](/docs/getting-started/).
- Với một máy Mac và một máy tính Windows, xem [hướng dẫn từng bước](/guides/share-keyboard-and-mouse-between-mac-and-windows/).
- Có nhiều KVM phần mềm. [Bản tổng quan](/compare/software-kvm-overview/) đặt chúng cạnh nhau, với nguồn cho mọi thông tin.
