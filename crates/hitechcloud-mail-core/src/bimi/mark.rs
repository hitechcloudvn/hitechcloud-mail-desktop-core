//! Mark certificates: the evidence (`a=`) a BIMI record names for its logo. An authority
//! that issues them checked who the organisation is, that the domain is theirs, and that
//! the logo is a trademark they registered (or a government's own mark).
//!
//! A logo is `VerifiedMark`'s only when all of it holds: the certificate leads to one of the
//! authorities in `roots.pem` and is in date, it is for brand logos (`BRAND_INDICATOR`) and
//! for the sender's domain, it says the mark is registered or a government's, and the logo
//! is the one inside the certificate, never the one the record's `l=` serves. A certificate
//! for a logo that is only in use (a Common Mark Certificate) says nothing about who may use
//! it, so its logo shows with no mark, as any other. Whether the certificate was revoked is
//! not asked: it is good for about a year, and is read again every week.

use std::io::Read as _;
use std::sync::OnceLock;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use openssl::asn1::{Asn1Object, Asn1Time};
use openssl::nid::Nid;
use openssl::stack::Stack;
use openssl::x509::store::{X509Store, X509StoreBuilder};
use openssl::x509::{X509, X509NameRef, X509Ref, X509StoreContext};
use serde::{Deserialize, Serialize};

/// The most a certificate chain may be. Each logo in it is at most 32 KB before it is
/// packed, and real chains are under 20 KB.
pub(super) const MAX_CHAIN: usize = 256 * 1024;
/// The most certificates in a chain: the logo's, its authority's and the root's, and room.
const MOST_CERTIFICATES: usize = 8;

/// The key purpose of a certificate for brand logos (Brand Indicators for Message
/// Identification): 1.3.6.1.5.5.7.3.31.
const BRAND_INDICATOR: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x1F];
/// The extended key usage extension: 2.5.29.37.
const KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x25];
/// The logotype extension (RFC 3709), which holds the logo: 1.3.6.1.5.5.7.1.12.
const LOGOTYPE: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x01, 0x0C];
/// The subject's kind of mark, in words.
const MARK_TYPE: &str = "1.3.6.1.4.1.53087.1.13";
/// The kinds an authority checked the right to.
const CHECKED_TYPES: [&str; 2] = ["Registered Mark", "Government Mark"];

const SEQUENCE: u8 = 0x30;
const OBJECT: u8 = 0x06;
const OCTETS: u8 = 0x04;
const EXTENSIONS: u8 = 0xA3;

/// Whose a verified logo is, as its certificate says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedMark {
    /// The organisation the mark was checked to belong to.
    pub organisation: String,
    /// The organisational domain it was checked for.
    pub domain: String,
    /// The authority that checked it: its organisation's name.
    pub issuer: String,
    /// When its certificate expires, in milliseconds since the epoch.
    pub expires_ms: i64,
}

/// What `chain` (PEM, the logo's certificate first) proves about `organisation`, an
/// organisational domain in lowercase: whose the logo is, and the logo (an SVG). `None` when
/// any of it does not hold.
pub(super) fn verified(chain: &[u8], organisation: &str) -> Option<(VerifiedMark, Vec<u8>)> {
    verified_by(authorities()?, chain, organisation)
}

fn verified_by(
    authorities: &X509Store,
    chain: &[u8],
    organisation: &str,
) -> Option<(VerifiedMark, Vec<u8>)> {
    let certs = X509::stack_from_pem(chain).ok()?;
    let (cert, others) = certs.split_first()?;
    if certs.len() > MOST_CERTIFICATES || !leads_to(authorities, cert, others) {
        return None;
    }
    let der = cert.to_der().ok()?;
    let for_logos = children(extension(&der, KEY_USAGE)?)?
        .iter()
        .any(|&(tag, oid)| tag == OBJECT && oid == BRAND_INDICATOR);
    if !for_logos || !is_for(cert, organisation) || !is_checked_mark(cert) {
        return None;
    }
    let svg = logo_in(extension(&der, LOGOTYPE)?)?;
    let mark = VerifiedMark {
        organisation: entry(cert.subject_name(), Nid::ORGANIZATIONNAME)?,
        domain: organisation.to_string(),
        issuer: entry(cert.issuer_name(), Nid::ORGANIZATIONNAME)?,
        expires_ms: expires_ms(cert)?,
    };
    Some((mark, svg))
}

/// The authorities that issue mark certificates (`roots.pem`).
fn authorities() -> Option<&'static X509Store> {
    static STORE: OnceLock<Option<X509Store>> = OnceLock::new();
    STORE
        .get_or_init(|| {
            let mut builder = X509StoreBuilder::new().ok()?;
            for root in X509::stack_from_pem(include_bytes!("roots.pem")).ok()? {
                builder.add_cert(root).ok()?;
            }
            Some(builder.build())
        })
        .as_ref()
}

