<p align="center"><img src="docs/presentation/images/banner-vi.png" alt="hitechcloud-mail-core: Lõi thư mà mọi ứng dụng HiTechCloud Mail đều chạy, viết bằng Rust, không giao diện"></p>

# hitechcloud-mail-core

[English](README.md) · **Tiếng Việt**

Thư viện này lo mọi việc về thư trừ màn hình: tài khoản, đồng bộ, tìm kiếm, kho mã hoá, gửi thư, chữ ký và kiểm tra người gửi. Ứng dụng máy tính dùng nó như một crate Rust, iOS và Android dùng qua Swift và Kotlin, HarmonyOS qua mô-đun Node-API. Đây là bản chỉnh sửa của một lõi mã nguồn mở, có ghi công bên dưới.

**Showcase**: [tính năng, luồng xử lý, thành phần](docs/presentation/SHOWCASE.vi.md) · **Bài giới thiệu**: [PowerPoint](docs/presentation/hitechcloud-mail-desktop-core-vi.pptx), [PDF](docs/presentation/hitechcloud-mail-desktop-core-vi.pdf)

**Tài liệu đầy đủ**: [mục lục](docs/vi/README.md) · [giới thiệu](docs/vi/GIOI-THIEU.md) · [hướng dẫn sử dụng](docs/vi/HUONG-DAN-SU-DUNG.md) · [kỹ thuật](docs/vi/KY-THUAT.md) · trình chiếu [PowerPoint](docs/presentation/hitechcloud-mail-desktop-core-day-du-vi.pptx), [PDF](docs/presentation/hitechcloud-mail-desktop-core-day-du-vi.pdf) · [catalog](docs/presentation/hitechcloud-mail-desktop-core-catalog-vi.pdf) · [sổ tay kỹ thuật](docs/presentation/hitechcloud-mail-desktop-core-so-tay-ky-thuat-vi.pdf)

<p align="center"><img src="docs/presentation/images/features-vi.png" alt="Lõi lo những gì: Tài khoản; Thư; Gửi thư; Độ tin cậy; Trên máy; Bí mật"></p>

## Cách hoạt động

<p align="center"><img src="docs/presentation/images/flow-vi.png" alt="Crate lõi → Crate FFI → Bản phát hành → Ứng dụng"></p>

## Nguồn gốc

> **HiTechCloud Mail** là bản chỉnh sửa của một dự án mã nguồn mở, do [HiTechCloud](https://hitechcloud.vn) đổi thương hiệu theo cùng giấy phép GPL-3.0-or-later. Dự án gốc và tác giả được ghi trong [NOTICE](NOTICE), các thay đổi trong [CHANGES-HITECHCLOUD.md](CHANGES-HITECHCLOUD.md).

## Ai dùng lõi này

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

## Cấu trúc

| Đường dẫn | Nội dung |
| --- | --- |
| `crates/hitechcloud-mail-core` | Lõi thư: mô hình thư, giao diện `Provider`, các nhà cung cấp, kho mã hoá, gửi thư, tạm ẩn, chữ ký. `lib.rs` liệt kê từng mô-đun |
| `crates/hitechcloud-mail-ffi` | Lõi cho Swift và Kotlin qua [UniFFI](https://mozilla.github.io/uniffi-rs): một đối tượng `Engine` và một `SecretStore` do ứng dụng cài đặt |
| `Package.swift`, `Sources/HiTechCloudMailCore` | Gói Swift mà iOS dùng. API Swift được sinh ra, không sửa tay |
| `scripts/build-ios-core.sh` | Dựng XCFramework và sinh API Swift |
| `scripts/build-android-core.sh`, `android/kotlin` | Dựng thư viện cho Android (arm64-v8a, x86_64) và sinh API Kotlin |
| `scripts/release` | Phát hành một phiên bản |
| [`docs/`](docs) | [Kiểm thử](docs/testing.md), [Swift](docs/swift.md), [thông báo đẩy](docs/push.md), [liên kết tới thư](docs/links.md), [kho trên máy](docs/local-store.md), [phát hành](docs/releasing.md) (tiếng Anh) |

## Kiểm tra một thay đổi

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

Kiểm thử dùng dữ liệu mẫu và địa chỉ `example.com`, không ra mạng, không đụng tới hộp thư thật hay kho khoá.

## Ứng dụng dùng lõi thế nào

Ứng dụng nào cũng dùng một bản phát hành. Khi thử thay đổi, `scripts/local-core.sh on` trong repo ứng dụng trỏ sang bản mã nguồn nằm cạnh (`../core`), `off` quay về bản phát hành.

**Máy tính** phụ thuộc vào crate theo tag, khai trong `Cargo.toml`:

```toml
hitechcloud-mail-core = { git = "https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core", tag = "v<phiên-bản>" }
```

**iOS** dùng gói Swift theo URL của repo này và đúng một phiên bản. **Android** tải `HiTechCloudMailCoreAndroid.zip` với phiên bản và mã kiểm cố định. **HarmonyOS** dựng crate `hitechcloud-mail-ffi` từ một commit cố định trong mô-đun `native/` của nó. Nhờ vậy ứng dụng iOS và Android dựng được mà không cần Rust.

## Dựng cho iOS

Cần Xcode và rustup:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim   # một lần
./scripts/build-ios-core.sh
```

Lệnh tạo `HiTechCloudMailFFI.xcframework` (không đưa vào git) và `Sources/HiTechCloudMailCore/HiTechCloudMailCore.swift` (có trong git, commit cùng thay đổi Rust).

## Dựng cho Android

Cần Android NDK, cargo-ndk và rustup:

```sh
rustup target add aarch64-linux-android x86_64-linux-android   # một lần
cargo install cargo-ndk                                        # một lần
./scripts/build-android-core.sh
```

Lệnh tạo `android/jniLibs` (không đưa vào git) và tệp Kotlin trong `android/kotlin` (có trong git).

## Phát hành

`./scripts/release <phiên-bản>` kiểm tra lõi, đóng gói XCFramework, cập nhật `Package.swift`, gắn tag và tạo GitHub Release với ghi chú lấy từ [CHANGELOG.md](CHANGELOG.md). Chi tiết ở [docs/releasing.md](docs/releasing.md).

## Giấy phép

GPL-3.0-or-later ([LICENSE](LICENSE)), kèm điều khoản bổ sung cho các kho ứng dụng ([APP_STORE_EXCEPTION.md](APP_STORE_EXCEPTION.md)). Báo lỗ hổng bảo mật theo [SECURITY.md](SECURITY.md); hỗ trợ tại [HiTechCloud Support](https://support.hitechcloud.vn).

## Tài liệu dự án

[Giấy phép](LICENSE) · [Thông báo pháp lý](NOTICE) · [Chính sách bảo mật](SECURITY.md) · [Đóng góp](CONTRIBUTING.md) · [Quy tắc ứng xử](CODE_OF_CONDUCT.md) · [Hỗ trợ](SUPPORT.md) · [Nhật ký thay đổi](CHANGELOG.md)
