//! Export to Google Drive (the plan's 3.14; step S5.16): one recording, at one press, into
//! the user's own Drive, and a link to it on the clipboard.
//!
//! **What leaves the machine:** that one file, at that one press. No other call, no
//! measuring, no update check.
//!
//! **The sign-in** is Google's own flow for a program on a desktop: the system's browser,
//! the answer coming back to an address on this machine, with PKCE. It happens once; what
//! Google hands back for later is kept by Windows for this user (`secret.rs`), never in the
//! settings file and never in a log. Recon asks for one permission, `drive.file`: it sees
//! only the files it made itself.
//!
//! **The id first.** Drive hands out a file's id ahead of the upload. The file is made
//! empty under that id, the link's permission is added, the link goes onto the clipboard,
//! and only then are the bytes sent into it. A retry under the same id never makes a second
//! file.
//!
//! **The upload** is Drive's resumable one: an address for this upload, then the file in
//! pieces that are multiples of 256 KB. The address is written down beside the store, so
//! an upload cut by the network or by Quit carries on from where Drive says it stands.
//!
//! The registration (C25) is the user's own: its id and its key are read from the settings
//! file, where the user puts them, and are never in the repository.

use std::io::{Read, Seek, SeekFrom, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::net::{self, Reply};
use super::recorded::Recorded;
use super::secret::{self, percent, unpercent};

/// The one permission asked for.
pub const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
/// The folder Recon makes once in the user's Drive.
const FOLDER: &str = "Recon";
const FOLDER_KIND: &str = "application/vnd.google-apps.folder";
/// A piece of the upload: a multiple of 256 KB, as Drive asks of every piece but the last.
const UNIT: u64 = 256 * 1024;
/// Two megabytes: small enough for a slow line to send inside the time it is given.
static PIECE: AtomicU64 = AtomicU64::new(8 * UNIT);
/// How long the browser is waited for.
const SIGN_IN_WAIT: Duration = Duration::from_secs(300);
/// How often a piece that did not arrive is tried again, and how long is waited between.
const TRIES: u32 = 5;
static PAUSE_MS: AtomicU64 = AtomicU64::new(2000);

/// Where Google is. The checks point these at a stand-in on this machine.
#[derive(Clone, Debug)]
pub struct Endpoints {
    pub auth: String,
    pub token: String,
    pub revoke: String,
    pub api: String,
}

impl Endpoints {
    fn google() -> Endpoints {
        Endpoints {
            auth: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token: "https://oauth2.googleapis.com/token".into(),
            revoke: "https://oauth2.googleapis.com/revoke".into(),
            api: "https://www.googleapis.com".into(),
        }
    }
}

static ENDPOINTS: Mutex<Option<Endpoints>> = Mutex::new(None);
/// What opens an address in the system's browser. The checks play the browser themselves.
static BROWSER: Mutex<Option<fn(&str)>> = Mutex::new(None);

/// The checks' own Google, on this machine, with pieces and pauses as small as they say.
#[cfg(feature = "stage0-checks")]
pub fn stand_in(
    endpoints: Option<Endpoints>,
    browser: Option<fn(&str)>,
    piece: u64,
    pause_ms: u64,
) {
    net::allow_stand_in(endpoints.is_some());
    if let Ok(mut slot) = ENDPOINTS.lock() {
        *slot = endpoints;
    }
    if let Ok(mut slot) = BROWSER.lock() {
        *slot = browser;
    }
    PIECE.store((piece / UNIT).max(1) * UNIT, Ordering::SeqCst);
    PAUSE_MS.store(pause_ms, Ordering::SeqCst);
    if let Ok(mut access) = ACCESS.lock() {
        *access = None;
    }
}

fn endpoints() -> Endpoints {
    ENDPOINTS
        .lock()
        .ok()
        .and_then(|slot| slot.clone())
        .unwrap_or_else(Endpoints::google)
}

fn open_browser(url: &str) {
    if let Some(browser) = BROWSER.lock().ok().and_then(|slot| *slot) {
        browser(url);
        return;
    }
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let url = HSTRING::from(url);
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(url.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Beside the documents, under Recon's own folder.
fn beside(name: &str) -> Result<PathBuf, String> {
    Ok(crate::store::root()?
        .parent()
        .ok_or("the store has no folder above it")?
        .join(name))
}

fn token_file() -> Result<PathBuf, String> {
    beside("drive.token")
}

fn pending_file() -> Result<PathBuf, String> {
    beside("drive-upload.json")
}

/// The words for a Recon that has no registration yet.
pub const NOT_REGISTERED: &str = "Recon is not registered with Google yet. The registration's id and key go into Recon's settings file, by the steps in the plan.";

fn client() -> Result<(String, String), String> {
    crate::config::drive_client().ok_or_else(|| NOT_REGISTERED.to_string())
}

/// A form's body, as a sign-in sends it.
fn form(pairs: &[(&str, &str)]) -> Vec<u8> {
    pairs
        .iter()
        .map(|(name, value)| format!("{name}={}", percent(value)))
        .collect::<Vec<_>>()
        .join("&")
        .into_bytes()
}

const FORM: (&str, &str) = ("Content-Type", "application/x-www-form-urlencoded");

fn post_form(url: &str, pairs: &[(&str, &str)]) -> Result<Reply, String> {
    net::send("POST", url, &[(FORM.0, FORM.1.to_string())], &form(pairs))
}

/// What Google handed out to call Drive with, and until when it holds.
struct Access {
    token: String,
    until: Instant,
}

static ACCESS: Mutex<Option<Access>> = Mutex::new(None);

fn remember_access(reply: &Reply) -> Result<String, String> {
    let json = reply.json();
    let token = json
        .get("access_token")
        .and_then(|value| value.as_str())
        .ok_or("Google's answer holds no token")?
        .to_string();
    let seconds = json
        .get("expires_in")
        .and_then(|value| value.as_u64())
        .unwrap_or(3600);
    if let Ok(mut access) = ACCESS.lock() {
        *access = Some(Access {
            token: token.clone(),
            // Let go a minute early, so a call never leaves with a token about to end.
            until: Instant::now() + Duration::from_secs(seconds.saturating_sub(60)),
        });
    }
    Ok(token)
}

/// Whether a sign-in is kept for this user.
pub fn signed_in() -> bool {
    token_file()
        .ok()
        .and_then(|file| secret::kept(&file))
        .is_some()
}

/// The page the browser shows once the answer has come back to Recon.
fn closing_page(words: &str) -> String {
    let body = format!(
        "<!doctype html><meta charset=\"utf-8\"><title>Recon</title><body style=\"font: 16px system-ui; margin: 3em\"><p>{words}</p>"
    );
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// The query of the first line of what the browser sent, as names and values.
fn query_of(request: &str) -> Vec<(String, String)> {
    request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|target| target.split_once('?'))
        .map(|(_, query)| {
            query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .map(|(name, value)| (unpercent(name), unpercent(value)))
                .collect()
        })
        .unwrap_or_default()
}

/// The sign-in, once: the browser on Google's own page, the answer back on this machine,
/// and what Google hands out for later kept by Windows. Gives the token to call Drive with.
fn sign_in() -> Result<String, String> {
    let (id, key) = client()?;
    let at = endpoints();
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|err| format!("no address on this machine for Google's answer: {err}"))?;
    let port = listener.local_addr().map_err(|err| err.to_string())?.port();
    let redirect = format!("http://127.0.0.1:{port}");
    let verifier = secret::base64url(&secret::random(32)?);
    let challenge = secret::base64url(&secret::sha256(verifier.as_bytes())?);
    let state = secret::base64url(&secret::random(16)?);
    open_browser(&format!(
        "{}?client_id={}&redirect_uri={}&response_type=code&scope={}&code_challenge={}&code_challenge_method=S256&state={}",
        at.auth,
        percent(&id),
        percent(&redirect),
        percent(SCOPE),
        challenge,
        state
    ));
    crate::log("drive: the browser was opened on Google's sign-in, and its answer is waited for");

    listener
        .set_nonblocking(true)
        .map_err(|err| err.to_string())?;
    let since = Instant::now();
    let code = loop {
        if since.elapsed() > SIGN_IN_WAIT {
            return Err("The sign-in at Google was not finished in five minutes.".to_string());
        }
        let Ok((mut stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(50));
            continue;
        };
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buffer = [0u8; 8192];
        let read = stream.read(&mut buffer).unwrap_or(0);
        let query = query_of(&String::from_utf8_lossy(&buffer[..read]));
        let value = |name: &str| {
            query
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        // Only the answer to this sign-in counts: anything else the browser asks for, an
        // icon, or an answer with another state, is told so and passed over.
        if value("state").as_deref() != Some(state.as_str()) {
            let _ = stream.write_all(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            continue;
        }
        if let Some(code) = value("code") {
            let _ = stream.write_all(
                closing_page("Recon is signed in to Google Drive. You can close this tab.")
                    .as_bytes(),
            );
            break code;
        }
        let _ = stream
            .write_all(closing_page("Recon was not signed in. You can close this tab.").as_bytes());
        return Err("The sign-in was refused at Google.".to_string());
    };

    let reply = post_form(
        &at.token,
        &[
            ("client_id", &id),
            ("client_secret", &key),
            ("code", &code),
            ("code_verifier", &verifier),
            ("grant_type", "authorization_code"),
            ("redirect_uri", &redirect),
        ],
    )?;
    if reply.status != 200 {
        return Err(format!(
            "Google did not finish the sign-in: {}",
            reply.said()
        ));
    }
    let refresh = reply
        .json()
        .get("refresh_token")
        .and_then(|value| value.as_str())
        .ok_or("Google's answer holds nothing to sign in with later")?
        .to_string();
    secret::keep(&token_file()?, refresh.as_bytes())?;
    crate::log("drive: signed in, and the sign-in is kept by Windows for this user");
    remember_access(&reply)
}

/// The token to call Drive with: the one in hand, or a new one for the kept sign-in, or a
/// sign-in. Says, through `asking`, when the browser is about to open.
fn access(asking: &dyn Fn()) -> Result<String, String> {
    if let Some(token) = kept_access()? {
        return Ok(token);
    }
    asking();
    sign_in()
}

/// The same with no sign-in: none where nothing is kept, or what is kept no longer holds.
/// For what nobody pressed anything for.
fn kept_access() -> Result<Option<String>, String> {
    if let Ok(access) = ACCESS.lock() {
        if let Some(access) = access
            .as_ref()
            .filter(|access| access.until > Instant::now())
        {
            return Ok(Some(access.token.clone()));
        }
    }
    let file = token_file()?;
    if let Some(refresh) = secret::kept(&file) {
        let (id, key) = client()?;
        let reply = post_form(
            &endpoints().token,
            &[
                ("client_id", &id),
                ("client_secret", &key),
                ("grant_type", "refresh_token"),
                ("refresh_token", &String::from_utf8_lossy(&refresh)),
            ],
        )?;
        match reply.status {
            200 => return remember_access(&reply).map(Some),
            // The kept sign-in was taken back at Google, or ran out: asked for again.
            400 | 401 => {
                let _ = std::fs::remove_file(&file);
                crate::log(
                    "drive: the kept sign-in no longer holds at Google, so it is asked for again",
                );
            }
            _ => {
                return Err(format!(
                    "Google did not answer the sign-in: {}",
                    reply.said()
                ))
            }
        }
    }
    Ok(None)
}

/// Sign out: Google is told, and what Windows kept is removed. The next export asks again.
pub fn sign_out() -> Result<(), String> {
    let file = token_file()?;
    if let Some(refresh) = secret::kept(&file) {
        // Told first; a Google that cannot be reached does not keep the sign-in here.
        let told = post_form(
            &endpoints().revoke,
            &[("token", &String::from_utf8_lossy(&refresh))],
        );
        crate::log(&format!(
            "drive: signed out; Google {}",
            match told {
                Ok(reply) if reply.status == 200 => "was told".to_string(),
                Ok(reply) => format!("answered {}", reply.status),
                Err(_) => "could not be reached".to_string(),
            }
        ));
    }
    if let Ok(mut access) = ACCESS.lock() {
        *access = None;
    }
    match std::fs::remove_file(&file) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!("the kept sign-in could not be removed: {err}")),
    }
}

const JSON: (&str, &str) = ("Content-Type", "application/json; charset=UTF-8");

fn bearer(token: &str) -> (&'static str, String) {
    ("Authorization", format!("Bearer {token}"))
}

fn api(
    method: &str,
    token: &str,
    path: &str,
    body: Option<&serde_json::Value>,
) -> Result<Reply, String> {
    let mut headers = vec![bearer(token)];
    let bytes = match body {
        Some(body) => {
            headers.push((JSON.0, JSON.1.to_string()));
            body.to_string().into_bytes()
        }
        None => Vec::new(),
    };
    net::send(
        method,
        &format!("{}{path}", endpoints().api),
        &headers,
        &bytes,
    )
}

/// Why Drive refused, in words a person reads.
fn refused(what: &str, reply: &Reply) -> String {
    let reason = reply
        .json()
        .pointer("/error/errors/0/reason")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string();
    match (reply.status, reason.as_str()) {
        (403, "storageQuotaExceeded") => "Your Google Drive is full.".to_string(),
        (401, _) => {
            "Google no longer accepts Recon's sign-in. Export again to sign in.".to_string()
        }
        _ => format!("{what}: {}", reply.said()),
    }
}

/// The folder Recon keeps its exports in: the one it made before, or a new one.
fn folder(token: &str) -> Result<String, String> {
    let query = format!("name = '{FOLDER}' and mimeType = '{FOLDER_KIND}' and trashed = false");
    let found = api(
        "GET",
        token,
        &format!(
            "/drive/v3/files?q={}&spaces=drive&fields={}",
            percent(&query),
            percent("files(id)")
        ),
        None,
    )?;
    if found.status != 200 {
        return Err(refused("Drive did not list Recon's folder", &found));
    }
    if let Some(id) = found
        .json()
        .pointer("/files/0/id")
        .and_then(|value| value.as_str())
    {
        return Ok(id.to_string());
    }
    let made = api(
        "POST",
        token,
        "/drive/v3/files?fields=id",
        Some(&serde_json::json!({ "name": FOLDER, "mimeType": FOLDER_KIND })),
    )?;
    made.json()
        .get("id")
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .filter(|_| made.status == 200)
        .ok_or_else(|| refused("Drive did not make Recon's folder", &made))
}

/// An upload on its way, written down so that it carries on after a cut or a Quit.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Pending {
    recording: u64,
    file: PathBuf,
    total: u64,
    name: String,
    /// The file's id in Drive, and the address of this upload.
    drive_id: String,
    session: String,
    link: String,
    shared: bool,
}

/// Written as the sign-in is, for this user only: whoever holds an upload's address can
/// send bytes into that file for a week.
fn write_pending(pending: &Pending) -> Result<(), String> {
    let text = serde_json::to_vec(pending).map_err(|err| err.to_string())?;
    secret::keep(&pending_file()?, &text)
}

fn read_pending() -> Option<Pending> {
    serde_json::from_slice(&secret::kept(&pending_file().ok()?)?).ok()
}

/// Whether an upload that was left can still be carried on: Drive still knows its address,
/// and the recording is still there to read.
fn still_open(pending: &Pending) -> Result<bool, String> {
    if !pending.file.is_file() {
        return Ok(false);
    }
    let asked = net::send(
        "PUT",
        &pending.session,
        &[("Content-Range", format!("bytes */{}", pending.total))],
        &[],
    )?;
    Ok(!matches!(asked.status, 400 | 404 | 410))
}

/// An upload that cannot be carried on is let go: nothing is written down of it any more,
/// and what it left in Drive, a file with part of a recording behind an open link, is
/// taken away where the kept sign-in still allows.
fn abandon(pending: &Pending) {
    clear_pending();
    let removed = kept_access().ok().flatten().is_some_and(|token| {
        api(
            "DELETE",
            &token,
            &format!("/drive/v3/files/{}", pending.drive_id),
            None,
        )
        .is_ok_and(|reply| matches!(reply.status, 200 | 204 | 404))
    });
    crate::log(&format!(
        "drive: an upload that could not be carried on was let go; its part in Drive was {}",
        if removed { "removed" } else { "NOT removed" }
    ));
}

/// The file an upload that is on its way reads from, for the outbox's sweep: a trimmed
/// recording's cut stands there until it is sent (S5.13).
pub fn uploading() -> Option<PathBuf> {
    read_pending().map(|pending| pending.file)
}

fn clear_pending() {
    if let Ok(file) = pending_file() {
        let _ = std::fs::remove_file(file);
    }
}

/// The link a person opens.
fn link_of(id: &str) -> String {
    format!("https://drive.google.com/file/d/{id}/view?usp=sharing")
}

/// What an export says as it goes.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum Step {
    /// The browser is about to open on Google's sign-in.
    SigningIn,
    /// The link is on the clipboard; `shared` says whether anyone with it can watch.
    Linked {
        link: String,
        shared: bool,
    },
    Uploading {
        sent: u64,
        total: u64,
    },
}

