use std::sync::LazyLock;

use openssl::asn1::Asn1OctetString;
use openssl::bn::BigNum;
use openssl::hash::MessageDigest;
use openssl::pkey::{PKey, Private};
use openssl::rsa::Rsa;
use openssl::x509::extension::{BasicConstraints, SubjectAlternativeName};
use openssl::x509::{X509Extension, X509NameBuilder};

use super::*;

const LOGO: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" version="1.2" baseProfile="tiny-ps" viewBox="0 0 10 10"><circle cx="5" cy="5" r="5"/></svg>"#;

struct Party {
    cert: X509,
    key: PKey<Private>,
}

/// What a certificate under test says; `Default` is one that holds.
struct Says {
    mark_type: Option<&'static str>,
    domain: &'static str,
    for_logos: bool,
    logo: Vec<u8>,
    days: (i64, i64),
}

impl Default for Says {
    fn default() -> Self {
        Says {
            mark_type: Some("Registered Mark"),
            domain: "brand.com",
            for_logos: true,
            logo: LOGO.to_vec(),
            days: (-1, 300),
        }
    }
}

fn at(days: i64) -> Asn1Time {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    Asn1Time::from_unix(now + days * 86_400).unwrap()
}

fn der(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag, 0x82];
    out.extend((content.len() as u16).to_be_bytes());
    out.extend(content);
    out
}

fn authority(name: &str) -> Party {
    let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
    let mut subject = X509NameBuilder::new().unwrap();
    subject.append_entry_by_text("O", name).unwrap();
    let subject = subject.build();
    let mut cert = X509::builder().unwrap();
    cert.set_version(2).unwrap();
    cert.set_serial_number(&BigNum::from_u32(1).unwrap().to_asn1_integer().unwrap())
        .unwrap();
    cert.set_subject_name(&subject).unwrap();
    cert.set_issuer_name(&subject).unwrap();
    cert.set_pubkey(&key).unwrap();
    cert.set_not_before(&at(-1000)).unwrap();
    cert.set_not_after(&at(1000)).unwrap();
    cert.append_extension(BasicConstraints::new().critical().ca().build().unwrap())
        .unwrap();
    cert.sign(&key, MessageDigest::sha256()).unwrap();
    Party {
        cert: cert.build(),
        key,
    }
}

static AUTHORITY: LazyLock<Party> = LazyLock::new(|| authority("Mark Authority"));

fn trusting(authority: &Party) -> X509Store {
    let mut store = X509StoreBuilder::new().unwrap();
    store.add_cert(authority.cert.clone()).unwrap();
    store.build()
}

/// A mark certificate (PEM) by `AUTHORITY`.
fn chain(says: &Says) -> Vec<u8> {
    let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
    let mut subject = X509NameBuilder::new().unwrap();
    subject.append_entry_by_text("O", "Brand Inc.").unwrap();
    if let Some(kind) = says.mark_type {
        subject
            .append_entry_by_text("1.3.6.1.4.1.53087.1.13", kind)
            .unwrap();
    }
    let mut cert = X509::builder().unwrap();
    cert.set_version(2).unwrap();
    cert.set_serial_number(&BigNum::from_u32(2).unwrap().to_asn1_integer().unwrap())
        .unwrap();
    cert.set_subject_name(&subject.build()).unwrap();
    cert.set_issuer_name(AUTHORITY.cert.subject_name()).unwrap();
    cert.set_pubkey(&key).unwrap();
    cert.set_not_before(&at(says.days.0)).unwrap();
    cert.set_not_after(&at(says.days.1)).unwrap();
    let names = SubjectAlternativeName::new()
        .dns(says.domain)
        .build(&cert.x509v3_context(Some(&AUTHORITY.cert), None))
        .unwrap();
    cert.append_extension(names).unwrap();
    let mut add = |oid: &str, value: &[u8]| {
        cert.append_extension(
            X509Extension::new_from_der(
                &Asn1Object::from_str(oid).unwrap(),
                false,
                &Asn1OctetString::new_from_bytes(value).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    };
    // Brand logos, or a website's.
    let purpose: &[u8] = if says.for_logos {
        BRAND_INDICATOR
    } else {
        &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01]
    };
    let mut usage = vec![OBJECT, purpose.len() as u8];
    usage.extend(purpose);
    add("2.5.29.37", &der(SEQUENCE, &usage));
    let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut packed, &says.logo).unwrap();
    let address = format!(
        "data:image/svg+xml;base64,{}",
        STANDARD.encode(packed.finish().unwrap())
    );
    add(
        "1.3.6.1.5.5.7.1.12",
        &der(SEQUENCE, &der(0x16, address.as_bytes())),
    );
    cert.sign(&AUTHORITY.key, MessageDigest::sha256()).unwrap();
    cert.build().to_pem().unwrap()
}

