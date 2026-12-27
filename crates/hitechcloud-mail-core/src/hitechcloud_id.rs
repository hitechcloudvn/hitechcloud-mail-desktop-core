//! Gmail and Outlook through HiTechCloud ID: the app carries no OAuth client of Google's or
//! Microsoft's. HiTechCloud's identity service (IAM, `iam.hitechcloud.vn`) holds the
//! mailbox's sign-in with the provider and hands this app only short-lived access tokens
//! for it (XOAUTH2 for IMAP and SMTP, Gmail's API, Microsoft Graph's profile).
//!
//! The sign-in is one trip in the browser: IAM's `mail-oauth/<provider>/start` signs the
//! user in to HiTechCloud ID (when they are not), asks the provider for the mail permission,
//! keeps the mailbox, and sends the browser back to the app's redirect with an
//! authorization code of IAM's (PKCE), which is exchanged at IAM's token endpoint as a public
//! client (`hitechcloud-mail`). What is saved in the Keychain, where a provider's refresh
//! token would be, is a `Link`: IAM's refresh token, the mailbox's id at IAM and its address,
//! sealed in one string (`htcid1.` + base64url JSON). IAM turns its refresh token over on each
//! renewal, so every renewal hands back a new `Link` that has to be saved (`renew`).
//!
//! Errors carry no token. A refused sign-in (IAM's `invalid_grant`, or the mailbox needing to
//! be connected again) is `SignedOut`; no answer is `Offline`.

use anyhow::{Result, anyhow, bail};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::Duration;

use crate::mail::{Offline, SignedOut, sanitize};

/// The public client this app is at IAM.
pub const CLIENT_ID: &str = "hitechcloud-mail";
/// How a saved `Link` starts, so it is told from a provider's own refresh token.
pub const LINK_PREFIX: &str = "htcid1.";
const DEFAULT_BASE: &str = "https://iam.hitechcloud.vn";

/// IAM's address: `HITECHCLOUD_MAIL_IAM_BASE` (for a test system), else HiTechCloud's.
pub fn base() -> String {
    std::env::var("HITECHCLOUD_MAIL_IAM_BASE")
        .ok()
        .map(|b| b.trim().trim_end_matches('/').to_string())
        .filter(|b| b.starts_with("https://"))
        .unwrap_or_else(|| DEFAULT_BASE.to_string())
}

/// Which provider a mailbox is at, as IAM names it (`google`, `microsoft`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Google,
    Microsoft,
}

impl Provider {
    pub fn key(self) -> &'static str {
        match self {
            Provider::Google => "google",
            Provider::Microsoft => "microsoft",
        }
    }
    fn scope(self) -> &'static str {
        match self {
            Provider::Google => "openid email profile offline_access mail.google",
            Provider::Microsoft => "openid email profile offline_access mail.microsoft",
        }
    }
}

/// What is saved in the Keychain for a mailbox reached through HiTechCloud ID.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// IAM's refresh token (never the provider's).
    pub rt: String,
    /// The mailbox's id at IAM.
    pub mailbox: i64,
    pub provider: String,
    pub email: String,
}

impl Link {
    pub fn seal(&self) -> String {
        format!(
            "{LINK_PREFIX}{}",
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(self).unwrap_or_default())
        )
    }

    pub fn open(sealed: &str) -> Option<Link> {
        let raw = URL_SAFE_NO_PAD
            .decode(sealed.strip_prefix(LINK_PREFIX)?)
            .ok()?;
        let link: Link = serde_json::from_slice(&raw).ok()?;
        (!link.rt.is_empty() && link.mailbox > 0).then_some(link)
    }
}

/// Whether a saved sign-in is a HiTechCloud ID `Link`.
pub fn is_link(saved: &str) -> bool {
    saved.starts_with(LINK_PREFIX)
}

/// The page to open in the browser: HiTechCloud ID's, which goes on to Google's or
/// Microsoft's and comes back to `redirect_uri` with a code and `state`.
pub fn authorize_url(
    provider: Provider,
    redirect_uri: &str,
    verifier: &str,
    state: &str,
    hint: Option<&str>,
) -> Result<String> {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut url = url::Url::parse_with_params(
        &format!("{}/api/v1/sso/mail-oauth/{}/start", base(), provider.key()),
        &[
            ("client_id", CLIENT_ID),
            ("redirect_uri", redirect_uri),
            ("response_type", "code"),
            ("scope", provider.scope()),
            ("state", state),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
        ],
    )?;
    if let Some(hint) = hint.filter(|h| crate::mail::is_address(h)) {
        url.query_pairs_mut().append_pair("login_hint", hint);
    }
    Ok(url.into())
}

