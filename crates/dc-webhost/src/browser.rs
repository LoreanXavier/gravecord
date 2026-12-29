//! The captcha in the system browser, for when no web view can show it here (no WebView2 Runtime, or one that fails).
//!
//! A one-time page on the loopback address renders hCaptcha's own widget for the challenge, with the same sitekey,
//! `rqdata` and `host=` as the page in the web view ([`crate::captcha_page`]), and posts what the widget reports back
//! to the path it came from. Nothing here solves anything: the token comes from a person completing the widget.
//!
//! The listener is bound to 127.0.0.1 only, on a port the system picks, and answers only one unguessable path. It
//! refuses requests addressed to any other host (a page elsewhere that resolves its own name to 127.0.0.1 cannot reach
//! it) and posts from any other origin, stops after the first token, after [`WAIT`], or when the [`BrowserCaptcha`] is
//! dropped, whichever comes first.

use crate::{CAPTCHA_HOST, CaptchaEvent, js_string};
use serde_json::Value;
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

/// How long the page waits for a person to solve it.
pub const WAIT: Duration = Duration::from_secs(10 * 60);
/// The most one request may carry: a solution is a few KiB.
const MOST: usize = 64 * 1024;
/// How long one connection may take to send its request.
const READ_TIMEOUT: Duration = Duration::from_secs(5);
/// How often the listener looks for a new connection and for a stop.
const TICK: Duration = Duration::from_millis(50);

