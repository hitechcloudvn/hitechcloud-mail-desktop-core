# Hướng dẫn sử dụng lõi thư

Lõi thư là thư viện, nên hướng dẫn này dành cho lập trình viên. Bạn chọn cách nối hợp với ứng dụng của mình, mở lõi thư, thêm tài khoản, rồi đọc và gửi thư.

Ví dụ dùng bản `0.1.144-hitechcloud.1`. Các đoạn mã rút gọn từ mã nguồn và tài liệu trong repo để minh hoạ cách gọi; chúng chưa được dựng riêng thành một ứng dụng mẫu.

## Chọn cách nối

| Bạn viết bằng | Dùng | Cần cài Rust | Kho thư |
| --- | --- | --- | --- |
| Rust | crate `hitechcloud-mail-core` | Có | `MailStore` (SQLite mã hoá) |
| Swift | gói Swift `HiTechCloudMailCore` | Không | Kho bản ghi mã hoá |
| Kotlin | `HiTechCloudMailCoreAndroid.zip` | Không | Kho bản ghi mã hoá |
| ArkTS (HarmonyOS) | mô-đun Node-API trong repo ứng dụng HarmonyOS | Có | Kho bản ghi mã hoá |

Swift, Kotlin và Node-API cùng đi qua crate `hitechcloud-mail-ffi`. Vì vậy tên lệnh và kết quả gần như giống nhau.

## Cài vào dự án

### Rust

Thêm vào `Cargo.toml`:

```toml
[dependencies]
hitechcloud-mail-core = { git = "https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core", tag = "v0.1.144-hitechcloud.1" }

[dev-dependencies]
hitechcloud-mail-core = { git = "https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core", tag = "v0.1.144-hitechcloud.1", features = ["test-support"] }

[patch.crates-io]
imap-proto = { git = "https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core", tag = "v0.1.144-hitechcloud.1" }
```

Đừng bỏ phần `patch`. Lõi thư dùng một bản sửa của `imap-proto` để đọc được trả lời của iCloud, Proton Bridge, QQ Mail và vài máy chủ khác. Cargo không tự mang bản sửa này sang dự án của bạn.

Trên Linux, cài thêm gói phát triển của OpenSSL (`libssl-dev` trên Debian và Ubuntu).

### Swift

Trong `project.yml` của XcodeGen:

```yaml
packages:
  HiTechCloudMailCore:
    url: https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core
    exactVersion: 0.1.144-hitechcloud.1
```

Gói cần iOS 26 và Swift tools 6.2. SwiftPM tải XCFramework từ bản phát hành và tự đối chiếu mã kiểm ghi trong `Package.swift`.

### Kotlin

Tải `HiTechCloudMailCoreAndroid.zip` từ trang phát hành. Tệp nén có hai phần:

| Thư mục | Nội dung |
| --- | --- |
| `jniLibs/` | Thư viện máy cho `arm64-v8a` và `x86_64` |
| `kotlin/` | Mã Kotlin sinh ra, gói `vn.hitechcloud.mail.core` |

Ứng dụng Android của chúng tôi ghim phiên bản và mã kiểm trong `gradle.properties`:

```properties
hitechcloudmail.core.version=0.1.144-hitechcloud.1
hitechcloudmail.core.sha256=<mã kiểm SHA-256 của tệp zip>
```

Mã Kotlin cần thư viện JNA (bản `@aar`). `minSdk` phải từ 29.

### Node-API trên HarmonyOS