/// An access token of the provider's, as IAM handed it out.
#[derive(Clone, Debug)]
pub struct Access {
    pub access_token: String,
    pub expires_in: u64,
    pub scope: Option<String>,
    /// The `Link` to save from now on: IAM turned its refresh token over.
    pub link: Link,
}

#[derive(Deserialize)]
struct IamTokens {
    access_token: String,
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct ProviderToken {
    access_token: String,
    #[serde(default)]
    expires_in: i64,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    mailbox_id: Option<i64>,
}

#[derive(Deserialize, Default)]
struct IamError {
    #[serde(default)]
    error: String,
}

const TIMEOUT: Duration = Duration::from_secs(20);

fn refused(status: u16, body: &str) -> anyhow::Error {
    let error = serde_json::from_str::<IamError>(body)
        .unwrap_or_default()
        .error;
    match error.as_str() {
        // IAM ended the sign-in, or the provider's needs connecting again: sign in again.
        "invalid_grant" | "relink_required" | "mailbox_not_found" | "invalid_token" => SignedOut {
            account: String::new(),
        }
        .into(),
        "mail_oauth_disabled" => {
            anyhow!("Signing in through HiTechCloud ID is turned off for now.")
        }
        code => match sanitize(code) {
            c if c.is_empty() => anyhow!("HiTechCloud ID refused the sign-in ({status})"),
            c => anyhow!("HiTechCloud ID refused the sign-in ({status} {c})"),
        },
    }
}

fn post_form(path: &str, form: &[(&str, &str)], timeout: Duration) -> Result<String> {
    match crate::http::agent()
        .post(&format!("{}{path}", base()))
        .timeout(timeout)
        .send_form(form)
    {
        Ok(response) => response.into_string().map_err(|_| anyhow!(Offline)),
        Err(crate::http::Error::Status(code, response)) => {
            Err(refused(code, &response.into_string().unwrap_or_default()))
        }
        Err(_) => Err(Offline.into()),
    }
}

fn iam_token(form: &[(&str, &str)], timeout: Duration) -> Result<IamTokens> {
    let body = post_form("/api/v1/sso/oauth2/token", form, timeout)?;
    let tokens: IamTokens = serde_json::from_str(&body)
        .map_err(|_| anyhow!("HiTechCloud ID's answer was not readable"))?;
    if tokens.access_token.is_empty() {
        bail!("HiTechCloud ID did not return a sign-in");
    }
    Ok(tokens)
}

/// The provider's access token for `mailbox`, asked with IAM's access token. `resource`:
/// `None` for the mail (Gmail, or Outlook's IMAP and SMTP), `Some("graph")` for Microsoft Graph.
fn provider_token(
    iam_access: &str,
    mailbox: i64,
    resource: Option<&str>,
    timeout: Duration,
) -> Result<ProviderToken> {
    let mut body = serde_json::json!({ "mailbox_id": mailbox });
    if let Some(r) = resource {
        body["resource"] = serde_json::Value::from(r);
    }
    let request = crate::http::agent()
        .post(&format!("{}/api/v1/sso/mail-oauth/token", base()))
        .timeout(timeout)
        .set("Authorization", &format!("Bearer {iam_access}"))
        .set("Accept", "application/json");
    let text = match request.send_json(body) {
        Ok(response) => response.into_string().map_err(|_| anyhow!(Offline))?,
        Err(crate::http::Error::Status(code, response)) => {
            return Err(refused(code, &response.into_string().unwrap_or_default()));
        }
        Err(_) => return Err(Offline.into()),
    };
    let token: ProviderToken = serde_json::from_str(&text)
        .map_err(|_| anyhow!("HiTechCloud ID's answer was not readable"))?;
    if token.access_token.is_empty() {
        bail!("HiTechCloud ID did not return a token for the mailbox");
    }
    Ok(token)
}

/// The mailbox the browser came back with: IAM adds `mailbox_id` and `email` to the
/// redirect, beside the code. `None` when they are not there.
pub fn mailbox_of(callback: &str) -> Option<(i64, String)> {
    let url = url::Url::parse(callback.trim()).ok()?;
    let param = |name: &str| {
        url.query_pairs()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.into_owned())
    };
    let id = param("mailbox_id")?
        .parse::<i64>()
        .ok()
        .filter(|id| *id > 0)?;
    let email = param("email").filter(|e| crate::mail::is_address(e))?;
    Some((id, email.to_lowercase()))
}

