# Tài liệu kỹ thuật lõi thư

Tài liệu này dành cho người sửa lõi thư hoặc cần đánh giá nó. Số liệu đếm trên mã nguồn ngày 30/12/2026; mục "Cách đếm" ở cuối ghi lệnh.

## Kiến trúc

Lõi thư gồm hai crate Rust và các tệp sinh ra từ chúng.

![Từ crate lõi, qua crate lớp nối và bản phát hành, tới ứng dụng](../presentation/images/flow-vi.png)

- Ứng dụng máy tính viết bằng Rust và gọi thẳng `hitechcloud-mail-core`.
- Ứng dụng iOS, Android và HarmonyOS gọi `hitechcloud-mail-ffi`. Crate này gọi lại crate lõi.
- Crate lõi nối tới nhà cung cấp thư và ghi vào kho trên máy.

| Phần | Nhiệm vụ | Quy mô |
| --- | --- | --- |
| `crates/hitechcloud-mail-core` | Toàn bộ phần xử lý thư | 156 tệp `.rs`, 165.939 dòng |
| `crates/hitechcloud-mail-ffi` | Lớp nối cho Swift, Kotlin và Node-API | 31 tệp `.rs`, 20.065 dòng |
| `Sources/HiTechCloudMailCore` | Mã Swift sinh ra | 25.802 dòng |
| `android/kotlin` | Mã Kotlin sinh ra | 27.754 dòng |
| `vendor/imap-proto` | Bản sửa của thư viện đọc IMAP | Dựa trên 0.16.7 |

Số dòng tính cả kiểm thử, chú thích và dòng trống.

### Ba quy tắc chính

- Lõi thư không biết gì về giao diện. Chuỗi hiện cho người dùng do ứng dụng viết.
- Lớp nối mỏng. Logic nằm ở crate lõi, để ứng dụng máy tính và điện thoại chạy cùng một cách.
- Mọi lệnh đều đồng bộ. Lõi thư không kéo theo bộ chạy bất đồng bộ; ứng dụng tự chọn luồng.

## Giao diện Provider

`Provider` là trait Rust mà mọi nhà cung cấp phải theo. Nó khai báo các việc như liệt kê, tải, đổi trạng thái, lưu nháp và gửi. Phần lớn mã còn lại chỉ biết tới trait này.

| Nhà cung cấp | Mô-đun | Cách nối |
| --- | --- | --- |
| Gmail | `gmail`, `gmail_batch`, `quota` | Gmail API, đăng nhập OAuth có PKCE |
| Microsoft | `microsoft`, `graph`, `delegated` | IMAP để đọc; gửi qua Graph khi được phép, nếu không thì SMTP |
| IMAP | `imap_mail`, `imap_compress`, `smtp`, `tls` | IMAP và SMTP qua TLS |
| JMAP | `jmap` | HTTPS và JSON theo RFC 8620, RFC 8621 |

Mỗi nhà cung cấp quy thư mục về cùng bộ nhãn: `INBOX`, `SENT`, `DRAFT`, `TRASH`, `SPAM`, `ARCHIVE`. Trạng thái chưa đọc và gắn sao cũng thành nhãn. Nhờ vậy phần lọc, đếm và tìm chỉ viết một lần.

Hàm có sẵn cách làm mặc định thì nhà cung cấp không cần viết lại. Ví dụ `import_message` mặc định trả về `NoImport`, và chỉ phần IMAP viết việc thật. Microsoft dùng lại phần đó.

### IMAP

- CONDSTORE và QRESYNC (RFC 7162) giúp chỉ tải phần đã đổi.
- IDLE (RFC 2177) để máy chủ báo thư mới.
- COMPRESS=DEFLATE (RFC 4978) nén đường truyền khi máy chủ hỗ trợ. Tắt bằng biến `HITECHCLOUD_MAIL_IMAP_COMPRESS=off`.
- Cuộc trò chuyện ghép theo `Message-ID`, `In-Reply-To` và `References`. Với Gmail qua IMAP, dùng mã cuộc trò chuyện của Gmail.