/// The page: the widget, and a line that says what to do and what happened. `__NONCE__` lets only the page's own
/// scripts run beside hCaptcha's.
const PAGE: &str = r#"<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>Wait! Are you human?</title>
<style>
html{color-scheme:dark}
body{margin:0;min-height:100vh;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:16px;background:#1a1a1e;color:#dbdee1;font:16px/20px system-ui,sans-serif;text-align:center}
h1{margin:0;font-size:24px;line-height:30px}
p{margin:0;max-width:420px;padding:0 16px}
#c{min-height:78px}
</style>
<h1>Wait! Are you human?</h1>
<p id="note">Please confirm you&#x2019;re not a robot.</p>
<div id="c"></div>
<script nonce="__NONCE__">
const note=document.getElementById('note');
let done=false;
const report=m=>fetch(location.pathname,{method:'POST',headers:{'content-type':'text/plain'},body:JSON.stringify(m)});
window.captchaReady=function(){
try{
const rq=__RQDATA__;
const invisible=__INVISIBLE__;
let id=null;
const apply=()=>{if(id==null)return;if(rq)hcaptcha.setData(id,{rqdata:rq});if(invisible)hcaptcha.execute(id)};
id=hcaptcha.render('c',{sitekey:__SITEKEY__,theme:'dark',size:invisible?'invisible':'normal',
'close-callback':apply,
'chalexpired-callback':apply,
callback:async t=>{
if(done)return;
note.textContent='Sending it back…';
try{const a=await report({token:t,length:t.length});done=a.ok;note.textContent=a.ok?'Done. You can close this tab and go back to the app.':'The app is no longer waiting for this captcha. Start again in the app.';}
catch(e){note.textContent='The app is no longer waiting for this captcha. Start again in the app.';}
},
'expired-callback':()=>{apply();report({expired:true}).catch(()=>{})},
'error-callback':e=>{apply();report({error:String(e)}).catch(()=>{})}});
apply();
}catch(e){note.textContent='The captcha could not load. Reload this page to try again.';report({error:String(e)}).catch(()=>{})}
};
</script>
<script nonce="__NONCE__" src="https://js.hcaptcha.com/1/api.js?render=explicit&onload=captchaReady&recaptchacompat=off&host=__HOST__" async defer></script>
</html>
"#;

/// The `Content-Security-Policy` of the page: its own script by nonce, inline styles, hCaptcha's script, frames, styles
/// and requests, and requests back to this listener; nothing else.
fn policy(nonce: &str) -> String {
    let hcaptcha = "https://hcaptcha.com https://*.hcaptcha.com";
    format!(
        "default-src 'none'; script-src 'nonce-{nonce}' {hcaptcha}; frame-src {hcaptcha}; \
         style-src 'unsafe-inline' {hcaptcha}; connect-src 'self' {hcaptcha}; \
         img-src data: {hcaptcha}; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
    )
}

/// The page for one challenge, with `nonce` on its own scripts.
pub fn browser_page(sitekey: &str, rqdata: Option<&str>, invisible: bool, nonce: &str) -> String {
    PAGE.replace("__NONCE__", nonce)
        .replace("__INVISIBLE__", if invisible { "true" } else { "false" })
        .replace("__HOST__", CAPTCHA_HOST)
        .replace("__SITEKEY__", &js_string(sitekey))
        .replace("__RQDATA__", &rqdata.map_or("null".to_owned(), js_string))
}

/// 128 random bits as hex, from the thread's cryptographic generator.
fn secret() -> String {
    format!("{:032x}", rand::random::<u128>())
}

/// What the page posted, read as the web view's page reports: a token, an expiry or an error.
fn reported(body: &str) -> Option<CaptchaEvent> {
    let data: Value = serde_json::from_str(body).ok()?;
    if let Some(token) = data["token"].as_str() {
        tracing::debug!(
            "captcha page: token over the loopback: {} (the page counted {}, the body was {} bytes)",
            crate::token_print(token),
            data["length"],
            body.len()
        );
    }
    if let Some(token) = data["token"]
        .as_str()
        .filter(|token| !token.is_empty() && token.len() <= MOST)
    {
        return Some(CaptchaEvent::Solved(token.to_owned()));
    }
    if data["expired"].as_bool() == Some(true) {
        return Some(CaptchaEvent::Expired);
    }
    data.get("error").map(|_| CaptchaEvent::Failed)
}

/// One request: the method, the path, the headers (names lower case) and the body.
#[derive(Debug, PartialEq, Eq)]
struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Reads a whole request: its head, and as much body as `Content-Length` says, up to [`MOST`].
    fn read(stream: &mut impl Read) -> Option<Self> {
        let mut bytes = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let read = stream.read(&mut chunk).ok()?;
            if read == 0 {
                return None;
            }
            bytes.extend_from_slice(&chunk[..read]);
            if bytes.len() > MOST {
                return None;
            }
            let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") else {
                continue;
            };
            let head = std::str::from_utf8(&bytes[..end]).ok()?;
            let mut lines = head.split("\r\n");
            let mut first = lines.next()?.split(' ');
            let (method, path) = (first.next()?.to_owned(), first.next()?.to_owned());
            let headers: Vec<(String, String)> = lines
                .filter_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    Some((name.trim().to_ascii_lowercase(), value.trim().to_owned()))
                })
                .collect();
            let length = headers
                .iter()
                .find(|(name, _)| name == "content-length")
                .and_then(|(_, value)| value.parse::<usize>().ok())
                .unwrap_or(0);
            if length > MOST {
                return None;
            }
            let body = &bytes[end + 4..];
            if body.len() >= length {
                return Some(Self {
                    method,
                    path,
                    headers,
                    body: String::from_utf8_lossy(&body[..length]).into_owned(),
                });
            }
        }
    }
}

/// What the listener answers one request with, and what the request reported.
fn answer(
    request: &Request,
    address: SocketAddr,
    path: &str,
    page: &str,
    nonce: &str,
) -> (Response, Option<CaptchaEvent>) {
    let host = address.to_string();
    if request.header("host") != Some(host.as_str()) || request.path != path {
        return (Response::status("404 Not Found"), None);
    }
    match request.method.as_str() {
        "GET" => (
            Response {
                status: "200 OK",
                kind: "text/html; charset=utf-8",
                policy: Some(policy(nonce)),
                body: page.to_owned(),
            },
            None,
        ),
        "POST" => {
            let origin = format!("http://{host}");
            if request.header("origin") != Some(origin.as_str()) {
                return (Response::status("403 Forbidden"), None);
            }
            match reported(&request.body) {
                Some(event) => (Response::status("204 No Content"), Some(event)),
                None => (Response::status("400 Bad Request"), None),
            }
        }
        _ => (Response::status("405 Method Not Allowed"), None),
    }
}