#[derive(Deserialize)]
struct Mailboxes {
    #[serde(default)]
    mailboxes: Vec<Mailbox>,
}

#[derive(Deserialize)]
struct Mailbox {
    id: i64,
    provider: String,
    email: String,
    #[serde(default)]
    linked_at: Option<i64>,
}

/// The mailbox of `provider` connected last (the one this sign-in just connected), for a
/// redirect that did not say which (`mailbox_of`). `expected` picks that address's.
fn newest_mailbox(
    iam_access: &str,
    provider: Provider,
    expected: Option<&str>,
) -> Result<(i64, String)> {
    let request = crate::http::agent()
        .get(&format!("{}/api/v1/sso/mail-oauth/mailboxes", base()))
        .timeout(TIMEOUT)
        .set("Authorization", &format!("Bearer {iam_access}"))
        .set("Accept", "application/json");
    let text = match request.call() {
        Ok(response) => response.into_string().map_err(|_| anyhow!(Offline))?,
        Err(crate::http::Error::Status(code, response)) => {
            return Err(refused(code, &response.into_string().unwrap_or_default()));
        }
        Err(_) => return Err(Offline.into()),
    };
    let list: Mailboxes = serde_json::from_str(&text)
        .map_err(|_| anyhow!("HiTechCloud ID's answer was not readable"))?;
    list.mailboxes
        .into_iter()
        .filter(|m| m.provider == provider.key())
        .filter(|m| expected.is_none_or(|e| m.email.eq_ignore_ascii_case(e)))
        .max_by_key(|m| (m.linked_at.unwrap_or(0), m.id))
        .map(|m| (m.id, m.email.to_lowercase()))
        .ok_or_else(|| anyhow!("HiTechCloud ID did not connect a mailbox. Please try again."))
}

/// Exchanges the code the browser came back with (`callback`, the whole address, for the
/// mailbox it names) for IAM's sign-in, then asks for the mailbox's first access token.
/// Blocking (network).
pub fn exchange(
    provider: Provider,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
    callback: Option<&str>,
    expected: Option<&str>,
) -> Result<Access> {
    let tokens = iam_token(
        &[
            ("grant_type", "authorization_code"),
            ("client_id", CLIENT_ID),
            ("code", code),
            ("code_verifier", verifier),
            ("redirect_uri", redirect_uri),
        ],
        TIMEOUT,
    )?;
    let rt = tokens
        .refresh_token
        .filter(|r| !r.is_empty())
        .ok_or_else(|| anyhow!("HiTechCloud ID did not return a long-lived sign-in"))?;
    let (mailbox, email) = match callback.and_then(mailbox_of) {
        Some(found) => found,
        None => newest_mailbox(&tokens.access_token, provider, expected)?,
    };
    if let Some(expected) = expected
        && !expected.eq_ignore_ascii_case(&email)
    {
        bail!("That was another account, so nothing was changed. Choose {expected}.");
    }
    let token = provider_token(&tokens.access_token, mailbox, None, TIMEOUT)?;
    Ok(Access {
        access_token: token.access_token,
        expires_in: token.expires_in.max(0) as u64,
        scope: token.scope,
        link: Link {
            rt,
            mailbox,
            provider: provider.key().to_string(),
            email,
        },
    })
}

