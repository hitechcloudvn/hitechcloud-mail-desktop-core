<p align="center"><img src="images/banner-en.png" alt="hitechcloud-mail-core"></p>

# hitechcloud-mail-core: showcase

**English** · [Tiếng Việt](SHOWCASE.vi.md) · [Back to README](../../README.md)

The mail engine that every HiTechCloud Mail app runs, in Rust and without a UI.

Download: [PowerPoint](hitechcloud-mail-desktop-core-en.pptx) · [PDF](hitechcloud-mail-desktop-core-en.pdf)

Full set in Vietnamese: [PowerPoint](hitechcloud-mail-desktop-core-day-du-vi.pptx) · [PDF](hitechcloud-mail-desktop-core-day-du-vi.pdf) · [Catalog](hitechcloud-mail-desktop-core-catalog-vi.pdf) · [Handbook](hitechcloud-mail-desktop-core-so-tay-ky-thuat-vi.pdf) · [Guides](../vi/README.md)

## One engine instead of four

| Before | With this project |
| --- | --- |
| Each app would sync and parse mail its own way | All apps share the same code and the same tests |
| A security fix has to be repeated per platform | Fix it once, every app takes the new release |
| Phone developers would need a Rust toolchain | iOS and Android use prebuilt, checksummed binaries |

## What the engine handles

<img src="images/features-en.png" alt="Accounts; Mail; Sending; Trust; On the device; Secrets">

## From Rust to an app

<img src="images/flow-en.png" alt="Core crate → FFI crate → Release → Apps">

## Layout

| Part | What it does |
| --- | --- |
| crates/hitechcloud-mail-core | The engine and the Provider interface |
| crates/hitechcloud-mail-ffi | Bindings for Swift and Kotlin |
| Package.swift, Sources/ | Swift package that iOS depends on |
| android/kotlin | Generated Kotlin API |
| scripts/ | Builds for iOS and Android, and the release script |
| docs/ | Swift calls, push, links, testing and releasing |

## Work on the engine

1. Install Rust with rustup and clone the repository
2. Run cargo test --workspace, no network needed
3. Use scripts/local-core.sh on in an app to try your copy
4. Commit generated Swift and Kotlin files with the Rust change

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

## Keep in mind

- **No user interface.** You need one of the apps, or your own, to use it
- **Generated files.** The Swift and Kotlin APIs are generated, never edit them by hand
- **Live tests are separate.** IMAP and SMTP tests need local servers, see docs/testing.md

## Deck preview

[<img src="images/deck-en.png" alt="Deck preview">](hitechcloud-mail-desktop-core-en.pdf)
