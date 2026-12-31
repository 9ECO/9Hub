//! One-time browser sign-in and remote stop for the CLI (ADR-022).

mod common;

use common::*;
use reqwest::StatusCode;
use serde_json::{json, Value};

async fn code(h: &Hub) -> String {
    let r = h.post("/api/signin-code", json!({})).await;
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    v["code"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn one_time_code_signs_a_local_browser_in_once() {
    let h = hub().await;
    let c = code(&h).await;
    let redeem = || {
        h.http
            .post(h.url("/auth/local"))
            .json(&json!({ "code": c }))
    };

    // Through a tunnel or proxy the code is refused, and not used up.
    let r = redeem()
        .header("x-forwarded-for", "198.51.100.7")
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::FORBIDDEN);

    let r = redeem().send().await.unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["cache-control"], "no-store");
    let v: Value = r.json().await.unwrap();
    assert_eq!(v["admin_token"], h.admin.as_str());

    let r = redeem().send().await.unwrap();
    assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn code_and_shutdown_need_the_admin_token() {
    let h = hub().await;
    for path in ["/api/signin-code", "/api/shutdown"] {
        let anon = h.http.post(h.url(path)).send().await.unwrap();
        assert_eq!(anon.status(), StatusCode::UNAUTHORIZED, "{path}");
        let key = h
            .http
            .post(h.url(path))
            .bearer_auth(&h.key)
            .send()
            .await
            .unwrap();
        assert_eq!(key.status(), StatusCode::UNAUTHORIZED, "{path}");
    }
    // A hub embedded in another program (desktop app, this test) is not stoppable.
    let r = h.post("/api/shutdown", json!({})).await;
    assert_eq!(r.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn owner_sessions_cannot_mint_codes() {
    let h = hub().await;
    let r = h
        .post(
            "/api/users",
            json!({"username": "boss", "password": "owner-password-1", "role": "owner"}),
        )
        .await;
    assert_eq!(r.status(), 201);
    let r = h
        .http
        .post(h.url("/auth/login"))
        .json(&json!({"username": "boss", "password": "owner-password-1"}))
        .send()
        .await
        .unwrap();
    let cookie = r.headers()["set-cookie"].to_str().unwrap().to_string();
    let v: Value = r.json().await.unwrap();
    let r = h
        .http
        .post(h.url("/api/signin-code"))
        .header("cookie", cookie.split(';').next().unwrap())
        .header("x-csrf-token", v["csrf"].as_str().unwrap())
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::FORBIDDEN);
}