/// A new access token for the mailbox in `sealed` (a saved `Link`), and the `Link` to save
/// instead (IAM turned its refresh token over). `resource` as for the token endpoint.
/// Blocking (network).
pub fn renew(sealed: &str, resource: Option<&str>, timeout: Duration) -> Result<Access> {
    let link = Link::open(sealed).ok_or_else(|| {
        anyhow::Error::from(SignedOut {
            account: String::new(),
        })
    })?;
    let tokens = iam_token(
        &[
            ("grant_type", "refresh_token"),
            ("client_id", CLIENT_ID),
            ("refresh_token", &link.rt),
        ],
        timeout,
    )?;
    let next = Link {
        rt: tokens
            .refresh_token
            .filter(|r| !r.is_empty())
            .unwrap_or_else(|| link.rt.clone()),
        ..link.clone()
    };
    let token = match provider_token(&tokens.access_token, link.mailbox, resource, timeout) {
        Ok(token) => token,
        // IAM's refresh token was turned over already: the old one is spent (using it again
        // would end the whole sign-in at IAM), so the error carries the new `Link` for the
        // caller to save all the same (`pending_link`).
        Err(error) => {
            let shown = error.to_string();
            return Err(error.context(Pending {
                link: next.seal(),
                shown,
            }));
        }
    };
    if let Some(mailbox) = token.mailbox_id
        && mailbox != link.mailbox
    {
        bail!("HiTechCloud ID answered for another mailbox");
    }
    Ok(Access {
        access_token: token.access_token,
        expires_in: token.expires_in.max(0) as u64,
        scope: token.scope,
        link: next,
    })
}

/// A renewal that turned IAM's refresh token over but did not get the mailbox's token: the
/// `Link` to save all the same (`pending_link`). It reads as the failure it wraps.
#[derive(Debug)]
pub struct Pending {
    link: String,
    shown: String,
}

impl std::error::Error for Pending {}

impl std::fmt::Display for Pending {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.shown)
    }
}

