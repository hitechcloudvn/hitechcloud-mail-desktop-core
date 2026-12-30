<p align="center"><img src="images/banner-vi.png" alt="hitechcloud-mail-core"></p>

# Showcase: hitechcloud-mail-core

[English](SHOWCASE.md) · **Tiếng Việt** · [Về README](../../README.vi.md)

Lõi thư mà mọi ứng dụng HiTechCloud Mail đều chạy, viết bằng Rust, không giao diện.

Tải về: [PowerPoint](hitechcloud-mail-desktop-core-vi.pptx) · [PDF](hitechcloud-mail-desktop-core-vi.pdf)

Bộ đầy đủ: [PowerPoint](hitechcloud-mail-desktop-core-day-du-vi.pptx) · [PDF](hitechcloud-mail-desktop-core-day-du-vi.pdf) · [Catalog](hitechcloud-mail-desktop-core-catalog-vi.pdf) · [Sổ tay kỹ thuật](hitechcloud-mail-desktop-core-so-tay-ky-thuat-vi.pdf) · [Tài liệu tiếng Việt](../vi/README.md)

## Một lõi thay vì bốn

| Trước đây | Với dự án này |
| --- | --- |
| Mỗi ứng dụng tự đồng bộ và đọc thư một kiểu | Mọi ứng dụng chung mã, chung bộ kiểm thử |
| Vá bảo mật phải làm lại cho từng nền tảng | Vá một lần, ứng dụng nào cũng nhận bản mới |
| Lập trình viên điện thoại phải cài Rust | iOS và Android dùng bản dựng sẵn có mã kiểm |

## Lõi lo những gì

<img src="images/features-vi.png" alt="Tài khoản; Thư; Gửi thư; Độ tin cậy; Trên máy; Bí mật">

## Từ Rust đến ứng dụng

<img src="images/flow-vi.png" alt="Crate lõi → Crate FFI → Bản phát hành → Ứng dụng">

## Cấu trúc

| Thành phần | Nhiệm vụ |
| --- | --- |
| crates/hitechcloud-mail-core | Lõi thư và giao diện Provider |
| crates/hitechcloud-mail-ffi | Lớp nối cho Swift và Kotlin |
| Package.swift, Sources/ | Gói Swift mà iOS phụ thuộc |
| android/kotlin | API Kotlin được sinh ra |
| scripts/ | Dựng cho iOS, Android và script phát hành |
| docs/ | API Swift, thông báo đẩy, liên kết, kiểm thử, phát hành |

## Bắt đầu sửa lõi

1. Cài Rust bằng rustup rồi clone repo
2. Chạy cargo test --workspace, không cần mạng
3. Chạy scripts/local-core.sh on trong ứng dụng để thử bản của bạn
4. Commit tệp Swift và Kotlin sinh ra cùng thay đổi Rust

```bash
gh repo clone hitechcloudvn/hitechcloud-mail-desktop-core core
cd core

# check a change
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace

# bindings for the phone apps
./scripts/build-ios-core.sh
./scripts/build-android-core.sh
```

## Cần nhớ

- **Không có giao diện.** Phải dùng qua một trong các ứng dụng hoặc ứng dụng của bạn
- **Tệp sinh tự động.** API Swift và Kotlin do công cụ sinh ra, không sửa tay
- **Kiểm thử thật nằm riêng.** Bài thử IMAP, SMTP cần máy chủ cục bộ, xem docs/testing.md

## Xem trước bài giới thiệu

[<img src="images/deck-vi.png" alt="Xem trước bài giới thiệu">](hitechcloud-mail-desktop-core-vi.pdf)