/// An export that ended well.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Exported {
    pub link: String,
    /// Anyone with the link can watch. Not so where the account forbids such links.
    pub shared: bool,
    pub bytes: u64,
    pub name: String,
}

/// How far Drive says an upload stands, from its answer to a piece or to a question: the
/// next byte it wants, or the whole when it is done.
fn stands_at(reply: &Reply, total: u64) -> Result<u64, String> {
    match reply.status {
        200 | 201 => Ok(total),
        308 => Ok(reply
            .header("range")
            .and_then(|range| range.rsplit_once('-'))
            .and_then(|(_, last)| last.trim().parse::<u64>().ok())
            .map_or(0, |last| last + 1)),
        _ => Err(refused("Drive did not take the upload", reply)),
    }
}

/// One piece of the file, read and let go at once: the file is never held open, so the
/// recording can be deleted while it uploads, and the upload then says so.
fn piece(file: &Path, from: u64, length: u64) -> Result<Vec<u8>, String> {
    let gone = |err: std::io::Error| {
        format!("The recording could not be read, so the upload stopped: {err}")
    };
    let mut source = std::fs::File::open(file).map_err(gone)?;
    source.seek(SeekFrom::Start(from)).map_err(gone)?;
    let mut bytes = vec![0u8; length as usize];
    source.read_exact(&mut bytes).map_err(gone)?;
    Ok(bytes)
}