/// The `Link` a failed `renew` still has to have saved, when IAM turned its refresh token
/// over before the failure.
pub fn pending_link(error: &anyhow::Error) -> Option<String> {
    // `anyhow` hands out a context it was given by `downcast_ref`, not in `chain`.
    error
        .downcast_ref::<Pending>()
        .or_else(|| {
            error
                .chain()
                .find_map(|cause| cause.downcast_ref::<Pending>())
        })
        .map(|p| p.link.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetching::serve::{Reply, Server};

    fn link() -> Link {
        Link {
            rt: "rt_1".into(),
            mailbox: 7,
            provider: "google".into(),
            email: "u@gmail.com".into(),
        }
    }

    #[test]
    fn a_link_seals_and_opens() {
        let sealed = link().seal();
        assert!(is_link(&sealed) && !is_link("1//google-refresh"));
        assert_eq!(Link::open(&sealed), Some(link()));
        assert_eq!(Link::open("htcid1.!!"), None);
        assert_eq!(
            Link::open(
                &Link {
                    mailbox: 0,
                    ..link()
                }
                .seal()
            ),
            None
        );
    }

    #[test]
    fn the_sign_in_page_is_hitechcloud_ids() {
        let url = authorize_url(
            Provider::Microsoft,
            "http://127.0.0.1:5000",
            "v",
            "s",
            Some("me@outlook.com"),
        )
        .unwrap();
        assert!(
            url.starts_with("https://iam.hitechcloud.vn/api/v1/sso/mail-oauth/microsoft/start?")
        );
        for want in [
            "client_id=hitechcloud-mail",
            "mail.microsoft",
            "code_challenge_method=S256",
            "state=s",
            "login_hint=me%40outlook.com",
        ] {
            assert!(url.contains(want), "{want}");
        }
        assert!(!url.contains("client_secret"));
    }

    #[test]
    fn the_mailbox_is_read_from_the_redirect() {
        assert_eq!(
            mailbox_of(
                "vn.hitechcloud.mail:/oauth?code=c&state=s&mailbox_id=12&email=U%40Gmail.com"
            ),
            Some((12, "u@gmail.com".into()))
        );
        assert_eq!(mailbox_of("vn.hitechcloud.mail:/oauth?code=c"), None);
        assert_eq!(
            mailbox_of("http://127.0.0.1:5/?mailbox_id=x&email=a@b.c"),
            None
        );
    }

    #[test]
    fn a_renewal_turns_the_sign_in_over_and_returns_the_mailboxs_token() {
        let server = Server::start(&["iam.hitechcloud.vn"]);
        // IAM takes only the newest refresh token: the one it turned over is spent.
        let current = std::sync::Mutex::new("rt_1".to_string());
        server.handle(move |asked| {
            // Takes the newest refresh token once, and turns it over.
            let take = |given: Option<String>| {
                let mut current = current.lock().unwrap();
                let good = given.as_deref() == Some(current.as_str()) && *current == "rt_1";
                if good {
                    *current = "rt_2".into();
                }
                good
            };
            Some(match asked.path.as_str() {
                "/api/v1/sso/oauth2/token" if take(asked.form("refresh_token")) => {
                    Reply::json(200, &serde_json::json!({"access_token": "at_iam", "refresh_token": "rt_2", "token_type": "Bearer"}))
                }
                "/api/v1/sso/oauth2/token" => Reply::json(400, &serde_json::json!({"error": "invalid_grant"})),
                "/api/v1/sso/mail-oauth/token" if asked.header("authorization") == Some("Bearer at_iam") => {
                    assert_eq!(asked.json()["mailbox_id"], 7);
                    Reply::json(200, &serde_json::json!({"access_token": "ya29.x", "expires_in": 3599, "scope": "https://mail.google.com/", "mailbox_id": 7}))
                }
                _ => Reply::json(401, &serde_json::json!({"error": "invalid_token"})),
            })
        });
        let access = renew(&link().seal(), None, TIMEOUT).unwrap();
        assert_eq!(access.access_token, "ya29.x");
        assert_eq!(access.link.rt, "rt_2");
        // The old one is refused now: signed out.
        let error = renew(&link().seal(), None, TIMEOUT).unwrap_err();
        assert!(error.is::<SignedOut>());
    }

    #[test]
    fn a_mailbox_to_connect_again_is_signed_out_and_keeps_the_turned_over_sign_in() {
        let server = Server::start(&["iam.hitechcloud.vn"]);
        server.handle(|asked| {
            Some(match asked.path.as_str() {
                "/api/v1/sso/oauth2/token" => Reply::json(
                    200,
                    &serde_json::json!({"access_token": "at", "refresh_token": "rt_9"}),
                ),
                _ => Reply::json(
                    409,
                    &serde_json::json!({"ok": false, "error": "relink_required"}),
                ),
            })
        });
        let error = renew(&link().seal(), None, TIMEOUT).unwrap_err();
        assert!(error.is::<SignedOut>());
        assert_eq!(
            Link::open(&pending_link(&error).unwrap()).unwrap().rt,
            "rt_9"
        );
    }

    #[test]
    fn a_code_is_exchanged_for_the_sign_in_and_the_mailbox() {
        let server = Server::start(&["iam.hitechcloud.vn"]);
        server.handle(|asked| {
            Some(match asked.path.as_str() {
                "/api/v1/sso/oauth2/token" => {
                    assert_eq!(asked.form("grant_type").as_deref(), Some("authorization_code"));
                    assert_eq!(asked.form("code_verifier").as_deref(), Some("ver"));
                    Reply::json(200, &serde_json::json!({"access_token": "at", "refresh_token": "rt_a"}))
                }
                "/api/v1/sso/mail-oauth/mailboxes" => Reply::json(
                    200,
                    &serde_json::json!({"mailboxes": [
                        {"id": 3, "provider": "google", "email": "old@gmail.com", "linked_at": 10},
                        {"id": 4, "provider": "google", "email": "new@gmail.com", "linked_at": 20},
                        {"id": 5, "provider": "microsoft", "email": "x@outlook.com", "linked_at": 30}
                    ]}),
                ),
                "/api/v1/sso/mail-oauth/token" => Reply::json(200, &serde_json::json!({"access_token": "ya29", "expires_in": 3600})),
                _ => Reply::status(404),
            })
        });
        let access = exchange(
            Provider::Google,
            "c",
            "ver",
            "http://127.0.0.1:1",
            None,
            None,
        )
        .unwrap();
        assert_eq!(
            (
                access.link.mailbox,
                access.link.email.as_str(),
                access.link.rt.as_str()
            ),
            (4, "new@gmail.com", "rt_a")
        );
        let access = exchange(
            Provider::Google,
            "c",
            "ver",
            "http://127.0.0.1:1",
            Some("vn.hitechcloud.mail:/oauth?code=c&mailbox_id=3&email=old%40gmail.com"),
            None,
        )
        .unwrap();
        assert_eq!(access.link.mailbox, 3);
        let wrong = exchange(
            Provider::Google,
            "c",
            "ver",
            "http://127.0.0.1:1",
            None,
            Some("someone@gmail.com"),
        )
        .unwrap_err();
        assert!(wrong.to_string().contains("did not connect"));
    }
}