### Hạn mức Gmail

Google tính mỗi lệnh bằng đơn vị. Mô-đun `quota` giữ một mức chung cho cả ứng dụng.

| Thông số | Giá trị |
| --- | --- |
| Hạn mức của Google được dùng làm mốc | 6.000 đơn vị mỗi phút cho một người dùng |
| Sức chứa của bộ đếm | 2.400 đơn vị |
| Tốc độ nạp lại | 55 đơn vị mỗi giây |
| Phần để dành cho việc người dùng đang làm | 1.200 đơn vị |
| Nghỉ khi bị yêu cầu chậm lại | 10 giây, tối đa 60 giây |

## Sơ đồ mã nguồn

`lib.rs` của crate lõi công bố 67 mô-đun.

| Nhóm | Mô-đun chính |
| --- | --- |
| Mô hình | `mail`, `mime`, `rich`, `quoted`, `label_colors` |
| Tài khoản | `accounts`, `oauth`, `hitechcloud_id`, `discover`, `servers`, `dns` |
| Nhà cung cấp | `gmail`, `microsoft`, `graph`, `delegated`, `imap_mail`, `jmap`, `smtp` |
| Lưu trữ | `store`, `listing`, `mailstore`, `paths`, `secret_store` |
| Sắp xếp | `filters`, `sorting`, `grouping`, `query`, `screener`, `blocking`, `notes` |
| Gửi | `composing`, `sending`, `outbox`, `scheduled`, `snooze`, `signature` |
| Tin cậy | `scam`, `bimi`, `avatars`, `remote_images`, `private_net`, `unsubscribe` |
| Mã hoá thư | `smime`, `openpgp`, `protection` |
| Thiết bị | `notifying`, `watching`, `push`, `backup`, `phone_setup`, `settings` |
| Kiểm thử | `testing` |

Crate lớp nối chia theo việc: `engine`, `account_settings`, `mailboxes`, `messages`, `reading`, `composing`, `sending`, `security`, `smime`, `openpgp`, `push`, `watching` và một số tệp nhỏ hơn. `types.rs` giữ các kiểu dữ liệu, `error.rs` giữ 17 loại lỗi.

## Luồng dữ liệu

### Mở hộp thư

1. Ứng dụng đọc danh sách đã lưu và vẽ ngay.
2. Lõi thư hỏi nhà cung cấp những gì đã đổi kể từ con trỏ trước.
3. Dòng mới ghi vào kho, rồi trả về cho ứng dụng.
4. Nếu con trỏ quá cũ, lõi thư liệt kê lại hộp thư.

### Gửi thư

1. `queueSend` kiểm tra người nhận, ký số và mã hoá, rồi ghi thư xuống đĩa.
2. Trong thời gian hoàn tác, thư nằm trên máy.
3. `deliver` giao thư cho máy chủ một lần.
4. Mất mạng thì thư vào hàng chờ. Ứng dụng thử lại 15 giây một lần. Nếu máy chủ có trả lời mà vẫn không nhận sau 4 lần, lõi thư để riêng việc đó để không chặn các việc sau.
5. Mất trả lời giữa chừng thì thư vào Bản nháp và không tự gửi lại.

### Nhận thư mới

Bộ lọc, Người gác cổng, danh sách chặn và Nhóm hộp thư đến đều xét trên máy trước khi báo thư mới. Với IMAP và JMAP, việc chia nhóm cũng làm trên máy.

## Lưu trữ

### Kho bản ghi

`store.rs` ghi mỗi bản ghi vào một tệp đã mã hoá bằng ChaCha20-Poly1305 với khoá 256 bit. Khoá nằm trong kho khoá của hệ điều hành. Mỗi lần ghi là ghi tệp mới rồi thay tệp cũ, nên mất điện giữa chừng không để lại tệp dở. Đăng xuất sẽ xoá cả tệp lẫn khoá.

### Kho thư SQLite

`mailstore` giữ thư trong `mail.db`, mã hoá bằng SQLCipher 4 (AES-256-CBC và HMAC-SHA512). Khoá của tệp suy ra từ khoá của kho bản ghi.