/// Sends what is left of an upload, a piece at a time, asking Drive where it stands after
/// every piece that did not arrive.
fn send_rest(pending: &Pending, tell: &dyn Fn(Step)) -> Result<(), String> {
    let total = pending.total;
    let range = |text: String| ("Content-Range", text);
    // Where it stands now: nothing for a new upload, more for one that carries on.
    let asked = net::send(
        "PUT",
        &pending.session,
        &[range(format!("bytes */{total}"))],
        &[],
    )?;
    let mut sent = stands_at(&asked, total)?;
    let mut failures = 0;
    while sent < total {
        tell(Step::Uploading { sent, total });
        let length = (total - sent).min(PIECE.load(Ordering::SeqCst));
        let bytes = piece(&pending.file, sent, length)?;
        let reply = net::send(
            "PUT",
            &pending.session,
            &[range(format!("bytes {sent}-{}/{total}", sent + length - 1))],
            &bytes,
        );
        match reply.and_then(|reply| stands_at(&reply, total)) {
            Ok(next) => {
                sent = next;
                failures = 0;
            }
            Err(err) => {
                failures += 1;
                if failures >= TRIES {
                    return Err(format!("The upload stopped and will carry on: {err}"));
                }
                std::thread::sleep(Duration::from_millis(
                    PAUSE_MS.load(Ordering::SeqCst) * u64::from(failures),
                ));
                // Whatever part of the piece arrived, Drive says where it stands.
                if let Ok(reply) = net::send(
                    "PUT",
                    &pending.session,
                    &[range(format!("bytes */{total}"))],
                    &[],
                ) {
                    if let Ok(next) = stands_at(&reply, total) {
                        sent = next;
                    }
                }
            }
        }
    }
    tell(Step::Uploading { sent: total, total });
    Ok(())
}

