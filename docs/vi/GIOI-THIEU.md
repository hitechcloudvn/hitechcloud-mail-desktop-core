# Giới thiệu lõi thư HiTechCloud Mail

Lõi thư (`hitechcloud-mail-core`) là thư viện Rust làm phần việc với thư cho mọi ứng dụng HiTechCloud Mail: kết nối máy chủ, đọc, gửi, lưu, tìm kiếm và kiểm tra độ tin cậy. Thư viện không có giao diện. Ứng dụng máy tính, iOS, Android và HarmonyOS vẽ màn hình của riêng mình rồi gọi vào đây.

Tài liệu này mô tả bản `0.1.144-hitechcloud.1`, phát hành ngày 30/12/2026.

## Dành cho ai

| Bạn là | Bạn tìm được gì |
| --- | --- |
| Người ra quyết định kỹ thuật | Phạm vi, giới hạn, giấy phép và cách cập nhật của lõi thư |
| Lập trình viên Rust | Crate dùng thẳng, có kho mã hoá và máy chủ thư giả để kiểm thử |
| Lập trình viên iOS, Android | Gói dựng sẵn cho Swift và Kotlin, không cần cài Rust |
| Lập trình viên HarmonyOS | Mẫu nối qua Node-API trong ứng dụng HarmonyOS của chúng tôi |
| Người đóng góp mã | Sơ đồ mã nguồn, cách dựng, kiểm thử và phát hành |

## Vấn đề và cách giải quyết

Thư điện tử có nhiều giao thức. Gmail có API riêng, Microsoft kết hợp IMAP với Graph, nhà cung cấp khác dùng IMAP hoặc JMAP. Nếu mỗi ứng dụng tự viết phần này, cùng một lỗi phải sửa nhiều lần và mỗi nơi chạy một kiểu.

Lõi thư gom phần đó về một chỗ:

- Mọi nhà cung cấp cùng theo một giao diện tên là `Provider`. Ứng dụng không cần biết tài khoản thuộc loại nào.
- Một lỗi sửa trong lõi thư đi tới từng ứng dụng khi ứng dụng đó nâng phiên bản.
- Ứng dụng điện thoại tải gói dựng sẵn, đối chiếu mã kiểm SHA-256 rồi dùng.

## Bốn ứng dụng đang dùng

| Ứng dụng | Cách nối | Phiên bản ứng dụng đã xem | Lõi thư đang ghim |
| --- | --- | --- | --- |
| HiTechCloud Mail cho Mac, Windows, Linux | Crate Rust | 0.1.91-hitechcloud.4 | 0.1.143-hitechcloud.1 |
| HiTechCloud Mail cho iOS | Gói Swift | 1.0.0-hitechcloud.8 | 0.1.143-hitechcloud.1 |
| HiTechCloud Mail cho Android | Thư viện và mã Kotlin | 0.1.8-hitechcloud.1 | 0.1.143-hitechcloud.1 |
| HiTechCloud Mail cho HarmonyOS | Mô-đun Node-API | 0.5.0-hitechcloud.1 | 0.1.143-hitechcloud.1 |

Bảng ghi theo mã nguồn của bốn ứng dụng vào ngày 30/12/2026. Lúc đó chưa ứng dụng nào chuyển sang bản 0.1.144.

## Tính năng

### Tài khoản và kết nối

- Gmail qua API của Google, Microsoft qua IMAP và Graph, JMAP (Fastmail trước tiên), và mọi máy chủ IMAP kèm SMTP.
- Tự tìm máy chủ từ địa chỉ thư, chỉ qua HTTPS.
- Hộp thư dùng chung của Microsoft, bí danh, và không gian để gom tài khoản.
- Đăng nhập Google và Microsoft bằng trang của nhà cung cấp, hoặc bằng mật khẩu ứng dụng khi nhà cung cấp yêu cầu.

### Đọc và sắp xếp

