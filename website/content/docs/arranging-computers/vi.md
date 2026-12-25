---
title: "Sắp xếp các máy tính đúng như chúng nằm trên bàn của bạn"
description: "Kéo các ô trên khung sắp xếp của máy tính chính để đặt cạnh màn hình nào dẫn tới máy nào. Cách các ô di chuyển, cách con trỏ chuyển sang và các giới hạn."
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: "Tiêu đề của trang này về việc sắp xếp máy tính, cạnh logo RoamKey trên nền tối"
product: 0.19.2
order: 4
guide: [arranging-computers, typing-over-a-poor-connection]
related: [docs/adding-a-computer, docs/changing-the-host, docs/os-support]
---

Trên máy tính chính, cửa sổ chính hiện một khung sắp xếp với mỗi máy tính một ô. Hãy kéo các ô cho đến khi chúng khớp với vị trí các máy tính trên bàn của bạn. Hai ô có chung một cạnh là hàng xóm của nhau: đẩy con trỏ qua cạnh đó là nó chuyển sang máy tính kia. Phần sắp xếp được lưu tự động.

![Kéo ô của một máy tính sang phía khác trên khung sắp xếp; đường viền nét đứt cho thấy vị trí nó sẽ nằm](/media/arrange.en.webp)

## Các ô

Ô của chính máy tính chính được đánh dấu **Máy tính chính**. Mỗi ô hiện tên máy tính trên hình nền màn hình của chính máy đó, mặc định là nét sắc. Đưa con trỏ lên một ô và hình nền chuyển thành kính mờ trong khoảng 0,2 giây; rời đi thì nó sắc nét lại. Ô của máy này trên màn hình đầu tiên và trong cửa sổ của một máy được điều khiển cũng hoạt động như vậy. Ô chưa kết nối bị làm xám và ghi “Ngoại tuyến”.

## Máy tính mới được đặt ở đâu

Các ô nằm trên một lưới gồm các ô vuông bằng nhau, mỗi máy tính một ô. Không có giới hạn số máy tính bạn có thể sắp xếp.

Một máy tính bạn kéo vào sẽ nằm ở nơi bạn thả thẻ của nó. Một máy tính bạn thêm bằng **Thêm** trong menu của thẻ sẽ lấy ô trống gần máy tính chính nhất mà chạm vào một máy tính đã có trên khung sắp xếp, nên các máy được thêm lần lượt theo cách này sẽ được đặt theo thứ tự bạn thêm chúng. Bốn máy đầu tiên được đặt ở bên phải, rồi bên trái, rồi bên dưới, rồi bên trên máy tính chính. Các máy sau lấp các góc và vòng ngoài kế tiếp.

![Cách sắp xếp mở rộng từ ba máy tính trên một hàng lên năm máy rồi lên chín máy quanh máy tính chính, và con trỏ lần lượt đi tới từng máy qua các cạnh chung](/media/grid-nine.webp)

## Di chuyển một ô

- Kéo một ô (kể cả ô của chính máy tính chính) rồi thả ra. Đường viền nét đứt cho thấy vị trí nó sẽ nằm. Thả vào phần giữa của một ô khác thì hai ô đổi chỗ cho nhau. Thả vào giữa hai ô nằm cạnh nhau, theo hàng ngang hoặc chồng dọc, gần cạnh chung của chúng, thì nó chen vào giữa: các ô ở một phía dịch ra phía ngoài một vị trí, và mọi thứ giữ nguyên thứ tự. Thả vào chỗ trống thì nó nằm ở vị trí gần nhất mà chạm vào một máy tính khác.
- Hoặc chọn một ô rồi nhấn phím mũi tên, hoặc mở menu trên ô và chọn **Di chuyển sang trái**, **Di chuyển sang phải**, **Di chuyển lên** hay **Di chuyển xuống**. Ô di chuyển một ô lưới, hoặc đổi chỗ với máy tính đang ở ô đó. Nếu ô đó không dùng được, ô được đưa tới chỗ dùng được gần nhất theo hướng đó. Khi không có chỗ nào, bạn thấy “Không còn chỗ ở phía đó”.
- Các máy tính luôn nằm trong một khối liền nhau. Khi một lần di chuyển sẽ để một máy tính đứng riêng một mình, nó bị kéo lại sát các máy khác. Đường viền nét đứt cho thấy vị trí cuối cùng.
- Phần sắp xếp mới có hiệu lực với con trỏ ngay lập tức và được lưu tự động. Nó giữ nguyên sau khi khởi động lại, và khi một máy tính ngoại tuyến rồi trở lại.

