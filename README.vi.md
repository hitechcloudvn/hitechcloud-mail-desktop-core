# hitechcloud-mail-core

[English](README.md) · **Tiếng Việt**

> **HiTechCloud Mail** là bản chỉnh sửa của một dự án mã nguồn mở, do [HiTechCloud](https://hitechcloud.vn) đổi thương hiệu theo cùng giấy phép GPL-3.0-or-later. Dự án gốc và tác giả được ghi trong [NOTICE](NOTICE), các thay đổi trong [CHANGES-HITECHCLOUD.md](CHANGES-HITECHCLOUD.md).

Lõi thư của HiTechCloud Mail, viết bằng Rust, không có giao diện. Mọi ứng dụng đều chạy trên lõi này:

| Ứng dụng | Cách dùng lõi |
| --- | --- |
| [Mac, Windows, Linux](https://github.com/hitechcloudvn/hitechcloud-mail-desktop) | Thư viện Rust |
| [Android](https://github.com/hitechcloudvn/hitechcloud-mail-android) | API Kotlin trên thư viện dựng sẵn (UniFFI) |
| [iPhone và iPad](https://github.com/hitechcloudvn/hitechcloud-mail-ios) | Gói Swift trên XCFramework dựng sẵn (UniFFI) |
| [HarmonyOS](https://github.com/hitechcloudvn/hitechcloud-mail-harmony) | Mô-đun Node-API cho ArkTS |

## Lõi làm gì

- **Tài khoản.** Gmail, Microsoft, IMAP, SMTP và JMAP, tự tìm máy chủ từ địa chỉ. Gmail và Outlook đăng nhập được qua HiTechCloud ID, nên ứng dụng không mang khoá của nhà cung cấp nào.
- **Thư.** MIME, cuộc trò chuyện, nhãn và thư mục, tìm kiếm, bộ lọc, nhóm hộp thư đến, Người gác cổng, chặn người gửi, cảnh báo lừa đảo.
- **Gửi thư.** Hoàn tác gửi, gửi sau, thư nháp, bí danh, chữ ký và mẫu thư.
- **Độ tin cậy.** Kết quả SPF, DKIM, DMARC; logo BIMI cùng chứng chỉ xác minh (VMC); S/MIME và OpenPGP.
- **Trên máy.** Kho thư mã hoá, hàng đợi khi ngoại tuyến, tạm ẩn và nhắc lại.

Thư và phiên đăng nhập ở lại trên thiết bị. Bí mật chỉ nằm trong kho khoá của hệ điều hành, kho thư được mã hoá bằng khoá lưu ở đó, và không có bí mật nào vào nhật ký.

## Kiểm tra một thay đổi

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

Cách dựng cho iOS và Android, cách phát hành và cấu trúc thư mục có trong [README tiếng Anh](README.md).

## Giấy phép

GPL-3.0-or-later ([LICENSE](LICENSE)), kèm điều khoản bổ sung cho các kho ứng dụng ([APP_STORE_EXCEPTION.md](APP_STORE_EXCEPTION.md)). Báo lỗ hổng bảo mật theo [SECURITY.md](SECURITY.md); hỗ trợ tại [HiTechCloud Support](https://support.hitechcloud.vn).