- Xếp thư thành cuộc trò chuyện, đọc phần đã lưu khi không có mạng.
- Các thao tác Xong, Tạm ẩn, gắn sao, gắn nhãn, chuyển thư, thư rác, thùng rác.
- Bộ lọc, Nhóm hộp thư đến, nhóm theo người gửi, ghi chú riêng trên máy.
- Tìm theo người, ngày, nhãn, tệp đính kèm, kích thước và cụm từ.

### Soạn và gửi

- Hoàn tác gửi trong tối đa 60 giây, Gửi sau, mẫu thư, chữ ký có hình.
- Thư chờ mạng được giữ trên đĩa, nên đóng ứng dụng không làm mất thư.
- Nhắc khi nội dung có nói tới tệp mà chưa đính kèm. Danh sách từ có tiếng Việt, ví dụ "đính kèm", "gửi kèm".

### Tin cậy và bảo mật

- Kết quả DMARC, logo đã xác minh theo BIMI, dấu hiệu lừa đảo, Người gác cổng, chặn người gửi.
- Ký và mã hoá thư bằng S/MIME hoặc OpenPGP.
- Kho mã hoá trên máy, khoá nằm trong kho khoá của hệ điều hành.

## Giới hạn hiện tại

- Không có giao diện. Bạn phải tự viết màn hình.
- Phiên bản còn ở dãy 0.x. Bản mới có thể đổi API, và CHANGELOG ghi thay đổi đó dưới mục Breaking.
- Mọi lệnh của lớp nối đều chờ đến khi xong. Hãy gọi ngoài luồng giao diện.
- Kho thư SQLite mới dùng được từ Rust. Swift, Kotlin và Node-API vẫn dùng kho bản ghi cũ, giữ 300 dòng mới nhất mỗi hộp thư.
- Chép thư giữa hai tài khoản chỉ chạy khi tài khoản nhận là IMAP hoặc Microsoft (trừ hộp thư dùng chung), và mới gọi được từ Rust.
- Thông báo đẩy đã có mã ở lõi thư, nhưng dịch vụ chuyển tiếp chưa vận hành. Ứng dụng hiện tự hỏi thư mới.
- Đăng nhập Gmail và Outlook qua HiTechCloud ID cần được bật ở phía máy chủ. Khi chưa bật, Gmail dùng mật khẩu ứng dụng.
- Lõi thư không kiểm tra việc thu hồi chứng chỉ logo.
- iOS cần bản 26 trở lên. Android cần API 29 trở lên, trên chip arm64-v8a hoặc x86_64.
- Gói iOS và HarmonyOS của các ứng dụng chưa ký. Ứng dụng HarmonyOS chưa chạy trên máy thật.

## Nguồn gốc và giấy phép

<!-- hitechcloud:keep -->
HiTechCloud Mail và lõi thư này là bản sửa đổi từ dự án mã nguồn mở Nimbra (github.com/nimbra-mail/core), bắt đầu từ bản v0.1.132 ngày 26/12/2026. Nhóm Nimbra không phát hành, không chứng thực và không hỗ trợ bản này. Lịch sử mã nguồn gốc được giữ đủ.
<!-- /hitechcloud:keep -->

Mã nguồn theo giấy phép GPL-3.0 trở lên, kèm quyền bổ sung cho cửa hàng ứng dụng. Nếu bạn phát hành ứng dụng có lõi thư này, ứng dụng phải công bố mã nguồn theo cùng giấy phép. Xem [LICENSE](../../LICENSE), [NOTICE](../../NOTICE) và [APP_STORE_EXCEPTION.md](../../APP_STORE_EXCEPTION.md).

## Liên hệ

- Trang chủ: hitechcloud.vn
- Hỗ trợ: support.hitechcloud.vn
- Mã nguồn: github.com/hitechcloudvn/hitechcloud-mail-desktop-core
- Lỗ hổng bảo mật: báo riêng qua mục Security advisories trên GitHub, theo [SECURITY.md](../../SECURITY.md)
