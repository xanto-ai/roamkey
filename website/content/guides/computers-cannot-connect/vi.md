---
title: "Các máy tính không tìm thấy nhau hoặc không kết nối: cần kiểm tra gì"
description: "Cần kiểm tra gì, theo thứ tự, khi RoamKey không tìm thấy một máy tính hoặc không kết nối được: thẻ trên máy tính chính, mạng, tường lửa, địa chỉ IP."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của hướng dẫn này cạnh logo RoamKey"
topic: t002
product: 0.19.2
related: [docs/adding-a-computer, docs/who-may-control, docs/installation]
---

Hãy kiểm tra theo thứ tự: RoamKey đang mở trên mọi máy tính và có đúng một máy là máy tính chính; bạn đã kéo máy tính mới vào phần sắp xếp; mọi máy tính ở cùng một mạng cục bộ; tường lửa cho RoamKey đi qua ở cổng 4252. Nếu mạng không cho các thiết bị nhìn thấy nhau, hãy thêm máy tính bằng địa chỉ IP của nó.

![Bốn điều cần kiểm tra lần lượt: RoamKey đang mở, máy tính đã được thêm, cả hai ở cùng một mạng, và tường lửa cho RoamKey đi qua](/media/check-connection.webp)

## Đọc những gì cửa sổ ghi

Dòng chữ trong cửa sổ RoamKey thường cho bạn biết đang thiếu bước nào.

| Bạn thấy gì | Ý nghĩa |
| --- | --- |
| “Đang chờ máy tính chính…” | Chưa có máy tính chính nào kết nối với máy này. Thường là chưa có máy nào làm máy tính chính, hoặc máy này không thấy nó. Bước 1 và 3. |
| “Không tìm thấy máy tính nào khác”, trên máy tính chính | Việc tự tìm không thấy gì. Bước 1 và 3. |
| “Đang chờ được thêm”, trên máy tính chính | Máy tính đã được tìm thấy. Bước 2. |
| “Đang chờ máy tính chính kết nối” | Thường là có một thẻ đang chờ trên máy tính chính. Bước 2. |
| Một ô màu xám ghi “Ngoại tuyến” | Máy tính đã được biết nhưng hiện không tới được. Bước 3 và 4. |
| “Máy tính chính đang ngoại tuyến” | Máy tính chính đã thoát, đã ngủ hoặc đã rời khỏi mạng. Xem phần cuối. |

## Bước 1: RoamKey đang mở, và một máy tính là máy tính chính

1. Mở RoamKey trên mọi máy tính. Đóng cửa sổ không làm nó thoát: trên macOS nó ở lại thanh menu, và trên Windows ở vùng thông báo.
2. Trên máy tính có gắn bàn phím và chuột, bấm **Đặt làm máy tính chính**.
3. Hãy chắc rằng không có máy tính nào khác là máy tính chính, vì một máy tính chính không bao giờ tham gia máy tính chính khác. Trên máy tính lỡ trở thành máy tính chính, hãy bấm **Thôi làm máy tính chính**.
4. Trên máy tính chính, bấm **Tìm**. Việc tìm kết thúc sau tối đa 15 giây rồi cho biết đã tìm thấy gì.
5. Dùng cùng một phiên bản RoamKey trên mọi máy tính.

![Cửa sổ RoamKey khi chưa kết nối gì: tên và địa chỉ của máy tính này, cùng nút “Đặt làm máy tính chính”](/media/window-home.en.webp)

## Bước 2: Thêm máy tính trên máy tính chính

Máy tính chính không tự kết nối với một máy tính mới. Máy tính đó chờ dưới dạng một thẻ trong mục **Máy tính đang chờ được thêm**. Hãy kéo thẻ vào phần sắp xếp ở phía trên. Cho đến khi bạn làm vậy, máy tính chưa được kết nối.

![Cửa sổ của máy tính chính với một máy tính đã kết nối trên khung sắp xếp, và bên dưới là thẻ của hai máy mới đang chờ được thêm](/media/window-allow.en.webp)

- Thẻ không gửi thông báo. Nếu cửa sổ máy tính chính đang đóng, hãy mở nó ra xem.
- Nếu bạn đã đóng thẻ (**Không thêm**), hoặc chọn **Xóa** trên một ô, máy tính đó không tự quay lại. Hãy bấm **Tìm**; thẻ trở lại, và bạn có thể kéo nó vào.

Phía bên kia cũng có thể hỏi. Một máy tính đã thuộc về máy tính chính khác, hoặc đã bật **Hỏi trước khi kết nối với máy tính chính**, hiện một câu hỏi với **Kết nối** và **Không kết nối**. Hãy trả lời trên máy tính đó; cho đến lúc ấy nó chưa có thẻ trên máy tính chính. Một máy tính mà bạn đã bấm **Ngắt kết nối** sẽ chờ cho đến khi bạn bấm “Kết nối lại với” và tên máy tính chính trên màn hình chính của nó. Các quy tắc nằm trong [Ai được điều khiển một máy tính](/docs/who-may-control/).

## Bước 3: Mọi máy tính ở cùng một mạng

Việc tự tìm hoạt động trong một mạng cục bộ.

