//! `9hub` / `9hub open`: run the hub in the background and open the web app,
//! signed in. `9hub stop`: end that hub (ADR-022).

use std::ffi::OsString;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use hub_store::{Config, Paths};
use serde_json::{json, Value};

/// How long a new background hub may take to answer.
const START_TIMEOUT: Duration = Duration::from_secs(30);

/// Set for a background hub that has to write its own log file (Windows).
pub const LOG_FILE_ENV: &str = "NINEHUB_LOG_FILE";

/// The log file named by [`LOG_FILE_ENV`], opened for appending.
pub fn own_log() -> Option<std::fs::File> {
    let path = std::env::var_os(LOG_FILE_ENV).filter(|v| !v.is_empty())?;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .ok()
}

/// What plain `9hub` does: the web app when a person runs it in a terminal,
/// the router in the foreground otherwise (services, containers, scripts).
pub fn default_is_open(paths: &Paths) -> bool {
    std::io::stdin().is_terminal()
        && std::io::stdout().is_terminal()
        && !crate::server_mode(&config(paths).unwrap_or_default())
}

/// The config as a hub started now would use it, including `NINEHUB_HOST` and
/// `NINEHUB_PORT`. Never creates the file: the hub does that on its first run.
fn config(paths: &Paths) -> Result<Config> {
    let mut cfg = match std::fs::read_to_string(&paths.config_file) {
        Ok(text) => Config::parse(&text)
            .with_context(|| format!("cannot read {}", paths.config_file.display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
        Err(e) => {
            return Err(e).with_context(|| format!("cannot read {}", paths.config_file.display()))
        }
    };
    let env = |k| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    if let Some(h) = env("NINEHUB_HOST") {
        cfg.host = h;
    }
    if let Some(p) = env("NINEHUB_PORT") {
        cfg.port = p.trim().parse().context("NINEHUB_PORT is not a port")?;
    }
    Ok(cfg)
}

/// Version of the hub answering at `cfg`'s address, if one does.
async fn running_version(cfg: &Config) -> Option<String> {
    let base = crate::local_base_url(cfg);
    if !hub_server::is_9hub_at(&base).await {
        return None;
    }
    let v: Value = crate::local_http()
        .get(format!("{base}/health"))
        .timeout(Duration::from_secs(2))
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    Some(v["version"].as_str().unwrap_or("unknown").to_string())
}

pub async fn open(paths: &Paths, no_browser: bool) -> Result<()> {
    let mut cfg = config(paths)?;
    if crate::server_mode(&cfg) {
        bail!("this hub runs in server mode: open its public URL and sign in with your account");
    }
    let mine = env!("CARGO_PKG_VERSION");
    match running_version(&cfg).await {
        Some(v) if v == mine => {}
        Some(v) => println!(
            "Note: the running hub is v{v}, this command is v{mine}. \
             To switch: `9hub stop` (or quit the desktop app), then `9hub`."
        ),
        None => {
            start_background(paths, &cfg).await?;
            // The first run creates the config with its tokens.
            cfg = config(paths)?;
        }
    }

    let base = crate::local_base_url(&cfg);
    if !serves_web_app(&base).await {
        bail!(
            "the hub is running at {base}, but this build has no web app inside. \
             Install a release build (https://github.com/9eco/9hub#1-install)"
        );
    }
    let v = crate::admin(
        &cfg,
        reqwest::Method::POST,
        "/api/signin-code",
        Some(json!({})),
    )
    .await
    .context("the running hub cannot create a sign-in link; run `9hub stop`, then `9hub`")?;
    let code = v["code"]
        .as_str()
        .context("unexpected answer from the hub")?;
    let link = format!("{base}/#/?signin={code}");

    println!("9Hub is running in the background: {base}/");
    if !no_browser && has_display() && open_browser(&link) {
        println!("Opened the web app in your browser. If no window appeared, open this link:");
    } else {
        println!("Open this link in a browser on this computer:");
    }
    println!("  {link}");
    println!("  (works once, for 5 minutes; run `9hub` again for a new one)");
    if std::env::var_os("SSH_CONNECTION").is_some() {
        println!(
            "Over SSH, forward the port first:  ssh -L {0}:127.0.0.1:{0} <this machine>",
            cfg.port
        );
    }
    println!();
    println!("  9hub connect claude-code   point a coding tool at 9Hub (list: 9hub clients)");
    println!("  9hub stop                  stop the hub");
    Ok(())
}

pub async fn stop(paths: &Paths) -> Result<()> {
    let cfg = config(paths)?;
    if running_version(&cfg).await.is_none() {
        println!("9Hub is not running at {}.", crate::local_base_url(&cfg));
        return Ok(());
    }
    crate::admin(
        &cfg,
        reqwest::Method::POST,
        "/api/shutdown",
        Some(json!({})),
    )
    .await
    .context("cannot stop the running hub")?;
    let t0 = Instant::now();
    while running_version(&cfg).await.is_some() {
        if t0.elapsed() > Duration::from_secs(15) {
            bail!(
                "the hub is still running; a service manager may have restarted it \
                 (e.g. `brew services stop ninehub`)"
            );
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
    println!(
        "9Hub stopped. Tools connected to it cannot reach a model until you run `9hub` again."
    );
    Ok(())
}

async fn serves_web_app(base: &str) -> bool {
    match crate::local_http()
        .get(format!("{base}/"))
        .timeout(Duration::from_secs(5))
        .send()
        .await
    {
        Ok(r) => {
            r.status().is_success()
                && r.headers()
                    .get("content-type")
                    .and_then(|v| v.to_str().ok())
                    .is_some_and(|v| v.starts_with("text/html"))
        }
        Err(_) => false,
    }
}

fn log_file(paths: &Paths) -> PathBuf {
    paths.data_dir.join("hub.log")
}

/// Start `9hub serve` detached from this terminal and wait until it answers.
async fn start_background(paths: &Paths, cfg: &Config) -> Result<()> {
    paths.ensure_dirs()?;
    let log = log_file(paths);
    // Keep the previous run's log: it holds the reason if that one crashed.
    if log.exists() {
        let _ = std::fs::rename(&log, log.with_extension("log.1"));
    }
    let err =
        std::fs::File::create(&log).with_context(|| format!("cannot write {}", log.display()))?;
    let exe = std::env::current_exe().context("cannot find the 9hub binary")?;
    let mut child = spawn_hub(&exe, paths, err, &log)?;

    let base = crate::local_base_url(cfg);
    let t0 = Instant::now();
    loop {
        if hub_server::is_9hub_at(&base).await {
            return Ok(());
        }
        if child.stopped()? {
            // Another `9hub` may have won the race for the port.
            if hub_server::is_9hub_at(&base).await {
                return Ok(());
            }
            bail!("the hub stopped right away\n{}", tail(&log));
        }
        if t0.elapsed() > START_TIMEOUT {
            child.give_up();
            bail!(
                "the hub did not answer at {base} within {}s\n{}",
                START_TIMEOUT.as_secs(),
                tail(&log)
            );
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

fn tail(log: &Path) -> String {
    let text = std::fs::read_to_string(log).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let from = lines.len().saturating_sub(10);
    format!("{}\n(log: {})", lines[from..].join("\n"), log.display())
}

/// `9hub serve`, outliving this command and its terminal.
fn hub_command(program: &Path, paths: &Paths) -> Result<Command> {
    let mut cmd = Command::new(program);
    // Do not keep the folder the user happens to be in busy.
    cmd.current_dir(&paths.data_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if std::env::var_os("RUST_LOG").is_none() {
        cmd.env("RUST_LOG", "warn");
    }
    for key in ["NINEHUB_HOME", hub_server::UI_DIR_ENV] {
        if let Some(dir) = std::env::var_os(key).filter(|v| !v.is_empty()) {
            cmd.env(key, std::path::absolute(dir)?);
        }
    }
    Ok(cmd)
}

#[cfg(not(windows))]
struct Hub(std::process::Child);

#[cfg(not(windows))]
impl Hub {
    fn stopped(&mut self) -> Result<bool> {
        Ok(self.0.try_wait()?.is_some())
    }

    fn give_up(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(not(windows))]
fn spawn_hub(exe: &Path, paths: &Paths, err: std::fs::File, _log: &Path) -> Result<Hub> {
    let mut cmd = hub_command(exe, paths)?;
    cmd.arg("serve").stderr(err);
    #[cfg(unix)]
    {
        // Own process group: Ctrl-C and the terminal's hang-up go to the
        // foreground group only.
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    Ok(Hub(cmd.spawn().context("cannot start the hub")?))
}

/// On Windows a child inherits every inheritable handle, so a hub started
/// directly would hold the caller's output pipe open and `9hub open | more`, or
/// a script reading our output, would never end. `Start-Process` starts it
/// through the shell, which passes no handles; the hub then writes the log
/// itself ([`LOG_FILE_ENV`]).
#[cfg(windows)]
struct Hub {
    log: PathBuf,
}

#[cfg(windows)]
impl Hub {
    /// `main` writes a fatal error to the log as its last line.
    fn stopped(&mut self) -> Result<bool> {
        let text = std::fs::read_to_string(&self.log).unwrap_or_default();
        Ok(text.lines().any(|l| l.starts_with("error: ")))
    }

    fn give_up(&mut self) {}
}

#[cfg(windows)]
fn spawn_hub(exe: &Path, paths: &Paths, _err: std::fs::File, log: &Path) -> Result<Hub> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const SCRIPT: &str = "$ErrorActionPreference = 'Stop'; \
        Start-Process -FilePath $env:NINEHUB_BACKGROUND_EXE -ArgumentList 'serve' -WindowStyle Hidden";
    let mut cmd = hub_command(Path::new("powershell.exe"), paths)?;
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("NINEHUB_BACKGROUND_EXE", exe)
        .env(LOG_FILE_ENV, log)
        .creation_flags(CREATE_NO_WINDOW);
    let status = cmd
        .status()
        .context("cannot start the hub (PowerShell is needed)")?;
    if !status.success() {
        bail!("cannot start the hub in the background; run `9hub serve` instead");
    }
    Ok(Hub { log: log.into() })
}

/// Whether a browser on this machine would be visible to the user.
fn has_display() -> bool {
    let set = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
    if cfg!(any(target_os = "macos", windows)) {
        !set("SSH_CONNECTION")
    } else {
        set("DISPLAY") || set("WAYLAND_DISPLAY") || set("WSL_DISTRO_NAME")
    }
}

fn open_browser(url: &str) -> bool {
    let candidates: Vec<(&str, Vec<OsString>)> = if cfg!(target_os = "macos") {
        vec![("open", vec![url.into()])]
    } else if cfg!(windows) {
        // Not `cmd /c start`: that would interpret `&` and quotes in the URL.
        vec![(
            "rundll32.exe",
            vec!["url.dll,FileProtocolHandler".into(), url.into()],
        )]
    } else {
        vec![
            ("wslview", vec![url.into()]),
            ("xdg-open", vec![url.into()]),
        ]
    };
    candidates.into_iter().any(|(bin, args)| {
        Command::new(bin)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok()
    })
}