| Bảng | Giữ gì |
| --- | --- |
| `threads` | Một dòng cho mỗi cuộc trò chuyện |
| `members` | Cuộc trò chuyện nằm ở hộp thư nào |
| `mailboxes` | Trạng thái liệt kê của từng hộp thư |
| `contents` | Nội dung thư |
| `search` | Chỉ mục toàn văn FTS5, tìm không cần dấu |
| `message_ids` | Tra thư theo `Message-ID` |
| `state` | Con trỏ thay đổi, thời gian giữ thư |

- Một luồng ghi, bốn kết nối đọc, chế độ WAL.
- Tệp chỉ chủ máy đọc được (quyền 0600 trong thư mục 0700).
- Thời gian giữ thư có tám mức: 1 tuần, 1 tháng, 3 tháng, 6 tháng, 1 năm, 2 năm, 5 năm, tất cả. Mặc định 1 năm.
- Bản nháp, thư chờ gửi, thư tạm ẩn và thư hẹn giờ không bị xoá theo thời gian.

Ứng dụng máy tính đã dùng kho này. Lớp nối chưa mở nó ra, nên ứng dụng điện thoại vẫn dùng `listing` trên kho bản ghi: 300 dòng mới nhất mỗi hộp thư, trong đó 100 dòng có sẵn nội dung.

### Tải dần thư cũ

`Backfill` tải thư cũ ở nền, từ mới đến cũ. Nó dừng được, chạy tiếp được, và nói rõ lý do khi đứng lại: mất mạng, hết phiên đăng nhập, máy chủ yêu cầu chậm lại, không trả lời, hoặc hết hạn mức trong ngày.

## Mô hình bảo mật

### Dữ liệu trên máy

| Dữ liệu | Nơi giữ | Bảo vệ |
| --- | --- | --- |
| Mật khẩu, mã truy cập | Kho khoá của hệ điều hành | Do hệ điều hành |
| Khoá riêng S/MIME, OpenPGP | Kho khoá của hệ điều hành | Do hệ điều hành |
| Thư, danh sách, hàng chờ | Thư mục dữ liệu | Mã hoá, khoá trong kho khoá |
| Tệp sao lưu cài đặt | Nơi người dùng chọn | Tệp JSON thường, không có mật khẩu và thư |

### Đường truyền

- Luôn kiểm tra chứng chỉ, theo danh sách gốc của Mozilla rồi tới hệ điều hành. Không có công tắc tắt.
- STARTTLS là bắt buộc khi máy chủ được đặt kiểu đó. Lõi thư không gửi mật khẩu qua đường không mã hoá.
- Ưu tiên trao đổi khoá lai X25519MLKEM768 (có phần chống máy tính lượng tử), lùi về cách thường khi máy chủ chưa hỗ trợ.
- Cầu nối trên chính máy đó, như Proton Bridge, có thể được tin theo vân tay SHA-256 của chứng chỉ.

### Kiểm tra người gửi

- DMARC là quy tắc để tên miền nói thư nào thật sự của họ. Lõi thư đọc kết quả do chính nhà cung cấp của người dùng ghi vào thư.
- BIMI là cách tên miền công bố logo. Logo chỉ hiện khi DMARC đạt và tên miền đặt chính sách chặt. Dấu đã xác minh cần thêm chứng chỉ VMC còn hạn, dẫn về ba nhà cấp gốc: DigiCert, GlobalSign, SSL.com.
- `scam` có 25 loại dấu hiệu, chia hai mức: cảnh báo rõ và nhắc nhẹ. Nó xét trên máy, không hỏi mạng, không dùng danh sách thương hiệu.
- Người gửi được coi là quen khi có thư thật trong ít nhất 3 ngày khác nhau, trải ít nhất 14 ngày, hoặc khi người dùng đã viết cho họ.

### Mã hoá thư