/// One export at a time.
static BUSY: AtomicBool = AtomicBool::new(false);

struct Busy;

impl Busy {
    fn take() -> Result<Busy, String> {
        if BUSY.swap(true, Ordering::SeqCst) {
            Err("An export is already on its way.".to_string())
        } else {
            Ok(Busy)
        }
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::SeqCst);
    }
}

pub fn busy() -> bool {
    BUSY.load(Ordering::SeqCst)
}

/// A recording into the user's Drive, with its link on the clipboard as soon as Drive has
/// given the file its id. `tell` hears each step.
pub fn export(recording: &Recorded, tell: &dyn Fn(Step)) -> Result<Exported, String> {
    let _busy = Busy::take()?;
    client()?;
    let total = std::fs::metadata(&recording.file)
        .map_err(|err| format!("The recording could not be read: {err}"))?
        .len();
    let name = super::outbox::name_of(recording);

    let token = access(&|| tell(Step::SigningIn))?;
    // An upload of this same file that was cut carries on under the id it has. One of
    // another recording, or one Drive no longer knows, is let go first.
    let carried = match read_pending() {
        Some(pending)
            if pending.recording == recording.id
                && pending.total == total
                && pending.file == recording.file
                && still_open(&pending)? =>
        {
            Some(pending)
        }
        Some(pending) => {
            abandon(&pending);
            None
        }
        None => None,
    };
    let pending = match carried {
        Some(pending) => {
            crate::clipboard::publish_text(&pending.link)?;
            pending
        }
        None => {
            let folder = folder(&token)?;
            let ids = api(
                "GET",
                &token,
                "/drive/v3/files/generateIds?count=1&space=drive",
                None,
            )?;
            let drive_id = ids
                .json()
                .pointer("/ids/0")
                .and_then(|value| value.as_str())
                .map(str::to_string)
                .filter(|_| ids.status == 200)
                .ok_or_else(|| refused("Drive gave the file no id", &ids))?;
            // Made empty under that id first; made already, by a try before this one, it is
            // the same file.
            let made = api(
                "POST",
                &token,
                "/drive/v3/files?fields=id",
                Some(&serde_json::json!({
                    "id": drive_id, "name": name, "parents": [folder], "mimeType": "video/mp4"
                })),
            )?;
            if made.status != 200 && made.status != 409 {
                return Err(refused("Drive did not make the file", &made));
            }
            // Anyone with the link can watch (C24), unless the account forbids such links.
            let share = api(
                "POST",
                &token,
                &format!("/drive/v3/files/{drive_id}/permissions"),
                Some(&serde_json::json!({ "role": "reader", "type": "anyone" })),
            )?;
            let shared = share.status == 200;
            if !shared {
                crate::log(&format!(
                    "drive: the link could not be opened to anyone with it: {}",
                    share.said()
                ));
            }
            let link = link_of(&drive_id);
            crate::clipboard::publish_text(&link)?;
            let begun = net::send(
                "PATCH",
                &format!(
                    "{}/upload/drive/v3/files/{drive_id}?uploadType=resumable",
                    endpoints().api
                ),
                &[
                    bearer(&token),
                    (JSON.0, JSON.1.to_string()),
                    ("X-Upload-Content-Type", "video/mp4".to_string()),
                    ("X-Upload-Content-Length", total.to_string()),
                ],
                b"{}",
            )?;
            let session = begun
                .header("location")
                .map(str::to_string)
                .filter(|_| begun.status == 200);
            let Some(session) = session else {
                // Nothing of it is left in Drive: the empty file goes, as well as it can.
                let _ = api(
                    "DELETE",
                    &token,
                    &format!("/drive/v3/files/{drive_id}"),
                    None,
                );
                return Err(refused("Drive did not open the upload", &begun));
            };
            let pending = Pending {
                recording: recording.id,
                file: recording.file.clone(),
                total,
                name: name.clone(),
                drive_id,
                session,
                link,
                shared,
            };
            write_pending(&pending)?;
            pending
        }
    };
    tell(Step::Linked {
        link: pending.link.clone(),
        shared: pending.shared,
    });
    send_rest(&pending, tell)?;
    clear_pending();
    crate::log(&format!(
        "drive: recording {} is in Drive, {total} bytes; its link {}",
        recording.id,
        if pending.shared {
            "opens for anyone who has it"
        } else {
            "opens only for people added in Drive"
        }
    ));
    Ok(Exported {
        link: pending.link,
        shared: pending.shared,
        bytes: total,
        name: pending.name,
    })
}