struct Response {
    status: &'static str,
    kind: &'static str,
    policy: Option<String>,
    body: String,
}

impl Response {
    fn status(status: &'static str) -> Self {
        Self {
            status,
            kind: "text/plain; charset=utf-8",
            policy: None,
            body: String::new(),
        }
    }

    fn write(&self, stream: &mut impl Write) -> std::io::Result<()> {
        let mut head = format!(
            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
             X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n",
            self.status,
            self.kind,
            self.body.len()
        );
        if let Some(policy) = &self.policy {
            head.push_str(&format!("Content-Security-Policy: {policy}\r\n"));
        }
        head.push_str("\r\n");
        stream.write_all(head.as_bytes())?;
        stream.write_all(self.body.as_bytes())?;
        stream.flush()
    }
}

/// A captcha page served on the loopback address until it is solved. Open [`BrowserCaptcha::url`] in the system
/// browser; [`BrowserCaptcha::poll`] gives what the page reported. Dropping it stops the listener.
pub struct BrowserCaptcha {
    url: String,
    events: Receiver<CaptchaEvent>,
    stop: Arc<AtomicBool>,
}

impl BrowserCaptcha {
    /// Binds a listener on 127.0.0.1 at a port the system picks and starts serving the challenge's page.
    pub fn serve(sitekey: &str, rqdata: Option<&str>, invisible: bool) -> std::io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let path = format!("/captcha/{}", secret());
        let nonce = secret();
        let page = browser_page(sitekey, rqdata, invisible, &nonce);
        let (sender, events) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let url = format!("http://{address}{path}");
        std::thread::Builder::new()
            .name("dc-webhost-captcha".to_owned())
            .spawn({
                let stop = stop.clone();
                move || listen(listener, address, &path, &page, &nonce, &sender, &stop)
            })?;
        Ok(Self { url, events, stop })
    }

    /// The page's address: `http://127.0.0.1:<port>/captcha/<secret>`.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// What the page reported since the last call.
    pub fn poll(&self) -> Vec<CaptchaEvent> {
        self.events.try_iter().collect()
    }
}

impl Drop for BrowserCaptcha {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// A short-lived captcha popup window on Linux showing [`BrowserCaptcha::url`] without leaving
/// Electron running persistently or opening the user's main browser tab. Prefers an on-demand
/// system `electron` process (auto-falling back to ANGLE SwiftShader if the GPU process crashes),
/// then a Chromium `--app=` window, then WebKitGTK 4.1. Dropping it closes, reaps, and deletes the
/// ephemeral temp directory automatically.
pub struct PopupWindow {
    #[cfg(target_os = "linux")]
    child: Option<std::process::Child>,
    #[cfg(target_os = "linux")]
    temp_dir: Option<std::path::PathBuf>,
    #[cfg(target_os = "linux")]
    electron_url: Option<String>,
    #[cfg(target_os = "linux")]
    electron_sw_retried: bool,
}

#[cfg(target_os = "linux")]
const ELECTRON_GPU_RETRY_CODE: i32 = 42;

#[cfg(target_os = "linux")]
const ELECTRON_POPUP_MAIN_JS: &str = r#"const { app, BrowserWindow } = require('electron');

const url = process.argv.find((arg) => typeof arg === 'string' && arg.startsWith('http://127.0.0.1:'));
if (!url) {
  app.exit(1);
}

const useSw = process.env.GRAVECORD_CAPTCHA_SW === '1';
app.commandLine.appendSwitch('ozone-platform-hint', 'auto');
if (useSw) {
  app.commandLine.appendSwitch('use-gl', 'angle');
  app.commandLine.appendSwitch('use-angle', 'swiftshader');
  app.commandLine.appendSwitch('enable-unsafe-swiftshader');
}

if (!useSw) {
  app.on('child-process-gone', (_event, details) => {
    if (details && details.type === 'GPU') {
      app.exit(42);
    }
  });
}

app.on('window-all-closed', () => app.quit());
process.on('SIGTERM', () => app.quit());
process.stdin.resume();
process.stdin.on('end', () => app.quit());
process.stdin.on('error', () => app.quit());

app.whenReady().then(() => {
  const win = new BrowserWindow({
    width: 440,
    height: 620,
    title: 'Discord Verification',
    autoHideMenuBar: true,
    alwaysOnTop: true,
    resizable: true,
    backgroundColor: '#1e1f22',
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true,
      partition: 'in-memory',
    },
  });
  win.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
  win.webContents.on('will-navigate', (event, target) => {
    if (!target.startsWith('http://127.0.0.1:')) {
      event.preventDefault();
    }
  });
  win.loadURL(url).catch((err) => {
    if (err && err.code === 'ERR_ABORTED') return;
    console.error('loadURL failed:', err && err.message ? err.message : err);
    app.exit(1);
  });
});
"#;