| | S/MIME | OpenPGP |
| --- | --- | --- |
| Khoá đến từ | Chứng chỉ `.p12` do tổ chức cấp | Người dùng tự tạo hoặc nhập |
| Thư viện | OpenSSL, chỉ gọi trong `smime/cms.rs` | rPGP |
| Tìm khoá người nhận | Từ thư đã ký nhận được | Autocrypt, tên miền của họ (WKD), máy chủ khoá khi được yêu cầu |
| Mã hoá nội dung | AES-256-CBC | Chỉ mở nội dung có kiểm tra toàn vẹn |
| Khoá mới | Không tự tạo | Ed25519 để ký, Curve25519 để mã hoá |

### Kết nối ra bên thứ ba

| Nơi | Khi nào | Mặc định |
| --- | --- | --- |
| Nhà cung cấp thư | Đọc và gửi | Luôn cần |
| Danh sách máy chủ của Thunderbird | Tìm máy chủ, chỉ gửi tên miền | Khi thêm tài khoản |
| DNS qua HTTPS (1.1.1.1) | Tìm hình người gửi | Bật |
| Trang của người gửi | Tải ảnh từ xa trong thư | Theo cài đặt của ứng dụng |
| Gravatar, biểu tượng trang web, Google | Hình người gửi | Tắt |
| `keys.openpgp.org` | Tìm khoá | Chỉ khi người dùng yêu cầu |

Mọi lần tải ảnh chỉ tới địa chỉ công khai, tối đa 3 lần chuyển hướng, chờ kết nối 5 giây và cả lượt 10 giây.

### Điều chưa bao phủ

- Không kiểm tra thu hồi chứng chỉ VMC.
- Người chiếm được phiên đăng nhập của hệ điều hành có thể mở kho khoá và đọc thư.
- Lõi thư không lọc HTML của thư. Ứng dụng phải hiện nó trong khung web đã khoá.

## Dựng

### Trên máy phát triển