- Hãy chắc rằng mọi máy tính ở cùng một mạng.
- Một số mạng không cho các thiết bị nhìn thấy nhau, chẳng hạn một số Wi-Fi khách. Việc tự tìm không hoạt động ở đó. Hãy sang bước 5.
- Việc tự tìm dùng mDNS, một dạng multicast. Trong **Cài đặt**, ở mục Khám phá mạng, **Khám phá mDNS** phải bật, trên mọi máy tính. Nếu có thứ gì trong mạng chặn multicast, hãy sang bước 5.

![Cửa sổ của máy tính chính khi tìm không thấy máy tính nào khác, kèm những điều cần kiểm tra và một liên kết để thêm máy bằng địa chỉ IP](/media/window-not-found.en.webp)

## Bước 4: Tường lửa cho RoamKey đi qua

RoamKey dùng cổng UDP 4252 cho bàn phím và chuột, trừ khi bạn chọn cổng khác trong Cài đặt. Sao chép tệp và văn bản dài dùng cùng số cổng đó qua TCP.

- **Windows.** Khi RoamKey khởi động mà Tường lửa Windows chưa có quy tắc cho nó, RoamKey xin xác nhận quyền quản trị một lần và thêm quy tắc. Nếu bạn đã từ chối, nó không hỏi lại. Hãy mở dấu nhắc lệnh với quyền quản trị và chạy `roamkey firewall`.
- **Linux.** Chạy `sudo roamkey firewall`. Với ufw hoặc firewalld, lệnh này tự thêm quy tắc; với nftables hoặc iptables, nó chỉ in ra lệnh và bạn tự chạy lệnh đó. Nó chỉ mở UDP. Để dùng văn bản dài, hãy tự cho phép thêm cùng số cổng đó qua TCP.
- **Tường lửa khác.** Hãy chắc rằng cổng UDP 4252, hoặc cổng bạn đã chọn, đang mở trong đó, và cùng số cổng đó qua TCP để sao chép tệp và văn bản dài.

## Bước 5: Thêm máy tính bằng địa chỉ IP

Khi việc tự tìm không thấy một máy tính, bạn có thể tự chỉ ra nó. Mỗi máy tính hiện tên và địa chỉ của nó trong mạng cục bộ ở cửa sổ RoamKey đầu tiên.

1. Trên máy tính chính, mở **Cài đặt**. Ở mục Kết nối đi, bấm **Thêm**. Nhập tên máy hoặc địa chỉ IP của máy tính kia, ví dụ `192.168.1.20` hoặc `office-pc.local`, cùng cổng và phía nếu được hỏi.
2. Trên máy tính kia, mở **Cài đặt**. Ở mục Kết nối đến, bấm **Cấp quyền**. Nhập dấu vân tay chứng chỉ của máy tính chính, được hiện trong Cài đặt ở mục Cài đặt chung.

Một máy tính được thêm theo cách này hiện trong cửa sổ máy tính chính như các máy khác. Có hai điểm khác: nó kết nối mà không phải chờ dưới dạng thẻ, và máy tính chính không kiểm tra máy nào đang trả lời ở địa chỉ đó. Chỉ dùng cách này trên mạng mà bạn tin tưởng. Chi tiết hơn có trong [Thêm một máy tính](/docs/adding-a-computer/).

## Sau khi ngủ, khởi động lại hoặc đổi mạng

- Một máy tính bạn đã thêm tự kết nối lại sau khi khởi động lại hoặc thức dậy. RoamKey khởi động ở chế độ nền khi bạn đăng nhập, trừ khi bạn đã tắt **Mở khi đăng nhập**.
- Khi máy tính chính ngủ hoặc thoát, các máy tính khác hiện “Máy tính chính đang ngoại tuyến” và tự phục hồi khi nó trở lại.
- Một máy tính đã chuyển sang mạng khác sẽ tự kết nối lại khi nó trở về cùng mạng cục bộ với máy tính chính. Ở phiên bản 0.19.0, đôi khi phải khởi động lại RoamKey để được như vậy; điều này đã được sửa kể từ đó. Nếu vẫn xảy ra, hãy thoát RoamKey trên máy tính đó rồi mở lại.

## Khi kết nối bị mất lúc bạn đang gõ

Một lần mất kết nối ngắn không làm mất phím hay lặp phím: RoamKey gửi lặp lại mỗi lần nhấn phím và mỗi cú bấm cho đến khi máy tính kia xác nhận. Nếu kết nối bị mất quá 5 giây, bàn phím và chuột quay về máy tính chính, và một thông báo cho biết có bao nhiêu lần nhấn phím chưa tới nơi. Hãy xem trên máy tính kia đang có gì và gõ lại phần còn thiếu. Cả hai máy tính đều cần phiên bản có tính năng này; xem [Gõ phím khi kết nối kém](/docs/arranging-computers/#typing-over-a-poor-connection).

## Nếu vẫn không được

RoamKey ghi nhật ký trên mỗi máy tính; [Dòng lệnh](/docs/command-line/) cho biết nó nằm ở đâu. [Mở một issue trên GitHub](https://github.com/xanto-ai/roamkey/issues) và cho biết bạn dùng những hệ điều hành nào và mỗi cửa sổ hiện gì.