/// An upload that a cut or a Quit left on its way carries on: the same file, under the id
/// it has, from where Drive says it stands. None when nothing was left.
pub fn carry_on(tell: &dyn Fn(Step)) -> Option<Result<Exported, String>> {
    let pending = read_pending()?;
    let _busy = Busy::take().ok()?;
    // A sign-in is not asked for here: nobody pressed anything.
    if !signed_in() {
        return None;
    }
    match still_open(&pending) {
        Ok(true) => {}
        // No network now: it stays written down for the next start.
        Err(_) => return None,
        Ok(false) => {
            abandon(&pending);
            return Some(Err(format!(
                "The upload of {} could not be carried on. Export it again.",
                pending.name
            )));
        }
    }
    let result = (|| {
        tell(Step::Linked {
            link: pending.link.clone(),
            shared: pending.shared,
        });
        send_rest(&pending, tell)?;
        clear_pending();
        Ok(Exported {
            link: pending.link.clone(),
            shared: pending.shared,
            bytes: pending.total,
            name: pending.name.clone(),
        })
    })();
    Some(result)
}

// ---------------------------------------------------------------- the history

/// One export that reached Drive, as Recon remembers it (Rotem, 2026-12-31): what the Export
/// menu lists, and whose link it copies again. Kept on this computer alone, in a file
/// Windows encrypts for this user as the sign-in is: the links open for anyone who has
/// them. Nothing is asked of Google to list it, so an entry says what was sent, not what
/// Drive holds today.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Past {
    pub name: String,
    pub link: String,
    /// Anyone with the link can watch.
    pub shared: bool,
    pub bytes: u64,
    /// When the upload ended, in milliseconds since 1970, later than every entry before it:
    /// what an entry is asked for by.
    pub exported_ms: u64,
}