#[cfg(target_os = "linux")]
const WEBKIT_POPUP_SCRIPT: &str = r#"import signal, sys
try:
    import gi
    gi.require_version("Gtk", "3.0")
    gi.require_version("Gdk", "3.0")
    gi.require_version("WebKit2", "4.1")
    from gi.repository import Gdk, Gtk, WebKit2
except Exception:
    sys.exit(1)

url = sys.argv[1] if len(sys.argv) > 1 else ""
if not url.startswith("http://127.0.0.1:"):
    sys.exit(1)

settings = Gtk.Settings.get_default()
if settings is not None:
    settings.set_property("gtk-application-prefer-dark-theme", True)

win = Gtk.Window(title="Discord Verification")
win.set_default_size(440, 620)
win.set_position(Gtk.WindowPosition.CENTER)
win.set_keep_above(True)
win.set_resizable(True)

header = Gtk.HeaderBar()
header.set_show_close_button(True)
header.set_title("Discord Verification")
win.set_titlebar(header)

bg = Gdk.RGBA(0.118, 0.122, 0.133, 1.0)
ctx = WebKit2.WebContext.new_ephemeral()
try:
    ctx.get_cookie_manager().set_accept_policy(WebKit2.CookieAcceptPolicy.ALWAYS)
except Exception:
    pass
view = WebKit2.WebView.new_with_context(ctx)
view.set_background_color(bg)
view.load_uri(url)

win.add(view)
win.connect("destroy", Gtk.main_quit)
signal.signal(signal.SIGTERM, lambda *_: Gtk.main_quit())
win.show_all()
Gtk.main()
"#;

#[cfg(target_os = "linux")]
fn create_popup_temp_dir() -> Option<std::path::PathBuf> {
    use std::os::unix::fs::DirBuilderExt;
    let dir = std::env::temp_dir().join(format!(
        "gravecord-captcha-{}-{:016x}",
        std::process::id(),
        rand::random::<u64>()
    ));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&dir)
        .ok()?;
    Some(dir)
}

#[cfg(target_os = "linux")]
fn spawn_electron_popup(
    dir: &std::path::Path,
    url: &str,
    use_sw: bool,
) -> Option<std::process::Child> {
    let stderr = std::fs::File::create(dir.join("electron.log"))
        .map(std::process::Stdio::from)
        .unwrap_or_else(|_| std::process::Stdio::null());
    let mut cmd = std::process::Command::new("electron");
    cmd.arg(dir)
        .arg(format!("--user-data-dir={}", dir.join("profile").display()))
        .arg(url)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(stderr);
    if use_sw {
        cmd.env("GRAVECORD_CAPTCHA_SW", "1");
    } else {
        cmd.env_remove("GRAVECORD_CAPTCHA_SW");
    }
    cmd.spawn().ok()
}