![Một ô đang được kéo vào giữa hai máy tính, và các ô ở một phía dịch ra nhường chỗ cho nó](/media/window-insert.en.webp)

## Di chuyển con trỏ giữa các máy tính

Đẩy con trỏ qua cạnh mà hai ô có chung và nó chuyển sang máy hàng xóm, ở đúng độ cao hoặc độ rộng tương ứng. Các góc không nối với nhau, và một cạnh không có hàng xóm sẽ giữ con trỏ lại trong màn hình.

Con trỏ có thể đi qua nhiều máy tính liên tiếp (máy tính chính, rồi B, rồi C) và quay lại theo đường cũ. Đó luôn là bàn phím và chuột của máy tính chính. Một máy tính có nhiều màn hình được tính là một ô; con trỏ chuyển sang ở cạnh ngoài cùng của toàn bộ màn hình làm việc của máy đó.

Văn bản trong bảng nhớ tạm cũng được chia sẻ với các máy tính không nằm cạnh máy tính chính, theo các công tắc thông thường. Sao chép và kéo tệp hoạt động giữa các máy Mac và máy tính Windows; xem [Sao chép và kéo tệp](/docs/copying-files/).

Nếu một máy tính ở giữa đường đang ngoại tuyến, con trỏ đi thẳng qua nó tới máy tính trực tuyến kế tiếp. Một máy tính chỉ tới được bằng cách đi vòng qua máy ngoại tuyến thì tạm thời không tới được. Ô của nó ghi “Có máy tính ở giữa đang ngoại tuyến nên con trỏ chưa thể tới được”.

![Một máy tính đang ngoại tuyến, và ô phía sau nó báo rằng hiện chưa thể tới được](/media/window-unreachable.en.webp)

## Menu trên một ô

- **Nhận dạng** làm máy tính đó hiện tên của nó trên màn hình của chính nó trong vài giây. Chức năng này chỉ có với các máy tính chạy phiên bản có chức năng này.
- **Chi tiết…** mở **Cài đặt** với dòng của máy tính đó được mở rộng.
- **Xóa** yêu cầu bạn xác nhận rồi gỡ máy tính khỏi khung sắp xếp; máy đó không còn được thêm trên máy tính chính này nữa. Máy tính quay về màn hình chính của nó, và các máy khác khép lại chỗ trống. Nó không tự quay lại: sau lần **Tìm** tiếp theo, nó hiện lại ở mục **Máy tính đang chờ được thêm**, và bạn phải thêm lại nó. Khi đó nó được đặt lại từ đầu, không phải ở ô cũ. Máy tính chính không xóa được, và máy tính bạn thêm bằng địa chỉ IP cũng vậy (hãy xóa máy đó trong **Cài đặt**).

![Menu đang mở của một ô, có bốn mục di chuyển, cùng “Nhận dạng”, “Chi tiết” và “Xóa”](/media/window-menu.en.webp)

**Vừa với cửa sổ**, một nút trên khung sắp xếp, đổi lại tỷ lệ của khung. Khi có nhiều ô, bạn có thể phóng to và cuộn.

Tùy chọn **Vị trí** của một kết nối (trong **Cài đặt** và trên dòng lệnh) vẫn hoạt động. Giờ nó có nghĩa là “ô nằm ngay cạnh máy tính chính ở phía đó”. Nếu đã có một máy tính ở đó, hai máy đổi chỗ cho nhau.

## Hình nền trên các ô

Một ô có thể hiện hai thứ, và chúng đến theo hai đường khác nhau.

- **Hình nền sắc nét.** Mỗi máy tính tạo một bản thu nhỏ của hình nền, tối đa 640 pixel ở cạnh dài nhất. Máy tính chính lấy nó qua kết nối được mã hóa, và chỉ từ máy tính mà nó đang kết nối vào lúc đó. Nó không bao giờ được đưa vào thông báo trên mạng cục bộ, và không bao giờ được đưa cho máy tính đang chờ được thêm hay cho bất kỳ máy tính nào khác. Nó chỉ được giữ trong bộ nhớ, không ghi lên đĩa và không ghi vào nhật ký. Bản thân tệp hình nền không bao giờ rời khỏi máy tính. Máy tính chính lấy nó khi một máy tính kết nối và khi màu của nó đổi, và hỏi lại mỗi 30 giây; khi không có cửa sổ nào mở thì không lấy gì. Cả hai máy đều cần phiên bản này: với máy chạy bản cũ hơn, ô giữ các khối màu.
- **Các khối màu.** Mỗi máy tính cũng tính 40 khối màu (8 cột, 5 hàng; mỗi khối là màu trung bình của phần hình nền tương ứng) và đưa chúng vào thông báo của mình trên mạng cục bộ. Chỉ 40 màu này là công khai. Từ 40 khối đó không thể đọc ra chữ hay khuôn mặt, nhưng mọi thiết bị khác trong cùng mạng đều thấy được chúng.