/// Whether `cert` is in date and signed, by way of `others`, by one of `authorities`.
fn leads_to(authorities: &X509Store, cert: &X509Ref, others: &[X509]) -> bool {
    let verify = || {
        let mut chain = Stack::new()?;
        for other in others {
            chain.push(other.clone())?;
        }
        X509StoreContext::new()?.init(authorities, cert, &chain, |context| context.verify_cert())
    };
    verify().unwrap_or(false)
}

/// Whether `cert` is for `organisation`: it names the domain, or its BIMI record.
fn is_for(cert: &X509Ref, organisation: &str) -> bool {
    let record = format!("default._bimi.{organisation}");
    cert.subject_alt_names().is_some_and(|names| {
        names.iter().filter_map(|name| name.dnsname()).any(|name| {
            name.eq_ignore_ascii_case(organisation) || name.eq_ignore_ascii_case(&record)
        })
    })
}

/// Whether the authority checked the right to the mark, rather than only its use.
fn is_checked_mark(cert: &X509Ref) -> bool {
    // As OpenSSL writes it: some of its versions have a name for it.
    let Ok(mark_type) = Asn1Object::from_str(MARK_TYPE).map(|kind| kind.to_string()) else {
        return false;
    };
    cert.subject_name()
        .entries()
        .filter(|entry| entry.object().to_string() == mark_type)
        .filter_map(|entry| entry.data().to_string().ok())
        .any(|kind| {
            CHECKED_TYPES
                .iter()
                .any(|checked| kind.trim().eq_ignore_ascii_case(checked))
        })
}

fn entry(name: &X509NameRef, nid: Nid) -> Option<String> {
    let entry = name.entries_by_nid(nid).next()?;
    let text = crate::mail::clean_header(&entry.data().to_string().ok()?);
    (!text.is_empty()).then_some(text)
}

fn expires_ms(cert: &X509Ref) -> Option<i64> {
    let left = Asn1Time::from_unix(0).ok()?.diff(cert.not_after()).ok()?;
    Some((i64::from(left.days) * 86_400 + i64::from(left.secs)) * 1000)
}

/// The logo a logotype extension holds: an SVG, packed with gzip, in a `data:` address.
fn logo_in(logotype: &[u8]) -> Option<Vec<u8>> {
    const DATA: &[u8] = b"data:image/svg+xml;base64,";
    let at = logotype.windows(DATA.len()).position(|w| w == DATA)? + DATA.len();
    let encoded = &logotype[at..];
    let end = encoded
        .iter()
        .position(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=')))
        .unwrap_or(encoded.len());
    let bytes = STANDARD.decode(&encoded[..end]).ok()?;
    let svg = if bytes.starts_with(&[0x1F, 0x8B]) {
        let mut svg = Vec::new();
        // One byte over the limit is enough for `is_plain` to refuse it.
        flate2::read::GzDecoder::new(bytes.as_slice())
            .take(super::MAX_LOGO as u64 + 1)
            .read_to_end(&mut svg)
            .ok()?;
        svg
    } else {
        bytes
    };
    crate::svg::is_plain(&svg).then_some(svg)
}

/// What the extension `oid` of a certificate (DER) holds.
fn extension<'a>(cert: &'a [u8], oid: &[u8]) -> Option<&'a [u8]> {
    // Certificate { TBSCertificate { ..., [3] { Extensions { Extension... } } }, ... }
    let (_, cert, _) = element(cert)?;
    let (_, body, _) = element(cert)?;
    let (_, extensions) = elements(body)?
        .into_iter()
        .find(|&(tag, _)| tag == EXTENSIONS)?;
    children(extensions)?.into_iter().find_map(|(tag, one)| {
        // Extension { extnID, critical (when it is), extnValue }
        let parts = (tag == SEQUENCE).then(|| elements(one))??;
        (parts.first() == Some(&(OBJECT, oid))).then_some(())?;
        parts.last().filter(|(tag, _)| *tag == OCTETS)?.1.into()
    })
}

/// The elements in the SEQUENCE `der` holds, as tags and contents.
fn children(der: &[u8]) -> Option<Vec<(u8, &[u8])>> {
    let (tag, content, _) = element(der)?;
    (tag == SEQUENCE).then(|| elements(content))?
}

/// The elements one after another in `der`.
fn elements(mut der: &[u8]) -> Option<Vec<(u8, &[u8])>> {
    let mut found = Vec::new();
    while !der.is_empty() {
        let (tag, content, rest) = element(der)?;
        found.push((tag, content));
        der = rest;
    }
    Some(found)
}

/// The first DER element: its tag, its contents, and what follows it.
fn element(der: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, rest) = der.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (length, rest) = match first {
        0..=0x7F => (usize::from(first), rest),
        0x81..=0x84 => {
            let (length, rest) = rest.split_at_checked(usize::from(first - 0x80))?;
            let length = length
                .iter()
                .fold(0usize, |sum, &byte| (sum << 8) | usize::from(byte));
            (length, rest)
        }
        _ => return None,
    };
    let (content, rest) = rest.split_at_checked(length)?;
    Some((tag, content, rest))
}

#[cfg(test)]
pub(super) mod tests;