fn history_file() -> Result<PathBuf, String> {
    beside("drive-exports.json")
}

/// One reader or writer of the history at a time.
static HISTORY: Mutex<()> = Mutex::new(());

/// Every export remembered, oldest first. A file that Windows will not open for this user,
/// or that is not such a list, is set aside under another name and the list starts anew;
/// one that cannot be set aside is an error, so that it is never written over. A file that
/// is there and cannot be opened just now, held by another program, is an error too and
/// stays where it is: it may be whole.
fn read_history(file: &Path) -> Result<Vec<Past>, String> {
    match std::fs::metadata(file) {
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(format!(
                "the history of exports could not be reached: {err}"
            ))
        }
    }
    if let Err(err) = std::fs::File::open(file) {
        return Err(format!("the history of exports could not be opened: {err}"));
    }
    let read =
        secret::kept(file).and_then(|bytes| serde_json::from_slice::<Vec<Past>>(&bytes).ok());
    if let Some(list) = read {
        return Ok(list);
    }
    let aside = file.with_extension(format!(
        "broken-{}.json",
        crate::store::millis(std::time::SystemTime::now())
    ));
    match std::fs::rename(file, &aside) {
        Ok(()) => {
            crate::log(&format!(
                "drive: the history of exports could not be read, and is set aside as {}",
                aside.display()
            ));
            Ok(Vec::new())
        }
        Err(err) => Err(format!(
            "the history of exports could not be read, nor set aside: {err}"
        )),
    }
}

