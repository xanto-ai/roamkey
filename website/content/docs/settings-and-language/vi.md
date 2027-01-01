---
title: "Cài đặt RoamKey và cách đổi ngôn ngữ"
description: "Mỗi thiết lập nằm ở đâu trong cửa sổ Cài đặt, cách chuyển giao diện giữa 18 ngôn ngữ, và những gì bản dịch chưa bao phủ."
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: "Tiêu đề của trang này về cài đặt và ngôn ngữ, cạnh logo RoamKey trên nền tối"
product: 0.19.5
order: 8
guide: [settings, language]
related: [docs/configuration, docs/clipboard-sync, docs/installation]
---

Hãy mở **Cài đặt** bằng nút Cài đặt trên thanh tiêu đề của cửa sổ RoamKey. Các thiết lập được chia thành chín nhóm, từ trạng thái và Cài đặt chung đến Giới thiệu. Để đổi ngôn ngữ, hãy chọn một ngôn ngữ trong **Cài đặt › Cài đặt chung › Ngôn ngữ**: giao diện chuyển ngay, không cần khởi động lại, và lựa chọn được ghi nhớ.

## Các nhóm trong Cài đặt

![Nhóm “Cài đặt chung” trong cửa sổ Cài đặt: ngôn ngữ, tên máy và cổng, dấu vân tay chứng chỉ và “Mở khi đăng nhập”](/media/window-general.en.webp)

Trang cài đặt dài của các phiên bản trước giờ là cửa sổ **Cài đặt**. Mọi thứ vẫn còn đó, trong các nhóm sau:

| Nhóm | Nội dung |
| --- | --- |
| Trạng thái đọc và thực hiện thao tác nhập | Việc đọc và thực hiện thao tác nhập có đang bật hay không, kèm **Bật lại** |
| Cài đặt chung | **Ngôn ngữ**, tên máy và cổng, dấu vân tay chứng chỉ, **Mở khi đăng nhập** |
| Tự động nhả khi điều khiển máy khác | Ngưỡng nhả |
| Kết nối đi | **Thêm** (bằng địa chỉ IP), và mỗi kết nối một dòng với các tùy chọn riêng: chia sẻ bảng nhớ tạm và tệp, Command làm Control, phím bổ trợ bắt buộc để chuyển sang, địa chỉ kết nối |
| Kết nối đến | **Cấp quyền**, danh sách các máy tính đã cấp quyền, **Hỏi trước khi kết nối với máy tính chính** |
| Khám phá mạng | Khám phá mDNS |
| Quyền riêng tư của bảng nhớ tạm | Ứng dụng bị loại trừ |
| Phím tắt nhả | Tổ hợp phím nhả chuột |
| Giới thiệu | Phiên bản, bản dựng, mã nguồn |

Chọn **Chi tiết…** trên một ô của khung sắp xếp sẽ mở **Cài đặt** với dòng của máy tính đó được mở rộng.

Các trang này giải thích các tùy chọn: [Thêm một máy tính](/docs/adding-a-computer/) cho **Thêm** và **Cấp quyền**, [Ai được điều khiển một máy tính](/docs/who-may-control/) cho **Hỏi trước khi kết nối với máy tính chính**, [Đồng bộ bảng nhớ tạm hoạt động thế nào](/docs/clipboard-sync/) cho việc chia sẻ và các ứng dụng bị loại trừ, và [Tệp cấu hình](/docs/configuration/) cho các tùy chọn của một kết nối.

## Đổi ngôn ngữ

![Cửa sổ máy tính chính chuyển qua lại giữa các ngôn ngữ, rồi sang chế độ tối](/media/languages.webp)

Giao diện có sẵn bằng 18 ngôn ngữ. Mỗi ngôn ngữ được liệt kê trong bộ chọn ngôn ngữ bằng chính tên của nó:

English, 简体中文 (tiếng Trung giản thể), 繁體中文 (tiếng Trung phồn thể), Español (tiếng Tây Ban Nha), العربية (tiếng Ả Rập), Bahasa Indonesia (tiếng Indonesia), Português (Brasil) (tiếng Bồ Đào Nha, Brazil), Français (tiếng Pháp), 日本語 (tiếng Nhật), Русский (tiếng Nga), Deutsch (tiếng Đức), Italiano (tiếng Ý), Nederlands (tiếng Hà Lan), Polski (tiếng Ba Lan), Türkçe (tiếng Thổ Nhĩ Kỳ), Tiếng Việt (tiếng Việt), 한국어 (tiếng Hàn) và हिन्दी (tiếng Hindi).

Mục đầu tiên của bộ chọn, **Giống hệ thống**, là mặc định.

Lựa chọn được lưu dưới dạng `ui_language` trong `config.toml`, và các thông báo do RoamKey gửi dùng cùng ngôn ngữ đó. Kết quả in ra của dòng lệnh và nhật ký vẫn bằng tiếng Anh.

Tiếng Ả Rập được hiển thị từ phải sang trái. Khung sắp xếp không bị lật gương: một máy tính ở bên phải vẫn được vẽ ở bên phải, nên các hướng thật vẫn đúng.

## Giống hệ thống chọn thế nào

RoamKey xem qua danh sách ngôn ngữ ưu tiên của hệ thống và dùng ngôn ngữ đầu tiên mà nó có. Nếu nó không có ngôn ngữ nào trong đó, nó dùng tiếng Anh. Các biến thể vùng được ánh xạ về ngôn ngữ mà chúng thuộc về, và mỗi ngôn ngữ chỉ có một bản dịch:

- Tiếng Bồ Đào Nha của Bồ Đào Nha hiện tiếng Bồ Đào Nha của Brazil. Tiếng Tây Ban Nha từ bất kỳ vùng nào hiện bản dịch tiếng Tây Ban Nha duy nhất.
- Tiếng Trung với chữ phồn thể, hoặc từ Đài Loan, Hồng Kông hay Ma Cao, hiện tiếng Trung phồn thể. Mọi tiếng Trung khác hiện tiếng Trung giản thể.
- Với các ngôn ngữ hệ thống là tiếng Thụy Điển, rồi tiếng Đức, giao diện là tiếng Đức.

## Các hạn chế đã biết

- Một vài đoạn chữ đến từ GTK và libadwaita và không theo ngôn ngữ đã chọn trong RoamKey: menu ngữ cảnh của các ô nhập văn bản (Cut, Copy, Paste, Select All, Insert Emoji), gợi ý “Search” trong danh sách ứng dụng, chú giải của nút đóng thông báo, và tên nút do trình đọc màn hình đọc lên.
- Một ngôn ngữ chỉ được đưa ra nếu máy tính có phông chữ hiển thị được nó. Việc này được kiểm tra với tiếng Trung, Nhật, Hàn, Nga, Ả Rập và Hindi. Nếu ngôn ngữ hệ thống thiếu phông chữ, RoamKey dùng tiếng Anh.
- Nội dung các lời nhắc cấp quyền của macOS theo ngôn ngữ hệ thống, không theo ngôn ngữ đã chọn trong RoamKey.
- Desktop entry trên Linux và thông tin trong trung tâm phần mềm giữ nguyên các ngôn ngữ hiện có (tiếng Anh, tiếng Đức và tiếng Trung giản thể).
- Các bản dịch do AI tạo ra và chưa được người bản ngữ kiểm tra. Các kiểm tra tự động bao quát bản dịch bị thiếu, thuật ngữ nhất quán và chữ bị cắt, chứ không kiểm tra một câu đọc có tự nhiên hay không. Mọi chỉnh sửa đều được hoan nghênh.