```sh
git clone https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core core
cd core
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

Linux cần `libssl-dev`. macOS và iOS dùng thư viện mã hoá của Apple cho SQLCipher.

### Gói cho điện thoại

| Lệnh | Tạo ra | Cần |
| --- | --- | --- |
| `./scripts/build-ios-core.sh` | XCFramework và mã Swift | Máy Mac, Xcode 26, target iOS của Rust |
| `./scripts/build-android-core.sh` | Thư viện hai loại chip và mã Kotlin | Android NDK, `cargo-ndk`, target Android của Rust |

Mã Swift và Kotlin do công cụ sinh ra. Đừng sửa tay. Hãy commit chúng cùng thay đổi Rust; CI báo lỗi khi tệp Swift đã commit khác bản sinh lại; tệp Kotlin được so khi phát hành.

### Thử trong ứng dụng trước khi phát hành

Đặt repo này cạnh ứng dụng với tên thư mục `core`, rồi trong ứng dụng chạy:

```sh
scripts/local-core.sh on
scripts/local-core.sh off
```

Tắt trước khi commit ở ứng dụng.

## Kiểm thử

Repo có 2.439 hàm kiểm thử: 2.247 ở crate lõi, 192 ở lớp nối. Trong đó 95 hàm được đánh dấu bỏ qua mặc định vì cần mạng, máy chủ thật, GnuPG hoặc tài khoản riêng. Khi soạn tài liệu này, chúng tôi đếm chứ không chạy lại bộ kiểm thử.

| Loại | Cách chạy |
| --- | --- |
| Không cần mạng | `cargo test --workspace` |
| Với máy chủ thư thật trong container | Dovecot và Mailpit theo [docs/testing.md](../testing.md), rồi `cargo test live -- --ignored --test-threads=1` |
| Chạy lâu, tải lớn | Đặt `HITECHCLOUD_MAIL_SOAK`, theo cùng tài liệu |

`testing::Fake` là nhà cung cấp giả trong bộ nhớ. Nó giả được mất mạng, thay đổi từ xa và con trỏ hết hạn.

## CI

| Workflow | Khi nào | Làm gì |
| --- | --- | --- |
| `ci.yml` | Pull request | Kiểm tra người đóng góp, định dạng và lint trên Linux |
| `ci.yml` | Đẩy vào `main` | Định dạng, lint, kiểm thử trên macOS và Linux; dựng XCFramework; so mã Swift sinh ra |
| `pr-title.yml` | Pull request | Tiêu đề theo Conventional Commits |
| `release.yml` | Chạy tay | Phát hành trên máy macOS, có chế độ chạy thử |

Pull request không chạy bộ kiểm thử đầy đủ. Hãy tự chạy `cargo test --workspace` trước khi gửi.

## Phát hành

```sh
./scripts/release 0.1.145-hitechcloud.1 --dry-run
./scripts/release 0.1.145-hitechcloud.1
```

Số phiên bản trên chỉ là ví dụ. Script dừng ở lỗi đầu tiên và làm lần lượt:

1. Kiểm tra nhánh, tag, công cụ và quyền.
2. Chốt mục Unreleased của CHANGELOG.
3. Đặt số phiên bản cho hai crate và `Cargo.lock`.
4. Chạy định dạng, lint, kiểm thử.
5. Dựng `HiTechCloudMailFFI.xcframework.zip` và `HiTechCloudMailCoreAndroid.zip`, so mã Swift và Kotlin với bản đã commit.
6. Ghi địa chỉ và mã kiểm vào `Package.swift`.
7. Commit, gắn tag, đẩy tag.
8. Tạo GitHub Release với hai tệp, tải lại rồi đối chiếu.
9. Đẩy nhánh `release/v<phiên-bản>` để mở pull request vào `main`.

Commit phát hành nằm ở tag trước khi pull request được gộp. Vì vậy `main` có thể còn ghi số phiên bản cũ; ứng dụng luôn đọc theo tag. Bản hỏng thì phát hành bản vá mới, không dời tag.

### Các bản đã phát hành

| Bản | Gói Android | Gói iOS |
| --- | --- | --- |
| 0.1.144-hitechcloud.1 | 36.494.545 byte | 69.253.651 byte |
| 0.1.143-hitechcloud.1 | 36.434.003 byte | 69.175.747 byte |
| 0.1.142-hitechcloud.1 | 36.421.084 byte | 69.103.579 byte |
| 0.1.141-hitechcloud.1 | 36.401.256 byte | 69.077.711 byte |
| 0.1.140-hitechcloud.1 | 36.407.446 byte | 69.062.818 byte |
| 0.1.132-hitechcloud.2 | 35.141.254 byte | 67.423.337 byte |
| 0.1.132-hitechcloud.1 | 35.087.342 byte | 67.348.645 byte |

Đây là kích thước tệp nén tải về, không phải phần tăng thêm của ứng dụng.

## Cấu hình

| Tên | Lúc nào | Dùng để |
| --- | --- | --- |
| `HITECHCLOUD_MAIL_GOOGLE_CLIENT_ID` | Khi chạy | Mã ứng dụng Google |
| `HITECHCLOUD_MAIL_MICROSOFT_CLIENT_ID` | Khi chạy | Mã ứng dụng Microsoft |
| `HITECHCLOUD_MAIL_BUILTIN_GOOGLE_CLIENT_ID` | Khi dựng | Gắn sẵn mã Google vào bản dựng |
| `HITECHCLOUD_MAIL_BUILTIN_MICROSOFT_CLIENT_ID` | Khi dựng | Gắn sẵn mã Microsoft vào bản dựng |
| `HITECHCLOUD_MAIL_IMAP_COMPRESS` | Khi chạy | `off` để tắt nén IMAP |
| `HITECHCLOUD_MAIL_IOS_PROFILE` | Khi dựng | `debug` để dựng gói iOS nhanh hơn |
| `HITECHCLOUD_MAIL_ANDROID_API` | Khi dựng | Mức API Android, mặc định 29 |

Ứng dụng dùng lớp nối truyền mã OAuth qua `EngineConfig`.

## Mở rộng

### Thêm một lệnh cho điện thoại

1. Viết phần xử lý và kiểm thử ở crate lõi.
2. Thêm hàm mỏng trong tệp hợp với việc đó ở `crates/hitechcloud-mail-ffi/src`.
3. Ghi chú thích nói rõ lệnh chạm tới bộ nhớ, đĩa hay mạng.
4. Chạy hai script dựng để sinh lại mã Swift và Kotlin.
5. Thêm dòng vào mục Unreleased của CHANGELOG và vào `docs/swift.md`.

### Thêm một nhà cung cấp

1. Viết trait `Provider` trong mô-đun mới.
2. Quy thư mục và trạng thái về bộ nhãn chung.
3. Trả về đúng các lỗi `Offline`, `SignedOut` và lỗi con trỏ hết hạn.
4. Thêm cách mở kết nối trong `accounts`.
5. Kiểm thử với máy chủ thật rồi mới công bố hỗ trợ.

### Nhận thay đổi từ dự án gốc

Nhập thay đổi bằng `git merge`, chạy công cụ đổi thương hiệu, dựng lại mã sinh ra, rồi chạy bước kiểm tra. Quy trình và lý do nằm ở [CHANGES-HITECHCLOUD.md](../../CHANGES-HITECHCLOUD.md). Bước kiểm tra là:

```sh
python3 tools/rebrand/rebrand.py core --check
```

<!-- hitechcloud:keep -->
Dự án gốc là Nimbra, mã nguồn mở. Bản của HiTechCloud là bản sửa đổi, không do nhóm Nimbra phát hành hay chứng thực.
<!-- /hitechcloud:keep -->

## Gỡ lỗi

| Hiện tượng | Nguyên nhân thường gặp | Cách xử lý |
| --- | --- | --- |
| CI báo mã Swift đã cũ | Quên chạy script dựng | Chạy lại script và commit tệp Swift, Kotlin |
| Lỗi liên kết OpenSSL trên Linux | Thiếu gói phát triển | Cài `libssl-dev` |
| Gmail chậm sau khi thêm tài khoản lớn | Tải dần đang theo hạn mức | Chờ, hoặc xem `Backfill::progress` |
| IMAP lỗi chỉ ở một máy chủ | Máy chủ nén sai | Thử `HITECHCLOUD_MAIL_IMAP_COMPRESS=off` |
| Kho thư mở không được | Khoá trong kho khoá không đọc được | Mở khoá máy; đừng xoá tệp khi chưa rõ lý do |
| Bản phát hành thiếu ở `main` | Pull request phát hành chưa gộp | Gộp nhánh `release/v<phiên-bản>` |

## Thuật ngữ

| Từ | Nghĩa |
| --- | --- |
| BIMI | Cách tên miền công bố logo để hiện cạnh thư |
| Con trỏ thay đổi | Mốc đánh dấu lần đồng bộ trước, để chỉ hỏi phần mới |
| Crate | Một gói mã Rust |
| DMARC | Quy tắc cho biết thư có thật sự từ tên miền ghi ở người gửi |
| FFI | Lớp nối để ngôn ngữ khác gọi được mã Rust |
| IDLE | Lệnh IMAP để máy chủ báo khi có thư mới |
| JMAP | Giao thức thư dùng HTTPS và JSON |
| Node-API | Cách gọi mã máy từ JavaScript và ArkTS |
| PKCE | Bước bảo vệ khi đăng nhập OAuth trên ứng dụng cài máy |
| UniFFI | Công cụ sinh mã Swift và Kotlin từ Rust |
| VMC | Chứng chỉ xác nhận logo thuộc về tổ chức |
| XCFramework | Dạng gói thư viện của Apple cho nhiều loại máy |

## Cách đếm

```sh
grep -rE "^\s*#\[(tokio::)?test\]" crates --include=*.rs | wc -l
grep -rE "^\s*#\[ignore" crates --include=*.rs | wc -l
find crates/hitechcloud-mail-core -name '*.rs' | xargs cat | wc -l
grep -c "^pub mod" crates/hitechcloud-mail-core/src/lib.rs
wc -l Sources/HiTechCloudMailCore/*.swift
```
