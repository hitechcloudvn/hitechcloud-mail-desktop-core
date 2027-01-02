# Changes by HiTechCloud

This repository is a modified version of **Nimbra core**, the mail engine of the Nimbra email client:

| | |
| --- | --- |
| Original work | https://github.com/nimbra-mail/core |
| Based on | commit `2ce345d3e1ee867be9f683c13f6e660e06b9f70b`, tag `v0.1.132` (2026-12-26) |
| Original authors | Luan Gjokaj and the Nimbra contributors (the full git history is kept here) |
| License | GPL-3.0-or-later with the app store permission (LICENSE, APP_STORE_EXCEPTION.md), unchanged; HiTechCloud's changes are under the same license |
| Modified by | Pho Tue Software Solutions JSC (HiTechCloud), https://hitechcloud.vn |

## 2026-12-27: 0.1.132-hitechcloud.1

Rebranded as HiTechCloud Mail. The engine's behaviour is upstream's; only names and endpoints change.

1. Names: crates `nimbra-core` and `nimbra-ffi` are `hitechcloud-mail-core` and `hitechcloud-mail-ffi` (Rust `hitechcloud_mail_core`, `hitechcloud_mail_ffi`); the Swift package and module are `HiTechCloudMailCore` over `HiTechCloudMailFFI.xcframework`; the Kotlin package is `vn.hitechcloud.mail.core`; the Android release zip is `HiTechCloudMailCoreAndroid.zip`. Types such as `NimbraError` are `HiTechCloudMailError`. The Swift and Kotlin bindings were generated again from the renamed library (their UniFFI checksums depend on the names).
2. Identifiers: bundle and package ids `vn.hitechcloud.mail`, message links `hitechcloud-mail://`, the keychain service, environment variables `HITECHCLOUD_MAIL_*`, the phone setup file's magic (`HITECH/1`) and the store's key derivation label. Data written by Nimbra is not read by HiTechCloud Mail: it is a separate app.
3. Endpoints: no request goes to Nimbra's servers. The push server address is `push-mail.hitechcloud.vn` (the relay is hitechcloudvn/hitechcloud-mail-push, not deployed yet), so push for new mail stays off on iOS and Android until it runs there. Sign-in clients for Google and Microsoft are given at build time (`HITECHCLOUD_MAIL_BUILTIN_*`) and are not set: HiTechCloud has to register its own. Links point to https://hitechcloud.vn and https://support.hitechcloud.vn.
4. Icons: the engine's app icon pictures are made from HiTechCloud's logo (tools/rebrand/brand, unchanged files from hitechcloud.vn).
5. Releases: GitHub-hosted runners instead of Blacksmith; the release workflow accepts versions like `0.1.132-hitechcloud.1` and runs with the workflow's token when no `RELEASE_TOKEN` is set.
6. Added NOTICE, this file and tools/rebrand/.

## 2026-12-29: 0.1.140-hitechcloud.1

1. Merged upstream core up to `v0.1.140` (commit `8dc4e85`, 2026-12-29).
2. Added verified brand logos: `bimi/mark.rs` checks the Verified Mark Certificate a BIMI record names, against the roots in `bimi/roots.pem` (DigiCert, GlobalSign, SSL.com, each taken from its authority's own server).
3. Added the authorities Mozilla trusts for email alone to S/MIME on Linux, iOS and Android: `smime/email_roots.pem`, from NSS's certdata.txt (MPL 2.0), written by `scripts/update-email-roots.py`.

## 2026-12-30: merged upstream 0.1.141

1. Merged upstream core up to `v0.1.141` (commit `0e22ceb`, 2026-12-29).

## 2026-12-30: merged upstream 0.1.143

1. Merged upstream core up to `v0.1.143` (commit `b0bd620`, 2026-12-30): mail grouped by sender.

## 2026-12-31: merged upstream 0.1.144

1. Merged upstream core up to `v0.1.144` (commit `c44fe27`, 2026-12-30): a message from one account can be put into a folder of another.

## 2027-01-02: merged upstream 0.1.149

1. Merged upstream core up to `v0.1.149` (commit `4501537`, 2027-01-01): a search of the kept mail finds near words and is quicker in large mailboxes, templates keep recipients, tags work on Zoho and stay on iCloud, JMAP and Gmail accounts take mail from another account, and the Linux keyring may restart.
2. Took these pull requests, still open upstream: #471, #472, #474, #475, #484, #486, #492 and #494 (with #488). When upstream merges them, its version wins.

## Keeping up with upstream

```sh
git fetch upstream --tags
git merge upstream/main            # or the upstream release tag
python3 tools/rebrand/rebrand.py core --icons   # needs Pillow for --icons, and cargo
./scripts/build-ios-core.sh        # on a Mac: regenerates the Swift bindings
./scripts/build-android-core.sh    # regenerates the Kotlin bindings
python3 tools/rebrand/rebrand.py core --check   # nothing left to rename
```

`--check` exits 1 while anything still needs renaming. Files with the upstream authors' notices (LICENSE, APP_STORE_EXCEPTION.md, docs/license-history/) are never changed.