Repo này không phát hành gói Node-API. Phần nối nằm ở thư mục `native/` của [ứng dụng HarmonyOS](https://github.com/hitechcloudvn/hitechcloud-mail-harmony). Đó là một crate nhỏ gọi `hitechcloud-mail-ffi` và xuất hàm cho ArkTS bằng `napi-ohos`.

Muốn nâng lõi thư, đổi `rev` ở cả hai chỗ trong `native/Cargo.toml` (phần phụ thuộc và phần `patch`), rồi chạy:

```sh
cargo update -p hitechcloud-mail-ffi
```

## Chuẩn bị kho giữ bí mật

Lõi thư không ghi mật khẩu hay khoá ra tệp thường. Trên máy tính, nó dùng sẵn kho của hệ điều hành. Trên điện thoại, ứng dụng đưa cho nó một đối tượng `SecretStore`.

| Hệ | Nơi giữ | Ai viết |
| --- | --- | --- |
| macOS | Keychain | Có sẵn trong lõi thư |
| Windows | Credential Manager | Có sẵn trong lõi thư |
| Linux | Secret Service | Có sẵn trong lõi thư |
| iOS | Keychain, qua `SecretStore` | Ứng dụng |
| Android | Keystore, qua `SecretStore` | Ứng dụng |
| HarmonyOS | Asset Store | Phần nối trong ứng dụng |

`SecretStore` có ba hàm: `get`, `set`, `delete`. Hãy theo đúng một quy tắc: chỉ báo `NotFound` khi chắc chắn không có mục đó. Mọi trục trặc khác phải báo `Unavailable`. Nếu bạn báo nhầm, lõi thư sẽ hiểu là chưa có khoá.

Khung lớp trên Kotlin:

```kotlin
class KeystoreSecretStore(private val folder: File) : SecretStore {
    override fun get(service: String, account: String): ByteArray {
        // Không có mục: throw SecretException.NotFound()
        // Đọc lỗi:      throw SecretException.Unavailable("lý do")
    }
    override fun set(service: String, account: String, secret: ByteArray) { }
    override fun delete(service: String, account: String) { }
}
```

## Mở lõi thư

Mỗi tiến trình mở một `Engine` với một cặp thư mục: `dataDir` cho dữ liệu cần giữ, `cacheDir` cho dữ liệu có thể tải lại.

Swift:

```swift
let engine = try Engine(
    config: EngineConfig(googleClientId: googleId,
                         googleClientSecret: nil,
                         microsoftClientId: microsoftId),
    dataDir: applicationSupport.path,
    cacheDir: caches.path,
    secrets: KeychainSecretStore())
```

Kotlin:

```kotlin
val engine = Engine(
    config = oauth.engineConfig,
    dataDir = folders.data.path,
    cacheDir = folders.cache.path,
    secrets = AppSecrets.of(context),
)
useDnsResolver(SystemDnsResolver())
```

ArkTS:

```ts
import { open, accounts } from 'libhitechcloud_mail_harmony.so';

await open(dataDir, cacheDir);
const list = accounts();
```

`googleClientId` và `microsoftClientId` là mã ứng dụng OAuth của bạn. Bỏ trống thì lõi thư vẫn chạy, chỉ không đăng nhập được bằng trang của nhà cung cấp đó.

### Gọi ngoài luồng giao diện

Mọi lệnh của `Engine` đều chờ đến khi xong. Có lệnh chỉ đọc đĩa, có lệnh chờ máy chủ. Ứng dụng Android của chúng tôi chạy chúng trên nhóm luồng riêng:

```kotlin
suspend fun <T> call(work: (MailEngine) -> T): T =
    withContext(engineThreads) { work(engine) }
```

Các luồng gọi song song được. Lõi thư tự khoá phần dữ liệu chung.

### Khi ứng dụng xuống nền

Gọi `flush()` để ghi nốt phần đang chờ xuống đĩa. Lệnh này chờ tối đa 3 giây.

## Thêm tài khoản

### Để lõi thư tự tìm máy chủ

`discoverServers` nhận địa chỉ thư và trả về một trong bốn kết quả:

| Kết quả | Nghĩa là | Việc nên làm |
| --- | --- | --- |
| `Servers` | Tìm thấy máy chủ IMAP và SMTP | Hỏi mật khẩu rồi thêm tài khoản |
| `Google` | Thư do Google giữ | Mở trang đăng nhập, hoặc dùng mật khẩu ứng dụng |
| `NeedsOAuth` | Nhà cung cấp chỉ nhận đăng nhập trên trang của họ | Mở trang đăng nhập của nhà cung cấp đó |
| `Unknown` | Không tìm thấy | Cho người dùng nhập máy chủ bằng tay |

```swift
switch try engine.discoverServers(email: email) {
case .servers(let servers):
    let account = try engine.addImapAccount(
        email: email, servers: servers, password: password)
case .google:       showGoogleSignIn()
case .needsOAuth:   showProviderSignIn()
case .unknown:      showManualForm()
}
```

`addImapAccount` thử đăng nhập cả IMAP lẫn SMTP trước khi lưu. Nếu một bên từ chối, không có gì được giữ lại.

### Đăng nhập bằng trang Google hoặc Microsoft

1. Gọi `beginGoogleSignIn(redirectUri, accountId, fullAccess)`. Bạn nhận về `id` và `url`.
2. Mở `url` bằng trình duyệt của hệ điều hành.
3. Khi trình duyệt quay lại ứng dụng, gọi `finishGoogleSignIn(requestId, callbackUrl)`.

Microsoft dùng cặp lệnh cùng dạng: `beginMicrosoftSignIn` và `finishMicrosoftSignIn`. Để đăng nhập lại một tài khoản cũ, truyền `accountId` của nó.

### Mật khẩu ứng dụng

Google, Yahoo, AOL và Apple không nhận mật khẩu thường qua IMAP. Khi gặp trường hợp này, lõi thư báo lỗi `NeedsAppPassword` kèm tên nhà cung cấp. Hãy chỉ người dùng tới trang tạo mật khẩu ứng dụng của nhà cung cấp đó.

### Tài khoản JMAP

JMAP là giao thức thư dùng HTTPS và JSON. Gọi `discoverJmap` rồi `addJmapAccount(email, sessionUrl, token)`. Nếu máy chủ nằm ở tên miền khác địa chỉ thư, hãy cho người dùng xem tên máy chủ trước khi gửi mã truy cập.

### Dùng thẳng từ Rust

```rust
use hitechcloud_mail_core::{accounts, discover};

let found = discover::discover("ban@example.com")?;
let client = accounts::imap_connection(&account, Some(credential));
```

`gmail_connection` và `jmap_connection` cho hai loại còn lại. Cả ba đều trả về cùng một kiểu kết nối.

## Đọc thư

### Hiện danh sách

Hiện phần đã lưu trước, rồi mới hỏi máy chủ:

```swift
rows = try engine.cachedThreads(accountId: id, mailbox: .inbox)
let page = try engine.refreshMailbox(accountId: id, mailbox: .inbox)
rows = page.threads                  // thay cả danh sách
```

`refreshMailbox` trả về toàn bộ danh sách đang giữ, tối đa 300 cuộc trò chuyện. Hãy thay danh sách cũ, đừng nối thêm. `loadMore` thì trả về một trang nữa để nối vào cuối.

### Các hộp thư

`Mailbox` có các giá trị: `Inbox`, `Split`, `Priority`, `Other`, `Starred`, `Important`, `Snoozed`, `Reminders`, `Drafts`, `Sent`, `Done`, `AllMail`, `Spam`, `Trash` và `Label`. Nhãn và thư mục riêng của người dùng đi qua `Label` với mã của nó.

### Mở một cuộc trò chuyện

`cachedThread` đọc từ đĩa. `readThread` hỏi máy chủ khi cần. Mỗi thư có phần chữ, HTML gốc, tệp đính kèm, kết quả xác thực và thông tin ký số.

Trường `html` là nội dung gốc của người gửi. Lõi thư không lọc nó. Hãy hiện trong khung web đã tắt JavaScript và chặn tải từ mạng. Muốn an toàn nhất, vẽ từ `blocks`, là phần chữ đã tách thành đoạn.

Tệp đính kèm tải riêng bằng `downloadAttachment(accountId, messageId, attachmentId)`.

### Thao tác với cuộc trò chuyện

```kotlin
val outcome = engine.apply(accountId, threadId, ThreadAction.DONE)
```

| Giá trị | Việc |
| --- | --- |
| `Done`, `MoveToInbox` | Xong, hoặc đưa về hộp thư đến |
| `Trash`, `Untrash` | Bỏ vào thùng rác, hoặc lấy ra |
| `Star`, `Unstar` | Gắn sao, bỏ sao |
| `MarkRead`, `MarkUnread` | Đã đọc, chưa đọc |
| `Spam`, `NotSpam` | Thư rác, không phải thư rác |

Kết quả là `Done` hoặc `Queued`. `Queued` nghĩa là đang mất mạng; lõi thư giữ thao tác và làm lại sau. Hàm `undoAction` cho biết thao tác ngược để bạn làm nút Hoàn tác.

### Tìm kiếm

```swift
let found = try engine.search(accountId: id,
    query: "from:mai has:attachment after:2026/12/01", page: nil, limit: 50)
```

| Nhóm | Từ khoá |
| --- | --- |
| Người | `from:` `to:` `cc:` `bcc:` `with:` `list:` `deliveredto:` |
| Nơi và trạng thái | `in:` `label:` `is:read` `is:unread` `is:starred` `has:note` |
| Tệp và kích thước | `has:attachment` `filename:` `larger:` `smaller:` |
| Thời gian | `after:` `before:` `older_than:` `newer_than:` |
| Ghép | `"cụm từ"` `-bỏ` `OR` `( )` `{ }` |

Câu tìm dài tối đa 500 ký tự.

## Nhận thư mới

### Hỏi theo chu kỳ

`checkForChanges(accountId, cursor)` trả về những gì đã đổi kể từ con trỏ trước. Lần đầu truyền rỗng, các lần sau truyền `cursor` vừa nhận. Khi `expired` là đúng, hãy làm mới lại cả hộp thư.

### Chờ máy chủ báo

```swift
let watch = try engine.watch(accountId: id)
while running {
    switch watch.wait(seconds: engine.checkIntervalSeconds()) {
    case .changed, .timedOut: checkForNewMail()
    case .cancelled:          return
    }
}
```

Cả hai kết quả đầu đều là lúc nên hỏi thư mới. Gọi `cancel()` khi ứng dụng xuống nền. Mỗi `watch` giữ một luồng trong lúc chờ. IMAP dùng lệnh IDLE, JMAP dùng luồng sự kiện.

### Việc đến hạn

Tạm ẩn, Gửi sau và thư chờ mạng cần ứng dụng gọi đúng lúc:

1. Gọi `pendingWork(accountId)` và đọc `nextDeadlineMs`.
2. Đặt hẹn giờ hoặc tác vụ nền cho mốc đó.
3. Đến giờ, gọi `wakeDue`, `sendDue` và `catchUp`.

Trên điện thoại, hệ điều hành có thể chạy tác vụ nền muộn hơn giờ đặt.

### Thông báo đẩy

Lõi thư có các lệnh `registerPushDevice`, `enablePush`, `renewPush` và `disablePush`. Chúng cần một dịch vụ chuyển tiếp. Dịch vụ đó chưa vận hành, nên các ứng dụng hiện để tắt. Tài khoản IMAP báo `Unsupported` với các lệnh này. Chi tiết ở [docs/push.md](../push.md).

## Soạn và gửi

### Gửi có hoàn tác

```swift
let send = try engine.queueSend(accountId: id, message: message, draftId: nil)
// Hiện nút Hoàn tác tới send.deliverAtMs()
if userTappedUndo {
    _ = send.undo()
} else {
    handle(send.deliver())
}
```

`queueSend` ghi thư xuống đĩa trước. Nếu ứng dụng bị đóng, `unsent` ở lần mở sau cho biết thư nào chưa đi.

| Kết quả | Nghĩa là | Việc nên làm |
| --- | --- | --- |
| `Sent` | Máy chủ đã nhận | Báo đã gửi |
| `WaitingForConnection` | Đang mất mạng | Gọi `waitForConnection`; `catchUp` sẽ gửi sau |
| `MaybeSent` | Mất trả lời giữa chừng, thư có thể đã đi | Báo người dùng xem mục Đã gửi và Bản nháp |
| `Refused` | Máy chủ từ chối, có kèm lý do | Hiện lại thư để sửa |
| `SignedOut` | Phiên đăng nhập đã hết | Mời đăng nhập lại |
| `NotWaiting` | Thư đã gửi hoặc đã lấy lại | Không cần làm gì |

Với `MaybeSent`, lõi thư không tự gửi lần nữa. Nhờ vậy người nhận không bị nhận hai thư.

### Gửi sau

`sendLaterTimes` gợi ý các mốc giờ. `scheduleSend` đặt giờ, `scheduledSends` liệt kê, `cancelScheduled` huỷ. Máy của người dùng gửi thư khi đến giờ, nên ứng dụng phải được chạy vào lúc đó.

### Bản nháp, mẫu thư, chữ ký

- `saveDraft` lưu bản nháp lên nhà cung cấp.
- `templates`, `saveTemplate` quản lý mẫu thư. Mẫu thư nằm trên từng máy.
- `mentionsAttachment` cho biết nội dung có nhắc tới tệp hay không, để hỏi lại trước khi gửi thư thiếu tệp.
- Hình trong chữ ký được thu về tối đa 600×192 điểm ảnh và 100 KB.

## Sắp xếp và lọc

| Việc | Lệnh chính | Ghi chú |
| --- | --- | --- |
| Tạm ẩn | `snoozeTimes`, `snooze`, `unsnooze` | Có lựa chọn chỉ hiện lại khi chưa ai trả lời |
| Bộ lọc | `saveFilter`, `applyFilter` | Tối đa 200 bộ lọc mỗi tài khoản |
| Người gác cổng | `setScreener` | Giữ thư đầu tiên của người lạ ở ngoài hộp thư đến |
| Chặn người gửi | `blockSender` | Bỏ chặn được |
| Ghi chú | `setNote` | Tối đa 2.000 ký tự, chỉ nằm trên máy |
| Rời danh sách thư | `unsubscribeAction`, `leaveMailingList` | Dùng cách huỷ một chạm khi người gửi hỗ trợ |

## Bảo mật thư

### S/MIME

S/MIME ký và mã hoá thư bằng chứng chỉ do một tổ chức cấp. Nhập tệp `.p12` bằng `importSmimeCertificate(accountId, p12, password)`. Khoá riêng được chuyển vào kho giữ bí mật.

### OpenPGP

OpenPGP dùng cặp khoá do người dùng tự tạo:

1. `generateOpenpgpKey` tạo khoá, hoặc `importOpenpgpKey` nhập khoá có sẵn.
2. `exportOpenpgpBackup` xuất bản sao lưu. Hãy nhắc người dùng làm bước này.
3. `discoverOpenpgpKey` tìm khoá của người nhận ở tên miền của họ.
4. `searchOpenpgpKeyserver` chỉ chạy khi người dùng yêu cầu.
5. `verifyOpenpgpKey` đánh dấu đã đối chiếu vân tay khoá.

### Chọn mặc định cho tài khoản

`setDefaultProtection(accountId, sign, encrypt)` đặt mặc định ký và mã hoá. `protectionProblem` cho biết vì sao chưa thể ký hoặc mã hoá, ví dụ thiếu khoá của một người nhận.

## Kho thư SQLite cho Rust

`MailStore` giữ thư trong một tệp SQLite đã mã hoá và tìm toàn văn không cần mạng:

```rust
use hitechcloud_mail_core::mailstore::{self, Backfill, MailStore, Pace, Window};

let db = MailStore::for_store(&store)?;
let page = mailstore::page(&*client, &db, view, label_id, cursor, 50)?;
let synced = mailstore::sync(&*client, &db, &count_ids)?;
let job = Backfill::start(client.clone(), db.clone(), Pace::default());
db.set_window(Window::TwoYears)?;
```

| Lệnh | Việc |
| --- | --- |
| `page` | Lấy một trang, đọc từ kho trước rồi mới hỏi máy chủ |
| `sync` | Áp mọi thay đổi của tài khoản trong một giao dịch |
| `Backfill` | Tải dần thư cũ, có tạm dừng, tiếp tục và tiến độ |
| `set_window` | Đổi thời gian giữ thư, từ một tuần tới tất cả |

## Kiểm thử ứng dụng của bạn

Bật tính năng `test-support` để dùng máy chủ thư giả trong bộ nhớ. Đoạn sau rút từ bộ kiểm thử của kho thư:

```rust
let fake = Fake::new("me@example.com");
fake.add(Fake::thread("t0", &["INBOX"], now));
let first = page(&*fake, &db, View::Inbox, None, None, 3)?;
fake.offline.store(true, Ordering::SeqCst);
let again = page(&*fake, &db, View::Inbox, None, None, 3)?;
assert!(!again.fetched);
```

`Store::temp()` và `MailStore::temp()` tạo kho trong thư mục tạm.

## Xử lý lỗi

### Các lỗi của lớp nối

| Lỗi | Nguyên nhân | Việc nên làm |
| --- | --- | --- |
| `SignedOut` | Mật khẩu đổi hoặc quyền bị thu hồi | Mời đăng nhập lại đúng tài khoản |
| `NeedsAppPassword` | Nhà cung cấp cần mật khẩu ứng dụng | Chỉ tới trang tạo mật khẩu ứng dụng |
| `Offline` | Không tới được máy chủ | Hiện phần đã lưu, thử lại sau |
| `Busy` | Nhà cung cấp yêu cầu chậm lại, chưa có gì thay đổi | Chờ 2, 4, 8, 16, 30 giây rồi thử lại |
| `HistoryExpired` | Con trỏ thay đổi đã quá cũ | Làm mới hộp thư |
| `NeedsFullAccess` | Quyền Gmail hiện có chưa đủ | Đăng nhập lại với `fullAccess` |
| `NeedsConsent` | Cần người dùng đồng ý thêm quyền | Mở lại trang đăng nhập |
| `NotFound` | Thư hoặc mục đó không còn | Bỏ khỏi danh sách |
| `Keychain` | Kho giữ bí mật không mở được | Mời mở khoá máy rồi thử lại |
| `CertificateName` | Chứng chỉ thuộc tên máy chủ khác | Cho xem tên gợi ý, để người dùng quyết định |
| `Protection` | Không ký hoặc mã hoá được | Đọc `problem` để nói rõ thiếu gì |
| `KeyImport` | Tệp khoá không đọc được | Đọc `problem`, thường là sai mật khẩu |
| `Unsupported` | Loại tài khoản không có việc này | Ẩn chức năng |
| `UnknownDevice`, `DeviceRejected` | Dịch vụ đẩy không nhận máy | Đăng ký lại máy |
| `Invalid` | Dữ liệu truyền vào sai | Sửa dữ liệu đầu vào |
| `Failed` | Lỗi khác, có kèm chữ tiếng Anh | Hiện nội dung và cho thử lại |

Ở Node-API, lời hứa bị từ chối với chuỗi dạng `loại: nội dung`, ví dụ `signedOut` hoặc `offline`. Cắt ở dấu hai chấm đầu tiên để lấy loại.

### Sự cố thường gặp

| Hiện tượng | Kiểm tra |
| --- | --- |
| Màn hình đứng khi mở hộp thư | Lệnh có đang chạy trên luồng giao diện không |
| Danh sách bị lặp dòng | Bạn có nối kết quả của `refreshMailbox` thay vì thay cả danh sách không |
| Dựng Rust lỗi ở `imap-proto` | Dự án đã có phần `patch.crates-io` chưa |
| Linux không lưu được mật khẩu | Máy có dịch vụ Secret Service đang chạy không |
| Android báo thiếu lớp của JNA | Đã thêm JNA dạng `@aar` chưa |
| Tạm ẩn không hiện lại đúng giờ | Ứng dụng có đặt hẹn theo `nextDeadlineMs` không |
| Máy chủ nội bộ bị từ chối kết nối | Chứng chỉ có hợp lệ và đúng tên máy chủ không |

Lõi thư không có công tắc bỏ kiểm tra chứng chỉ.

## Hỏi đáp

### Có dùng lõi thư cho ứng dụng thương mại được không

Được, nếu bạn tuân theo GPL-3.0 trở lên. Ứng dụng phát hành ra ngoài phải công bố mã nguồn theo cùng giấy phép.

### Thư có đi qua máy chủ của HiTechCloud không

Lõi thư nối thẳng từ máy tới nhà cung cấp thư. Khi đăng nhập bằng HiTechCloud ID, dịch vụ định danh giữ mã làm mới của nhà cung cấp và cấp mã truy cập cho máy.

### Vì sao dấu hiệu lừa đảo không khẳng định thư an toàn

Lõi thư chỉ nêu điều nó thấy bất thường. Không thấy dấu hiệu nào không có nghĩa là thư an toàn.

### Có dùng được lõi thư mà không cần mã OAuth không

Có. IMAP, JMAP và mật khẩu ứng dụng không cần mã OAuth.

### Gỡ tài khoản thì dữ liệu ra sao

`removeAccount` xoá phần đã lưu và khoá của tài khoản trên máy đó. Thư ở nhà cung cấp vẫn còn.

### Sao lưu cài đặt có chứa mật khẩu không

Không. `exportSettings` không ghi mật khẩu, mã truy cập hay thư.

## Đọc tiếp

- [KY-THUAT.md](KY-THUAT.md): kiến trúc, sơ đồ mã, dựng và phát hành
- [docs/swift.md](../swift.md): mọi lệnh theo nhóm, tiếng Anh
- [docs/local-store.md](../local-store.md): thiết kế kho thư, tiếng Anh
