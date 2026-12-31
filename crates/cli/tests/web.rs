//! `9hub open` / `9hub stop` with the real binary (ADR-022).

use std::path::Path;
use std::process::{Command, Output};

fn hub(home: &Path, port: u16, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_9hub"))
        .args(args)
        .env("NINEHUB_HOME", home)
        .env("NINEHUB_UI_DIR", home.join("ui"))
        .env("NINEHUB_PORT", port.to_string())
        .env("NINEHUB_SECRETS", "file")
        .env("NINEHUB_CATALOG_AUTO_UPDATE", "0")
        .env_remove("NINEHUB_HOST")
        .env_remove("NINEHUB_SERVER")
        .output()
        .expect("run 9hub")
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .expect("free port")
        .port()
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn open_starts_a_background_hub_and_stop_ends_it() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::create_dir(dir.path().join("ui")).expect("ui dir");
    std::fs::write(dir.path().join("ui/index.html"), "<html></html>").expect("index");
    let port = free_port();

    let first = hub(dir.path(), port, &["open", "--no-browser"]);
    assert!(first.status.success(), "{}", text(&first));
    let link = format!("http://127.0.0.1:{port}/#/?signin=");
    assert!(text(&first).contains(&link), "{}", text(&first));

    // The hub outlives the command; a second run reuses it with a fresh link.
    let second = hub(dir.path(), port, &["open", "--no-browser"]);
    assert!(second.status.success(), "{}", text(&second));
    assert_ne!(text(&first), text(&second));

    let stop = hub(dir.path(), port, &["stop"]);
    assert!(stop.status.success(), "{}", text(&stop));
    assert!(text(&stop).contains("stopped"), "{}", text(&stop));
    let again = hub(dir.path(), port, &["stop"]);
    assert!(text(&again).contains("not running"), "{}", text(&again));
}

#[test]
fn open_explains_a_port_in_use() {
    let dir = tempfile::tempdir().expect("tempdir");
    let taken = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = taken.local_addr().expect("addr").port();
    let o = hub(dir.path(), port, &["open", "--no-browser"]);
    assert!(!o.status.success());
    assert!(text(&o).contains("stopped right away"), "{}", text(&o));
}