Cho đến khi bản sắc nét tới nơi, ô hiện một bản mờ làm từ 40 khối màu. Khi hoàn toàn không có hình nền, ô được gán một màu riêng, không bao giờ đổi với máy tính đó.

Khi một hình nền có cả bản sáng và bản tối, ô hiện bản đang dùng trên màn hình làm việc của máy tính đó: bản bạn cố định trong cài đặt hệ thống, hoặc nếu không thì bản đi với chế độ sáng hay tối. Việc đổi hình nền, hoặc đổi chế độ sáng và tối, đến máy tính chính trong khoảng 20 giây, hoặc đến khoảng 50 giây với bản sắc nét nếu một thông báo bị mất.

Không đọc được hình nền nếu đó là một màu đơn, hình nền video hoặc một vài định dạng tệp. Hình nền cũng không được đọc khi tệp nằm ở nơi khiến macOS hỏi quyền: ổ đĩa ngoài hoặc ổ mạng, các thư mục Desktop, Documents hay Downloads, và iCloud. RoamKey không đọc từ những nơi đó, để không hiện lời nhắc cấp quyền. Ô hiện màu riêng của nó cho đến khi bạn chuyển tệp sang nơi khác.

Giao diện không có công tắc cho việc này. Biến môi trường `ROAMKEY_NO_WALLPAPER`, dành cho việc thử nghiệm, làm máy tính hoạt động như thể nó không có hình nền đọc được: nó không gửi dạng nào cả.

## Gõ phím khi kết nối kém

Khi bạn điều khiển một máy tính khác, mỗi lần nhấn phím và mỗi cú bấm chuột đều được đánh số và gửi lặp lại cho đến khi máy đó xác nhận. Vì vậy, một lần mất mạng ngắn không làm mất phím hay lặp phím: những gì bạn đã gõ được thực hiện đúng thứ tự ngay khi đường truyền hồi phục.

- Nếu kết nối bị mất quá 5 giây, chuột và bàn phím quay về máy tính chính. Một thông báo cho biết có bao nhiêu lần nhấn phím chưa tới nơi và của máy tính nào, không bao giờ nói đó là những phím nào. Chúng không tự được gõ lại sau đó, vì lúc ấy có thể bạn đang làm việc ở chỗ khác. Hãy xem trên máy tính đó đang có gì và gõ lại phần còn thiếu.
- Phím tắt để lấy lại chuột luôn hoạt động, kể cả khi kết nối đang mất.
- Cả hai máy tính đều cần phiên bản có tính năng này. Nếu một trong hai bên chạy phiên bản cũ hơn, phím hoạt động như trước.
- Tính năng này đã được kiểm tra giữa các máy Mac, chưa được kiểm tra trên máy tính Windows hay Linux thật.

## Giới hạn

- Kéo tệp từ một máy tính được điều khiển sang một máy tính được điều khiển khác không được hỗ trợ; hãy dùng sao chép và dán. Việc kéo tệp từ máy tính chính qua một máy tính tới một máy tính xa hơn chưa được xác minh.
- Khi một nút chuột đang được giữ, chẳng hạn lúc chọn văn bản hoặc kéo một cửa sổ, con trỏ không chuyển từ máy tính được điều khiển này sang máy kế tiếp. Nó ở lại trong cạnh màn hình của máy đầu tiên. Hãy nhả nút rồi đẩy lại. Việc kéo tệp bắt đầu trên máy tính chính là ngoại lệ.
- Một máy tính chạy phiên bản có trước khung sắp xếp vẫn hoạt động như trước. Chỉ vào được máy đó khi nó nằm ngay cạnh máy tính chính, và không dùng nó làm đường đi qua tới máy tính khác được. Nó không có **Nhận dạng** và không thể tiếp quản hay bị tiếp quản làm máy tính chính.
- Việc sắp xếp nhiều máy tính chưa được kiểm tra trên Linux. Khung sắp xếp, việc chuyển qua nhiều máy tính và các ô hình nền có thể không hoạt động ở đó như mô tả.
- Chỉ sửa bảng `[arrangement]` trong tệp cấu hình bằng tay khi RoamKey không chạy. Thay đổi thực hiện khi nó đang chạy không có hiệu lực và bị ghi đè lần tới RoamKey lưu phần sắp xếp. Xem [Tệp cấu hình](/docs/configuration/).