fn check(says: Says) -> Option<(VerifiedMark, Vec<u8>)> {
    verified_by(&trusting(&AUTHORITY), &chain(&says), "brand.com")
}

#[test]
fn a_certificate_that_holds_says_whose_the_logo_is_and_gives_it() {
    for (kind, domain) in [
        ("Registered Mark", "brand.com"),
        ("Government Mark", "Default._bimi.Brand.com"),
    ] {
        let (mark, svg) = check(Says {
            mark_type: Some(kind),
            domain,
            ..Says::default()
        })
        .expect(kind);
        assert_eq!(svg, LOGO);
        assert_eq!(mark.organisation, "Brand Inc.");
        assert_eq!(mark.domain, "brand.com");
        assert_eq!(mark.issuer, "Mark Authority");
        let days = (mark.expires_ms - super::super::now_ms() as i64) / 86_400_000;
        assert!((299..=300).contains(&days), "{days}");
    }
}

#[test]
fn a_certificate_that_does_not_hold_verifies_nothing() {
    let cases = [
        (
            "only in use",
            Says {
                mark_type: Some("Prior Use Mark"),
                ..Says::default()
            },
        ),
        (
            "no kind of mark",
            Says {
                mark_type: None,
                ..Says::default()
            },
        ),
        (
            "another domain",
            Says {
                domain: "other.com",
                ..Says::default()
            },
        ),
        (
            "a subdomain",
            Says {
                domain: "mail.brand.com",
                ..Says::default()
            },
        ),
        (
            "for websites",
            Says {
                for_logos: false,
                ..Says::default()
            },
        ),
        (
            "expired",
            Says {
                days: (-300, -1),
                ..Says::default()
            },
        ),
        (
            "not begun",
            Says {
                days: (1, 300),
                ..Says::default()
            },
        ),
        (
            "a logo that runs scripts",
            Says {
                logo: b"<svg xmlns=\"http://www.w3.org/2000/svg\"><script/></svg>".to_vec(),
                ..Says::default()
            },
        ),
        (
            "a logo that unpacks past the limit",
            Says {
                logo: [LOGO, &vec![b' '; super::super::MAX_LOGO]].concat(),
                ..Says::default()
            },
        ),
    ];
    for (what, says) in cases {
        assert_eq!(check(says), None, "{what}");
    }
}

#[test]
fn only_the_authorities_for_marks_are_believed() {
    let held = chain(&Says::default());
    assert_eq!(
        verified_by(&trusting(&authority("Mark Authority")), &held, "brand.com"),
        None,
        "one of the same name"
    );
    assert_eq!(verified(&held, "brand.com"), None, "the real ones");
    // Its own root sent along does not make it trusted.
    let with_root = [held, AUTHORITY.cert.to_pem().unwrap()].concat();
    assert_eq!(verified(&with_root, "brand.com"), None);
}

#[test]
fn what_is_no_certificate_is_nothing() {
    let store = trusting(&AUTHORITY);
    let held = chain(&Says::default());
    for bytes in [
        &b""[..],
        b"-----BEGIN CERTIFICATE-----",
        &held[..held.len() / 2],
    ] {
        assert_eq!(verified_by(&store, bytes, "brand.com"), None);
    }
    // A cut or lying DER length never reads past its end.
    for der in [
        &[][..],
        &[0x30],
        &[0x30, 0x05, 0x01],
        &[0x30, 0x84, 0xFF, 0xFF, 0xFF, 0xFF],
    ] {
        assert_eq!(element(der), None);
    }
}

#[test]
fn the_built_in_authorities_are_the_three_that_issue_marks() {
    let roots = X509::stack_from_pem(include_bytes!("../roots.pem")).unwrap();
    let names: Vec<String> = roots
        .iter()
        .filter_map(|root| entry(root.subject_name(), Nid::COMMONNAME))
        .collect();
    assert_eq!(
        names,
        [
            "DigiCert Verified Mark Root CA",
            "GlobalSign Verified Mark Root R42",
            "SSL.com VMC RSA Root CA 2024"
        ]
    );
    assert!(authorities().is_some());
}

/// Real certificates, each saved as `<domain>.pem` in the folder `MARK_CHAINS` names (what a
/// BIMI record's `a=` serves): says what each proves.
#[test]
#[ignore = "reads certificates saved from real brands"]
fn real_chains() {
    let folder = std::env::var("MARK_CHAINS").expect("MARK_CHAINS");
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|file| file.unwrap().path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "pem"))
        .collect();
    files.sort();
    for path in files {
        let domain = path.file_stem().unwrap().to_string_lossy().into_owned();
        match verified(&std::fs::read(&path).unwrap(), &domain) {
            Some((mark, svg)) => {
                assert!(crate::svg::to_png(&svg, 64).is_some(), "{domain}");
                println!("{domain}: {} by {}", mark.organisation, mark.issuer);
            }
            None => println!("{domain}: not verified"),
        }
    }
}
