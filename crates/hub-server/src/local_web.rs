//! Local web app support for the CLI (ADR-022): `9hub` opens the dashboard in
//! the browser already signed in, and `9hub stop` ends a background hub.
//!
//! The browser never gets the admin token through a URL or a command line.
//! The CLI asks for a one-time code (`POST /api/signin-code`), opens
//! `/#/?signin=<code>`, and the page swaps the code for the token
//! (`POST /auth/local`). Codes are single use, expire after
//! [`CODE_TTL`], and work only for direct loopback requests.

use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use parking_lot::Mutex;
use serde::Deserialize;
use serde_json::json;

use crate::audit::Entry;
use crate::auth::{Origin, Principal};
use crate::crypto::sha256_hex;
use crate::state::AppState;
use crate::util::{api_error, ct_eq};

type St = State<Arc<AppState>>;

/// Lifetime of a one-time sign-in code.
const CODE_TTL: Duration = Duration::from_secs(300);
/// Unused codes kept at once (the oldest is dropped).
const MAX_CODES: usize = 8;

#[derive(Default)]
pub struct LocalWeb {
    /// SHA-256 of each unused code, with its expiry.
    codes: Mutex<Vec<(String, Instant)>>,
    /// This hub was started by `9hub serve` and may be stopped through the API
    /// (the desktop app owns its hub, so it never sets this).
    stoppable: AtomicBool,
}

impl LocalWeb {
    fn issue(&self, now: Instant) -> String {
        let code = hub_store::random_token(43);
        let mut codes = self.codes.lock();
        codes.retain(|(_, exp)| *exp > now);
        if codes.len() >= MAX_CODES {
            codes.remove(0);
        }
        codes.push((sha256_hex(&code), now + CODE_TTL));
        code
    }

    /// Use up `code`; `false` when unknown, used or expired.
    fn redeem(&self, code: &str, now: Instant) -> bool {
        let hash = sha256_hex(code.trim());
        let mut codes = self.codes.lock();
        codes.retain(|(_, exp)| *exp > now);
        match codes.iter().position(|(h, _)| ct_eq(h, &hash)) {
            Some(i) => {
                codes.remove(i);
                true
            }
            None => false,
        }
    }

    pub fn set_stoppable(&self) {
        self.stoppable.store(true, Ordering::Relaxed);
    }
}

fn token_only(p: &Principal) -> Option<Response> {
    (!matches!(p, Principal::AdminToken)).then(|| {
        api_error(
            StatusCode::FORBIDDEN,
            "only the 9hub command on this computer can do this",
        )
    })
}

/// `POST /api/signin-code` (admin token only) → `{code, expires_in_s}`.
pub async fn signin_code(State(st): St, Extension(who): Extension<Principal>) -> Response {
    if let Some(r) = token_only(&who) {
        return r;
    }
    let code = st.local_web.issue(Instant::now());
    Json(json!({ "code": code, "expires_in_s": CODE_TTL.as_secs() })).into_response()
}

#[derive(Deserialize)]
pub struct CodeBody {
    code: String,
}

/// `POST /auth/local` `{code}` → `{admin_token}`, for a browser on this computer.
pub async fn redeem(
    State(st): St,
    Extension(origin): Extension<Origin>,
    Json(b): Json<CodeBody>,
) -> Response {
    let loopback = origin
        .ip
        .as_deref()
        .and_then(|ip| ip.parse::<IpAddr>().ok())
        .is_some_and(|ip| ip.to_canonical().is_loopback());
    if origin.public || !loopback {
        return api_error(
            StatusCode::FORBIDDEN,
            "one-time sign-in links work only on the hub's own computer",
        );
    }
    let ok = st.local_web.redeem(&b.code, Instant::now());
    st.audit(Entry {
        actor: "admin-token".into(),
        ip: origin.ip.clone(),
        action: if ok { "login" } else { "login.failed" }.into(),
        target: None,
        detail: Some("one-time link".into()),
        ok,
    });
    if !ok {
        return api_error(
            StatusCode::UNAUTHORIZED,
            "This sign-in link was already used or has expired. Run 9hub again for a new one.",
        );
    }
    let mut resp = Json(json!({ "admin_token": st.admin_token() })).into_response();
    resp.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp
}

/// `POST /api/shutdown` (admin token only): stop a hub started by `9hub serve`.
pub async fn shutdown(State(st): St, Extension(who): Extension<Principal>) -> Response {
    if let Some(r) = token_only(&who) {
        return r;
    }
    if !st.local_web.stoppable.load(Ordering::Relaxed) {
        return api_error(
            StatusCode::CONFLICT,
            "this hub runs inside the 9Hub desktop app; quit the app to stop it",
        );
    }
    let state = st.clone();
    tokio::spawn(async move {
        // Let this answer reach the caller first.
        tokio::time::sleep(Duration::from_millis(100)).await;
        state.trigger_shutdown();
    });
    (StatusCode::ACCEPTED, Json(json!({ "stopping": true }))).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_single_use_and_expire() {
        let w = LocalWeb::default();
        let t0 = Instant::now();
        let a = w.issue(t0);
        let b = w.issue(t0);
        assert!(!w.redeem("nope", t0));
        assert!(w.redeem(&a, t0));
        assert!(!w.redeem(&a, t0), "single use");
        assert!(!w.redeem(&b, t0 + CODE_TTL), "expired");
    }

    #[test]
    fn unused_codes_are_bounded() {
        let w = LocalWeb::default();
        let t0 = Instant::now();
        let first = w.issue(t0);
        for _ in 0..MAX_CODES {
            w.issue(t0);
        }
        assert_eq!(w.codes.lock().len(), MAX_CODES);
        assert!(!w.redeem(&first, t0));
    }
}