/// Every export remembered, oldest first; none where the history cannot be read.
pub fn history() -> Vec<Past> {
    let _one = HISTORY
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    history_file()
        .and_then(|file| read_history(&file))
        .unwrap_or_default()
}

/// An export that reached Drive joins the history.
pub fn remember(exported: &Exported) -> Result<(), String> {
    let _one = HISTORY
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let file = history_file()?;
    let mut list = read_history(&file)?;
    let now = crate::store::millis(std::time::SystemTime::now());
    let exported_ms = list
        .last()
        .map_or(now, |last| now.max(last.exported_ms + 1));
    list.push(Past {
        name: exported.name.clone(),
        link: exported.link.clone(),
        shared: exported.shared,
        bytes: exported.bytes,
        exported_ms,
    });
    let text = serde_json::to_vec(&list).map_err(|err| err.to_string())?;
    secret::keep(&file, &text)
}

/// The export remembered under that moment.
pub fn past(exported_ms: u64) -> Option<Past> {
    history()
        .into_iter()
        .find(|past| past.exported_ms == exported_ms)
}

/// For the checks: the history emptied; so many made-up exports added to it; and whether
/// the file as it lies on the disk can be read as a link.
#[cfg(feature = "stage0-checks")]
pub fn check_history(clear: bool, plant: u32) -> Result<(usize, bool), String> {
    let file = history_file()?;
    if clear {
        let _one = HISTORY
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match std::fs::remove_file(&file) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(format!("the history could not be emptied: {err}")),
        }
    }
    for n in 0..plant {
        remember(&Exported {
            link: format!("https://drive.google.com/file/d/planted-{n}/view?usp=sharing"),
            shared: n % 2 == 0,
            bytes: 1000 + u64::from(n),
            name: format!("Recon 2026-01-01 10.{n:02}.mp4"),
        })?;
    }
    let readable = std::fs::read(&file)
        .map(|bytes| String::from_utf8_lossy(&bytes).contains("drive.google.com"))
        .unwrap_or(false);
    Ok((history().len(), readable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_and_a_query_carry_any_text() {
        let body = form(&[("code", "4/0A b&c=d"), ("grant_type", "authorization_code")]);
        assert_eq!(
            String::from_utf8(body).expect("text"),
            "code=4%2F0A%20b%26c%3Dd&grant_type=authorization_code"
        );
        let query = query_of(
            "GET /?state=ab-c_d&code=4%2F0A%20b&scope=x HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        );
        assert_eq!(
            query,
            [
                ("state".to_string(), "ab-c_d".to_string()),
                ("code".to_string(), "4/0A b".to_string()),
                ("scope".to_string(), "x".to_string())
            ]
        );
        assert!(query_of("GET /favicon.ico HTTP/1.1\r\n\r\n").is_empty());
    }

    #[test]
    fn where_an_upload_stands_is_read_from_drives_answer() {
        let reply = |status: u32, range: Option<&str>| Reply {
            status,
            headers: range
                .map(|range| vec![("range".to_string(), range.to_string())])
                .unwrap_or_default(),
            body: Vec::new(),
        };
        assert_eq!(
            stands_at(&reply(308, None), 1000),
            Ok(0),
            "nothing arrived yet"
        );
        assert_eq!(
            stands_at(&reply(308, Some("bytes=0-262143")), 1_000_000),
            Ok(262_144)
        );
        assert_eq!(stands_at(&reply(200, None), 1000), Ok(1000));
        assert_eq!(stands_at(&reply(201, None), 1000), Ok(1000));
        assert!(
            stands_at(&reply(404, None), 1000).is_err(),
            "an address that ran out"
        );
    }

    #[test]
    fn the_link_and_the_pieces_are_as_drive_wants_them() {
        assert_eq!(
            link_of("1AbC"),
            "https://drive.google.com/file/d/1AbC/view?usp=sharing"
        );
        assert_eq!(PIECE.load(Ordering::SeqCst) % UNIT, 0);
        assert_eq!(UNIT, 262_144);
    }
}