#[cfg(target_os = "linux")]
fn open_electron_popup(url: &str) -> Option<PopupWindow> {
    let dir = create_popup_temp_dir()?;
    if std::fs::write(
        dir.join("package.json"),
        r#"{"name":"gravecord-captcha","main":"main.js"}"#,
    )
    .is_err()
        || std::fs::write(dir.join("main.js"), ELECTRON_POPUP_MAIN_JS).is_err()
    {
        let _ = std::fs::remove_dir_all(&dir);
        return None;
    }
    // Default to ANGLE SwiftShader on Linux so Electron 44 GPU process crashes (SIGILL/SIGSEGV)
    // do not race with page load and force a fallback to the external browser.
    let start_sw = std::env::var_os("GRAVECORD_CAPTCHA_HW_GPU").is_none();
    let Some(child) = spawn_electron_popup(&dir, url, start_sw) else {
        let _ = std::fs::remove_dir_all(&dir);
        return None;
    };
    Some(PopupWindow {
        child: Some(child),
        temp_dir: Some(dir),
        electron_url: Some(url.to_owned()),
        electron_sw_retried: start_sw,
    })
}

#[cfg(target_os = "linux")]
fn open_chromium_app_popup(url: &str) -> Option<PopupWindow> {
    let dir = create_popup_temp_dir()?;
    for bin in ["chromium", "google-chrome", "brave-browser", "brave"] {
        let mut cmd = std::process::Command::new(bin);
        cmd.arg(format!("--app={url}"))
            .arg("--window-size=440,620")
            .arg(format!("--user-data-dir={}", dir.join("profile").display()))
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--disable-sync")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        if let Ok(child) = cmd.spawn() {
            return Some(PopupWindow {
                child: Some(child),
                temp_dir: Some(dir),
                electron_url: None,
                electron_sw_retried: false,
            });
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    None
}

#[cfg(target_os = "linux")]
fn open_webkit_popup(url: &str) -> Option<PopupWindow> {
    let mut cmd = std::process::Command::new("python3");
    cmd.arg("-c")
        .arg(WEBKIT_POPUP_SCRIPT)
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // WebKitGTK 2.42+ DMA-BUF renderer commonly leaves hCaptcha challenge canvases blank on Wayland.
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        cmd.env("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    let child = cmd.spawn().ok()?;
    Some(PopupWindow {
        child: Some(child),
        temp_dir: None,
        electron_url: None,
        electron_sw_retried: false,
    })
}

impl PopupWindow {
    /// Launches an ephemeral popup window for a loopback `BrowserCaptcha` URL on Linux.
    /// Returns `None` on non-Linux platforms or if no popup runtime can be spawned.
    pub fn open(url: &str) -> Option<Self> {
        #[cfg(target_os = "linux")]
        {
            if !url.starts_with("http://127.0.0.1:") {
                return None;
            }
            open_electron_popup(url)
                .or_else(|| open_chromium_app_popup(url))
                .or_else(|| open_webkit_popup(url))
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = url;
            None
        }
    }

    /// Returns `true` once if the popup exited unexpectedly (e.g. runtime missing or crashed),
    /// signalling the caller to fall back to the system browser. If Electron's hardware GPU
    /// process crashed (`ELECTRON_GPU_RETRY_CODE`), transparently relaunches once with ANGLE
    /// SwiftShader and returns `false`.
    pub fn check_failed(&mut self) -> bool {
        #[cfg(target_os = "linux")]
        {
            let Some(child) = self.child.as_mut() else {
                return false;
            };
            match child.try_wait() {
                Ok(Some(status)) => {
                    if status.code() == Some(ELECTRON_GPU_RETRY_CODE)
                        && !self.electron_sw_retried
                        && let (Some(dir), Some(url)) =
                            (self.temp_dir.as_deref(), self.electron_url.as_deref())
                    {
                        self.electron_sw_retried = true;
                        tracing::info!(
                            "dc_webhost: Electron GPU process crashed; retrying captcha popup with ANGLE SwiftShader"
                        );
                        if let Some(retry) = spawn_electron_popup(dir, url, true) {
                            self.child = Some(retry);
                            return false;
                        }
                    }
                    self.child = None;
                    if !status.success() {
                        let log_tail = self
                            .temp_dir
                            .as_deref()
                            .and_then(|d| std::fs::read_to_string(d.join("electron.log")).ok())
                            .map(|s| {
                                s.lines()
                                    .rev()
                                    .take(6)
                                    .collect::<Vec<_>>()
                                    .into_iter()
                                    .rev()
                                    .collect::<Vec<_>>()
                                    .join(" | ")
                            })
                            .unwrap_or_default();
                        tracing::warn!(
                            "dc_webhost: captcha popup exited with status {status:?}: {log_tail}"
                        );
                    }
                    !status.success()
                }
                Ok(None) => false,
                Err(_) => {
                    self.child = None;
                    true
                }
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            false
        }
    }
}

impl Drop for PopupWindow {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        {
            if let Some(mut child) = self.child.take() {
                drop(child.stdin.take());
                let deadline = Instant::now() + Duration::from_millis(750);
                let mut exited = false;
                while Instant::now() < deadline {
                    if matches!(child.try_wait(), Ok(Some(_)) | Err(_)) {
                        exited = true;
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(25));
                }
                if !exited {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
            if let Some(dir) = self.temp_dir.take() {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }
}

/// Serves until a token arrives, [`WAIT`] passes or `stop` is set. The listener closes when this returns.
fn listen(
    listener: TcpListener,
    address: SocketAddr,
    path: &str,
    page: &str,
    nonce: &str,
    sender: &Sender<CaptchaEvent>,
    stop: &AtomicBool,
) {
    let started = Instant::now();
    while !stop.load(Ordering::Relaxed) && started.elapsed() < WAIT {
        let mut stream: TcpStream = match listener.accept() {
            Ok((stream, peer)) if peer.ip().is_loopback() => stream,
            Ok(_) => continue,
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(TICK);
                continue;
            }
            Err(_) => {
                std::thread::sleep(TICK);
                continue;
            }
        };
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
        let _ = stream.set_write_timeout(Some(READ_TIMEOUT));
        let Some(request) = Request::read(&mut stream) else {
            continue;
        };
        let (response, event) = answer(&request, address, path, page, nonce);
        let _ = response.write(&mut stream);
        let _ = stream.shutdown(std::net::Shutdown::Both);
        if let Some(event) = event {
            let solved = matches!(event, CaptchaEvent::Solved(_));
            if sender.send(event).is_err() || solved {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exchange(
        url: &str,
        method: &str,
        host: Option<&str>,
        origin: Option<&str>,
        body: &str,
    ) -> String {
        let rest = url.strip_prefix("http://").expect("http url");
        let (authority, path) = rest.split_at(rest.find('/').expect("path"));
        let mut stream = TcpStream::connect(authority).expect("connect");
        let mut request = format!(
            "{method} {path} HTTP/1.1\r\nHost: {}\r\nContent-Length: {}\r\n",
            host.unwrap_or(authority),
            body.len()
        );
        if let Some(origin) = origin {
            request.push_str(&format!("Origin: {origin}\r\n"));
        }
        request.push_str("\r\n");
        request.push_str(body);
        stream.write_all(request.as_bytes()).expect("send");
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        answer
    }

    fn wait_for(captcha: &BrowserCaptcha) -> Vec<CaptchaEvent> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            let events = captcha.poll();
            if !events.is_empty() {
                return events;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        Vec::new()
    }

    #[test]
    fn the_page_carries_the_challenge_as_strings_under_a_policy() {
        let page = browser_page("test-key", Some("rq</script>"), false, "abc");
        assert!(page.contains("sitekey:\"test-key\""));
        assert!(page.contains(r#"const rq="rq<\/script>";"#));
        assert!(page.contains("host=discord.com"));
        assert!(page.contains("nonce=\"abc\""));
        assert!(!page.contains("__"));
        assert!(browser_page("k", None, false, "n").contains("const rq=null;"));
        assert!(policy("abc").contains("script-src 'nonce-abc' https://hcaptcha.com"));
    }

    #[test]
    fn serves_the_page_on_loopback_and_takes_one_token() {
        let captcha =
            BrowserCaptcha::serve("10000000-ffff-ffff-ffff-000000000001", Some("rq"), false)
                .expect("serve");
        let url = captcha.url().to_owned();
        assert!(url.starts_with("http://127.0.0.1:"), "{url}");
        let secret = url.rsplit('/').next().expect("secret");
        assert_eq!(secret.len(), 32);

        let page = exchange(&url, "GET", None, None, "");
        assert!(page.starts_with("HTTP/1.1 200 OK"), "{page}");
        assert!(page.contains("Content-Security-Policy: default-src 'none'"));
        assert!(page.contains("hcaptcha.render"));

        let origin = format!(
            "http://{}",
            url.strip_prefix("http://")
                .unwrap()
                .split('/')
                .next()
                .unwrap()
        );
        // A guessed path, another host name and another origin are all refused, and report nothing.
        let elsewhere = url.rsplit_once('/').unwrap().0.to_owned() + "/guess";
        assert!(exchange(&elsewhere, "GET", None, None, "").starts_with("HTTP/1.1 404"));
        assert!(
            exchange(&url, "GET", Some("evil.example:80"), None, "").starts_with("HTTP/1.1 404")
        );
        assert!(
            exchange(
                &url,
                "POST",
                None,
                Some("https://evil.example"),
                r#"{"token":"FAKE"}"#
            )
            .starts_with("HTTP/1.1 403")
        );
        assert!(
            exchange(&url, "POST", None, None, r#"{"token":"FAKE"}"#).starts_with("HTTP/1.1 403")
        );
        assert!(captcha.poll().is_empty());

        assert!(
            exchange(
                &url,
                "POST",
                Some(&origin[7..]),
                Some(&origin),
                r#"{"expired":true}"#
            )
            .starts_with("HTTP/1.1 204")
        );
        assert_eq!(wait_for(&captcha), vec![CaptchaEvent::Expired]);
        assert!(
            exchange(
                &url,
                "POST",
                None,
                Some(&origin),
                r#"{"token":"FAKE-TEST-TOKEN"}"#
            )
            .starts_with("HTTP/1.1 204")
        );
        assert_eq!(
            wait_for(&captcha),
            vec![CaptchaEvent::Solved("FAKE-TEST-TOKEN".to_owned())]
        );

        // Solved once: the listener is gone.
        let start = Instant::now();
        let authority = url
            .strip_prefix("http://")
            .unwrap()
            .split('/')
            .next()
            .unwrap()
            .to_owned();
        while TcpStream::connect(&authority).is_ok() {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "the listener stayed open"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn dropping_it_closes_the_listener() {
        let captcha = BrowserCaptcha::serve("k", None, false).expect("serve");
        let authority = captcha
            .url()
            .strip_prefix("http://")
            .unwrap()
            .split('/')
            .next()
            .unwrap()
            .to_owned();
        drop(captcha);
        let start = Instant::now();
        while TcpStream::connect(&authority).is_ok() {
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "the listener stayed open"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn reports_read_like_the_web_view_page() {
        assert_eq!(
            reported(r#"{"token":"t"}"#),
            Some(CaptchaEvent::Solved("t".to_owned()))
        );
        assert_eq!(reported(r#"{"token":""}"#), None);
        assert_eq!(reported(r#"{"expired":true}"#), Some(CaptchaEvent::Expired));
        assert_eq!(reported(r#"{"error":"x"}"#), Some(CaptchaEvent::Failed));
        assert_eq!(reported("not json"), None);
    }

    #[test]
    fn a_request_is_read_whole_and_bounded() {
        let raw = b"POST /p HTTP/1.1\r\nHost: h\r\nContent-Length: 4\r\n\r\nbody";
        let request = Request::read(&mut &raw[..]).expect("request");
        assert_eq!(request.method, "POST");
        assert_eq!(request.path, "/p");
        assert_eq!(request.header("host"), Some("h"));
        assert_eq!(request.body, "body");
        let huge = format!("POST /p HTTP/1.1\r\nContent-Length: {}\r\n\r\n", MOST + 1);
        assert_eq!(Request::read(&mut huge.as_bytes()), None);
    }
}
