<p align="center"><img src="docs/presentation/images/banner-en.png" alt="hitechcloud-mail-core: The mail engine that every HiTechCloud Mail app runs, in Rust and without a UI"></p>

# hitechcloud-mail-core

**English** · [Tiếng Việt](README.vi.md)

This library handles everything about mail that is not a screen: accounts, sync, search, the encrypted store, sending, signatures and sender checks. The desktop app uses it as a Rust crate, iOS and Android through Swift and Kotlin bindings, HarmonyOS through a Node-API module. It is a modified version of an open source engine, credited below.

**Showcase**: [features, flow, components](docs/presentation/SHOWCASE.md) · **Overview deck**: [PowerPoint](docs/presentation/hitechcloud-mail-desktop-core-en.pptx), [PDF](docs/presentation/hitechcloud-mail-desktop-core-en.pdf) · **Vietnamese guides**: [docs/vi](docs/vi/README.md)

<p align="center"><img src="docs/presentation/images/features-en.png" alt="What the engine handles: Accounts; Mail; Sending; Trust; On the device; Secrets"></p>

## How it works

<p align="center"><img src="docs/presentation/images/flow-en.png" alt="Core crate → FFI crate → Release → Apps"></p>

## Origin

<!-- hitechcloud:keep -->
> **HiTechCloud Mail** is a modified version of [Nimbra core](https://github.com/nimbra-mail/core) by Luan Gjokaj and the Nimbra contributors, rebranded by [HiTechCloud](https://hitechcloud.vn). It keeps upstream's license (GPL-3.0-or-later, [LICENSE](LICENSE)) and full history; what changed is in [CHANGES-HITECHCLOUD.md](CHANGES-HITECHCLOUD.md) and [NOTICE](NOTICE).
<!-- /hitechcloud:keep -->

## Who uses it

| App | How it uses the engine |
| --- | --- |
| [Mac, Windows, Linux](https://github.com/hitechcloudvn/hitechcloud-mail-desktop) | As a Rust crate |
| [Android](https://github.com/hitechcloudvn/hitechcloud-mail-android) | Kotlin API over prebuilt libraries (UniFFI) |
| [iPhone and iPad](https://github.com/hitechcloudvn/hitechcloud-mail-ios) | Swift package over a prebuilt XCFramework (UniFFI) |
| [HarmonyOS](https://github.com/hitechcloudvn/hitechcloud-mail-harmony) | Node-API module for ArkTS |

## What it does

- **Accounts.** Gmail, Microsoft, IMAP and SMTP, and JMAP, with the servers found from the address. Gmail and Outlook can sign in through HiTechCloud ID, so the apps carry no provider's key.
- **Mail.** MIME, threads, labels and folders, search, filters, inbox categories, Gatekeeper, blocked senders, scam warnings.
- **Sending.** Undo send, send later, drafts, aliases, signatures and templates.
- **Trust.** SPF, DKIM and DMARC results, BIMI logos with their Verified Mark Certificates, S/MIME and OpenPGP.
- **On the device.** An encrypted store, an offline queue, snooze and reminders.

Private by default: mail and sign-ins stay on the device. Secrets live only in the system's own keychain (each app hands
the engine its store for them), the store is encrypted with a key kept there, and nothing secret is logged or put into an error.

## Layout

| Path | What |
| --- | --- |
| `crates/hitechcloud-mail-core` | The engine: the mail model and the `Provider` interface (`mail.rs`), the providers (Gmail, Microsoft, IMAP and SMTP), the encrypted store and the mailboxes kept in it, sending, snooze, signatures, suggestions and Apple Contacts (handed over by the app), and the shared preferences. Its `lib.rs` lists every module with what it does. |
| `crates/hitechcloud-mail-ffi` | The engine for Swift and Kotlin, through [UniFFI](https://mozilla.github.io/uniffi-rs): one `Engine` object, a `SecretStore` the app implements, and a few free functions. |
| `Package.swift`, `Sources/HiTechCloudMailCore` | The Swift package iOS uses: the generated Swift API (kept in git, never edited by hand) over `HiTechCloudMailFFI.xcframework`. |
| `scripts/build-ios-core.sh` | Builds the XCFramework (iPhone and Apple silicon simulator) and generates the Swift API. |
| `scripts/build-android-core.sh`, `android/kotlin` | Builds the shared libraries for Android (arm64-v8a, x86_64) and generates the Kotlin API (kept in git, never edited by hand). |
| `scripts/release` | Releases a version: checks, the XCFramework zip, the Android zip, `Package.swift`, the tag and the GitHub Release. |
| `docs/testing.md` | The live IMAP and SMTP tests against local servers. |
| `docs/swift.md` | The engine in Swift: setting it up in the app, and every call by area. |
| `docs/push.md` | Push for new mail on iOS: the push server's client, the Gmail watch and Graph subscription, and what the notification extension reads. |
| `docs/links.md` | Links to an email (`hitechcloud-mail://message/<Message-ID>`, as Apple Mail's `message://`): the link, the store's Message-ID index, and how each provider is asked for the rest. |
| `docs/local-store.md` | The encrypted SQLite mail store on the device: its tables, sync, search and background fill. |
| `docs/vi/` | The guides in Vietnamese: introduction, developer usage and technical reference. |
| `CHANGELOG.md`, `docs/releasing.md` | What changed in each version, and how a release is made. |

## Checking a change

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

Tests use sample data and `example.com` addresses. They never touch the network, a real mailbox, the Keychain or
the Mac app's own folders.

## How the apps use it

Every app uses a published release. The desktop, iOS and Android apps have `scripts/local-core.sh` to build against a checkout of this repo
next to them (`../core`) while trying a change: `on` switches to it, `off` goes back to the release (run it before
committing there), and `status` says which one is in use.

**Desktop** ([desktop](https://github.com/hitechcloudvn/hitechcloud-mail-desktop)) depends on the crate by its release tag, in
`Cargo.toml`:

```toml
hitechcloud-mail-core = { git = "https://github.com/hitechcloudvn/hitechcloud-mail-desktop-core", tag = "v<version>" }
```

The app brings the modules in by name (`use hitechcloud_mail_core::{mail, gmail, …}`), so its code reads `crate::mail` as
before. The `test-support` feature gives the app's own tests temporary stores. The Mac app keeps its folders where
they have always been (`~/Library/Application Support/HiTechCloud Mail`).

**iOS** ([ios](https://github.com/hitechcloudvn/hitechcloud-mail-ios)) depends on the Swift package by this repo's URL and an exact version; SwiftPM takes the release's prebuilt XCFramework, so the app builds without Rust. [The engine in Swift](docs/swift.md) has the setup and every call, by area.

**Android** ([android](https://github.com/hitechcloudvn/hitechcloud-mail-android)) downloads the release's `HiTechCloudMailCoreAndroid.zip` (the
shared libraries and the Kotlin API) at a pinned version and checksum, so it too builds without Rust.

**HarmonyOS** ([harmony](https://github.com/hitechcloudvn/hitechcloud-mail-harmony)) builds the `hitechcloud-mail-ffi` crate from
a pinned commit, inside its own `native/` module.

## Building for iOS

Needs Xcode and rustup with the iOS targets:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim   # once
./scripts/build-ios-core.sh
```

This writes `HiTechCloudMailFFI.xcframework` (not in git) and `Sources/HiTechCloudMailCore/HiTechCloudMailCore.swift` (in git, so a change to
the API shows in review: commit it with the Rust change). `Package.swift` uses the local XCFramework when it is
there.

## Building for Android

Needs the Android NDK (Android Studio's SDK Manager, or `ANDROID_NDK_HOME`), cargo-ndk and rustup with the Android
targets:

```sh
rustup target add aarch64-linux-android x86_64-linux-android   # once
cargo install cargo-ndk                                        # once
./scripts/build-android-core.sh
```

This writes `android/jniLibs` (not in git) and `android/kotlin/vn/hitechcloud/mail/core/hitechcloud_mail_ffi.kt` (in git: commit
it with the Rust change, as the Swift API). The Android app's `scripts/local-core.sh on` builds against it.

## Releasing

`./scripts/release <version>` checks the engine, builds the XCFramework zip, points `Package.swift` at it, tags the
version and publishes the GitHub Release with the [CHANGELOG.md](CHANGELOG.md) section as its notes. A release carries
the XCFramework, so that iOS can depend on the package by URL and checksum without building Rust.
[docs/releasing.md](docs/releasing.md) has the details.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) has how to work on it and the commit style
([Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/)). Found a security problem? Report it
privately: see [SECURITY.md](SECURITY.md).
Questions or ideas? Talk to us on [HiTechCloud Support](https://support.hitechcloud.vn).

## License

HiTechCloud Mail is free software, licensed under the GNU General Public License v3.0 or later ([LICENSE](LICENSE)), with an additional permission for app stores ([APP_STORE_EXCEPTION.md](APP_STORE_EXCEPTION.md)): anyone may ship HiTechCloud Mail or a fork through the App Store, Google Play or the Microsoft Store, as long as its source stays available under the same license. Versions released before this change were MIT ([docs/license-history/MIT-LICENSE.txt](docs/license-history/MIT-LICENSE.txt)).

## Project documents

[License](LICENSE) · [Notices](NOTICE) · [Security policy](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Code of conduct](CODE_OF_CONDUCT.md) · [Support](SUPPORT.md) · [Changelog](CHANGELOG.md)
