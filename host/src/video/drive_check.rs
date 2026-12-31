//! S5.16's check: the export to Google Drive against a Google of the check's own.
//!
//! `--video-drive <folder>` starts a stand-in on this machine that answers as Google's
//! sign-in and Drive are documented to, and that holds Recon to what the plan's 3.14 says:
//! one permission asked for, the answer back on this machine with PKCE, the sign-in kept by
//! Windows and found in no file as itself, the file made empty under its id first, the link
//! on the clipboard before the first byte is sent, pieces that are multiples of 256 KB, a
//! cut in the middle and a stop in the middle each ending with exactly one file whose bytes
//! are the recording's, a link that could not be opened to everyone, a full Drive, a
//! sign-out, and a sign-in taken back at Google.
//!
//! The stand-in is not Google: what Google's own pages and its real answers look like is
//! seen only with Rotem's registration. It writes the clipboard, so it is run on a desktop
//! of its own (`host/checks/hidden.ps1`). Nothing leaves the machine.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::drive::{self, Endpoints, Step, NOT_REGISTERED, SCOPE};
use super::judge::Tally;
use super::recorded::{self, Recorded};
use super::secret::{base64url, sha256, unpercent};
use crate::store;

const CLIENT: (&str, &str) = ("stand-in-client.apps.googleusercontent.com", "stand-in-key");
const CODE: &str = "stand-in-code";
const UNIT: u64 = 256 * 1024;

#[derive(Default)]
struct File {
    name: String,
    parent: String,
    bytes: Vec<u8>,
    total: u64,
    shared: bool,
}

/// What the stand-in holds and what it saw.
#[derive(Default)]
struct State {
    port: u16,
    /// The browser's side of a sign-in: how often it was opened and what it was asked.
    opened: u32,
    challenge: String,
    scope: String,
    redirect: String,
    refuse_sign_in: bool,
    /// The tokens handed out: the one for later, and those to call Drive with.
    refresh: String,
    issued: u32,
    access: Vec<String>,
    revoked: Vec<String>,
    folders: Vec<String>,
    files: BTreeMap<String, File>,
    sessions: BTreeMap<String, String>,
    ids: u32,
    /// Every call, as its method and its path with no query.
    calls: Vec<String>,
    /// Every piece that arrived whole: where it began and how long it was.
    pieces: Vec<(u64, u64)>,
    /// What the clipboard held when the first piece arrived.
    clipboard_then: Option<String>,
    /// Anything Recon did that Google would not have taken.
    wrong: Vec<String>,
    // The faults.
    cut_at: Option<u64>,
    dead: bool,
    refuse_share: bool,
    full: bool,
}

type Shared = Arc<Mutex<State>>;

static BROWSER: Mutex<Option<Shared>> = Mutex::new(None);

/// The browser, played: it reads what it was asked, and answers on the address it was
/// given, as Google's page does after a yes or a no.
fn browser(url: &str) {
    let Some(shared) = BROWSER.lock().ok().and_then(|slot| slot.clone()) else {
        return;
    };
    let query: Vec<(String, String)> = url
        .split_once('?')
        .map(|(_, query)| {
            query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .map(|(name, value)| (name.to_string(), unpercent(value)))
                .collect()
        })
        .unwrap_or_default();
    let value = |name: &str| {
        query
            .iter()
            .find(|(key, _)| key == name)
            .map_or(String::new(), |(_, value)| value.clone())
    };
    let (redirect, state, refuse) = {
        let mut held = shared.lock().expect("the stand-in");
        held.opened += 1;
        held.challenge = value("code_challenge");
        held.scope = value("scope");
        held.redirect = value("redirect_uri");
        if value("client_id") != CLIENT.0 {
            held.wrong
                .push("the browser was given another registration's id".into());
        }
        if value("code_challenge_method") != "S256" || value("response_type") != "code" {
            held.wrong
                .push("the sign-in was not asked for as a code with PKCE".into());
        }
        (held.redirect.clone(), value("state"), held.refuse_sign_in)
    };
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(150));
        let Some(to) = redirect.strip_prefix("http://") else {
            return;
        };
        let Ok(mut stream) = TcpStream::connect(to) else {
            return;
        };
        let answer = if refuse {
            format!("state={state}&error=access_denied")
        } else {
            format!("state={state}&code={CODE}")
        };
        let _ =
            stream.write_all(format!("GET /?{answer} HTTP/1.1\r\nHost: {to}\r\n\r\n").as_bytes());
        let mut page = Vec::new();
        let _ = stream.read_to_end(&mut page);
    });
}

struct Asked {
    method: String,
    path: String,
    query: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Asked {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

fn read_request(stream: &mut TcpStream) -> Option<Asked> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 65536];
    let head_end = loop {
        if let Some(at) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
        let read = stream.read(&mut buffer).ok()?;
        if read == 0 {
            return None;
        }
        bytes.extend_from_slice(&buffer[..read]);
    };
    let head = String::from_utf8_lossy(&bytes[..head_end]).to_string();
    let mut lines = head.lines();
    let mut first = lines.next()?.split_whitespace();
    let (method, target) = (first.next()?.to_string(), first.next()?.to_string());
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        .collect();
    let length: usize = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse().ok())
        .unwrap_or(0);
    let mut body = bytes[head_end..].to_vec();
    while body.len() < length {
        let read = stream.read(&mut buffer).ok()?;
        if read == 0 {
            return None;
        }
        body.extend_from_slice(&buffer[..read]);
    }
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    Some(Asked {
        method,
        path: path.to_string(),
        query: query.to_string(),
        headers,
        body,
    })
}

/// An answer: its number, more headers, and its body. None is a connection dropped with
/// no word, as a network that went away drops it.
type Answer = Option<(u32, Vec<(String, String)>, String)>;

fn json(status: u32, body: serde_json::Value) -> Answer {
    Some((status, Vec::new(), body.to_string()))
}

fn refusal(status: u32, reason: &str, message: &str) -> Answer {
    json(
        status,
        serde_json::json!({ "error": { "code": status, "message": message, "errors": [{ "reason": reason }] } }),
    )
}

fn answer(shared: &Shared, asked: &Asked) -> Answer {
    let mut held = shared.lock().expect("the stand-in");
    held.calls.push(format!("{} {}", asked.method, asked.path));
    let form: Vec<(String, String)> = String::from_utf8_lossy(&asked.body)
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (name.to_string(), unpercent(value)))
        .collect();
    let field = |name: &str| {
        form.iter()
            .find(|(key, _)| key == name)
            .map_or(String::new(), |(_, value)| value.clone())
    };
    let port = held.port;
    match (asked.method.as_str(), asked.path.as_str()) {
        ("POST", "/token") => {
            if field("client_id") != CLIENT.0 || field("client_secret") != CLIENT.1 {
                held.wrong
                    .push("a token was asked for under another registration".into());
                return json(401, serde_json::json!({ "error": "invalid_client" }));
            }
            let mut handed = serde_json::json!({ "expires_in": 3600, "token_type": "Bearer" });
            match field("grant_type").as_str() {
                "authorization_code" => {
                    let proved = sha256(field("code_verifier").as_bytes())
                        .is_ok_and(|hash| base64url(&hash) == held.challenge);
                    if field("code") != CODE || !proved || field("redirect_uri") != held.redirect {
                        held.wrong
                            .push("the code was not proved to be this sign-in's".into());
                        return json(400, serde_json::json!({ "error": "invalid_grant" }));
                    }
                    held.issued += 1;
                    held.refresh = format!("stand-in-refresh-{}", held.issued);
                    handed["refresh_token"] = held.refresh.clone().into();
                }
                "refresh_token" => {
                    if held.refresh.is_empty() || field("refresh_token") != held.refresh {
                        return json(
                            400,
                            serde_json::json!({ "error": "invalid_grant", "error_description": "Token has been expired or revoked." }),
                        );
                    }
                }
                _ => {
                    return json(
                        400,
                        serde_json::json!({ "error": "unsupported_grant_type" }),
                    )
                }
            }
            let access = format!("stand-in-access-{}", held.access.len() + 1);
            held.access.push(access.clone());
            handed["access_token"] = access.into();
            json(200, handed)
        }
        ("POST", "/revoke") => {
            let token = field("token");
            if token == held.refresh {
                held.refresh.clear();
            }
            held.revoked.push(token);
            json(200, serde_json::json!({}))
        }
        _ => {
            // Everything else is Drive's, and wants the token of this sign-in.
            let token = asked
                .header("authorization")
                .and_then(|value| value.strip_prefix("Bearer "))
                .unwrap_or_default()
                .to_string();
            let session = asked.path.strip_prefix("/session/").map(str::to_string);
            if session.is_none() && !held.access.contains(&token) {
                held.wrong.push(format!(
                    "{} {} came with no token of this sign-in",
                    asked.method, asked.path
                ));
                return refusal(401, "authError", "Invalid Credentials");
            }
            let body: serde_json::Value = serde_json::from_slice(&asked.body).unwrap_or_default();
            let text = |name: &str| {
                body.get(name)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            if let Some(session) = session {
                return piece(&mut held, &session, asked);
            }
            match (asked.method.as_str(), asked.path.as_str()) {
                ("GET", "/drive/v3/files") => {
                    let wanted = unpercent(&asked.query);
                    let files: Vec<serde_json::Value> = if wanted.contains("name = 'Recon'") {
                        held.folders
                            .iter()
                            .map(|id| serde_json::json!({ "id": id }))
                            .collect()
                    } else {
                        Vec::new()
                    };
                    json(200, serde_json::json!({ "files": files }))
                }
                ("GET", "/drive/v3/files/generateIds") => {
                    held.ids += 1;
                    json(
                        200,
                        serde_json::json!({ "ids": [format!("file-{}", held.ids)] }),
                    )
                }
                ("POST", "/drive/v3/files") => {
                    if text("mimeType") == "application/vnd.google-apps.folder" {
                        let id = format!("folder-{}", held.folders.len() + 1);
                        held.folders.push(id.clone());
                        return json(200, serde_json::json!({ "id": id }));
                    }
                    let id = text("id");
                    if held.files.contains_key(&id) {
                        return refusal(
                            409,
                            "fileIdInUse",
                            "A file already exists with the provided ID.",
                        );
                    }
                    let parent = body
                        .pointer("/parents/0")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    held.files.insert(
                        id.clone(),
                        File {
                            name: text("name"),
                            parent,
                            ..File::default()
                        },
                    );
                    json(200, serde_json::json!({ "id": id }))
                }
                (method, path) if path.starts_with("/drive/v3/files/") => {
                    let rest = &path["/drive/v3/files/".len()..];
                    let (id, what) = rest.split_once('/').unwrap_or((rest, ""));
                    match (method, what) {
                        ("POST", "permissions") => {
                            if held.refuse_share {
                                return refusal(
                                    403,
                                    "publishOutNotPermitted",
                                    "Sharing outside the organisation is not permitted.",
                                );
                            }
                            if text("role") != "reader" || text("type") != "anyone" {
                                held.wrong.push("the link was opened as something other than a reader for anyone".into());
                            }
                            match held.files.get_mut(id) {
                                Some(file) => {
                                    file.shared = true;
                                    json(200, serde_json::json!({ "id": "anyoneWithLink" }))
                                }
                                None => refusal(404, "notFound", "File not found."),
                            }
                        }
                        ("DELETE", "") => {
                            held.files.remove(id);
                            Some((204, Vec::new(), String::new()))
                        }
                        _ => refusal(404, "notFound", "Not found."),
                    }
                }
                ("PATCH", path) if path.starts_with("/upload/drive/v3/files/") => {
                    let id = path["/upload/drive/v3/files/".len()..].to_string();
                    if held.full {
                        return refusal(
                            403,
                            "storageQuotaExceeded",
                            "The user's Drive storage quota has been exceeded.",
                        );
                    }
                    let total = asked
                        .header("x-upload-content-length")
                        .and_then(|value| value.parse::<u64>().ok());
                    let (Some(total), Some(file)) = (total, held.files.get_mut(&id)) else {
                        held.wrong
                            .push("an upload was opened for no file, or with no length".into());
                        return refusal(400, "badRequest", "Bad request.");
                    };
                    file.total = total;
                    file.bytes.clear();
                    let session = format!("s-{}", held.sessions.len() + 1);
                    held.sessions.insert(session.clone(), id);
                    Some((
                        200,
                        vec![(
                            "Location".into(),
                            format!("http://127.0.0.1:{port}/session/{session}"),
                        )],
                        String::new(),
                    ))
                }
                _ => refusal(404, "notFound", "Not found."),
            }
        }
    }
}

/// A piece of an upload, or the question where it stands.
fn piece(held: &mut State, session: &str, asked: &Asked) -> Answer {
    let Some(id) = held.sessions.get(session).cloned() else {
        return refusal(404, "notFound", "The upload's address is not known.");
    };
    let range = asked
        .header("content-range")
        .unwrap_or_default()
        .to_string();
    let stands = |file: &File| -> Answer {
        if file.bytes.len() as u64 == file.total {
            return json(200, serde_json::json!({ "id": "done" }));
        }
        let headers = if file.bytes.is_empty() {
            Vec::new()
        } else {
            vec![(
                "Range".to_string(),
                format!("bytes=0-{}", file.bytes.len() - 1),
            )]
        };
        Some((308, headers, String::new()))
    };
    let Some(spec) = range.strip_prefix("bytes ") else {
        held.wrong.push("a piece came with no range".into());
        return refusal(400, "badRequest", "Bad request.");
    };
    if spec.starts_with("*/") {
        return stands(held.files.get(&id)?);
    }
    let (span, total) = spec.split_once('/').unwrap_or((spec, "0"));
    let (from, last) = span.split_once('-').unwrap_or(("0", "0"));
    let (from, last, total): (u64, u64, u64) = (
        from.parse().unwrap_or(0),
        last.parse().unwrap_or(0),
        total.parse().unwrap_or(0),
    );
    let length = asked.body.len() as u64;
    if held.pieces.is_empty() && held.clipboard_then.is_none() {
        held.clipboard_then = crate::clipboard::read_text().ok();
    }
    if held.dead {
        return None;
    }
    let have = held
        .files
        .get(&id)
        .map_or(0, |file| file.bytes.len() as u64);
    let whole = held.files.get(&id).map_or(0, |file| file.total);
    if from != have || last + 1 - from != length || total != whole {
        held.wrong.push(format!(
            "a piece said {range} with {length} bytes where the upload stood at {have} of {whole}"
        ));
        return stands(held.files.get(&id)?);
    }
    if !length.is_multiple_of(UNIT) && from + length != whole {
        held.wrong.push(format!(
            "a piece of {length} bytes, no multiple of 256 KB, that is not the last"
        ));
    }
    // The network goes away in the middle of this piece, once: half of it arrived.
    if let Some(cut) = held.cut_at.filter(|cut| have + length > *cut) {
        let _ = cut;
        held.cut_at = None;
        let half = (length / 2) as usize;
        held.files
            .get_mut(&id)?
            .bytes
            .extend_from_slice(&asked.body[..half]);
        return None;
    }
    held.files
        .get_mut(&id)?
        .bytes
        .extend_from_slice(&asked.body);
    held.pieces.push((from, length));
    stands(held.files.get(&id)?)
}

fn serve(listener: TcpListener, shared: Shared) {
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else {
            continue;
        };
        let Some(asked) = read_request(&mut stream) else {
            continue;
        };
        if let Some((status, headers, body)) = answer(&shared, &asked) {
            let more: String = headers
                .iter()
                .map(|(name, value)| format!("{name}: {value}\r\n"))
                .collect();
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
        // Dropped with no word otherwise, as a network that went away drops it.
    }
}

/// Starts the stand-in and points Recon at it: pieces of 256 KB and no waiting between
/// tries, so that a file of a megabyte and a half is many pieces.
fn start() -> Result<Shared, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|err| err.to_string())?;
    let port = listener.local_addr().map_err(|err| err.to_string())?.port();
    let shared: Shared = Arc::new(Mutex::new(State {
        port,
        ..State::default()
    }));
    {
        let shared = shared.clone();
        std::thread::spawn(move || serve(listener, shared));
    }
    if let Ok(mut slot) = BROWSER.lock() {
        *slot = Some(shared.clone());
    }
    super::toast::quiet(true);
    let base = format!("http://127.0.0.1:{port}");
    drive::stand_in(
        Some(Endpoints {
            auth: format!("{base}/auth"),
            token: format!("{base}/token"),
            revoke: format!("{base}/revoke"),
            api: base,
        }),
        Some(browser),
        UNIT,
        20,
    );
    Ok(shared)
}

/// The page's checks' own stand-in (`editor_check_drive`): started once, a registration
/// written into the settings file in use, and what it holds read back.
pub fn for_the_page() -> Result<(), String> {
    static STARTED: Mutex<Option<Shared>> = Mutex::new(None);
    let mut started = STARTED.lock().map_err(|_| "the stand-in's lock")?;
    if started.is_none() {
        *started = Some(start()?);
    }
    Ok(())
}

/// How many files the page's stand-in holds whole, and the name and the sharing of the last.
pub fn page_holds() -> Option<(usize, String, bool, u64)> {
    let shared = BROWSER.lock().ok()?.clone()?;
    let held = shared.lock().ok()?;
    let whole: Vec<&File> = held
        .files
        .values()
        .filter(|file| file.total > 0 && file.bytes.len() as u64 == file.total)
        .collect();
    let last = whole.last()?;
    Some((whole.len(), last.name.clone(), last.shared, last.total))
}

pub fn run(folder: &Path) -> i32 {
    let mut tally = Tally::default();
    if let Err(err) = whole(folder, &mut tally) {
        tally.check(false, &err);
    }
    drive::stand_in(None, None, 32 * UNIT, 2000);
    let _ = std::fs::remove_dir_all(folder.join("data"));
    tally.code()
}

fn whole(folder: &Path, tally: &mut Tally) -> Result<(), String> {
    let data = folder.join("data");
    let _ = std::fs::remove_dir_all(&data);
    let root = data.join("Local").join("Recon").join("documents");
    std::fs::create_dir_all(&root).map_err(|err| format!("{}: {err}", root.display()))?;
    store::set_root(root.clone());
    recorded::clear();
    let settings = data.join("recon.json");
    crate::config::set_path(settings.clone());
    crate::editor::load_store();
    crate::editor::wait_store_loaded();
    let small = recorded::made(false, 3, false)?;
    // A second file of many pieces: a megabyte and a half of bytes that are each their place.
    let big_file = data.join("many pieces.mp4");
    let big_bytes: Vec<u8> = (0..(5 * UNIT + 77_777) as usize)
        .map(|i| (i % 251) as u8 ^ (i / 65_536) as u8)
        .collect();
    std::fs::write(&big_file, &big_bytes).map_err(|err| err.to_string())?;
    let big = Recorded {
        id: small.id + 1,
        file: big_file,
        ..small.clone()
    };
    let token_file = root.parent().ok_or("no folder")?.join("drive.token");
    let pending_file = root.parent().ok_or("no folder")?.join("drive-upload.json");

    let shared = start()?;
    let steps: RefCell<Vec<Step>> = RefCell::new(Vec::new());
    let tell = |step: Step| steps.borrow_mut().push(step);
    let held = |read: &dyn Fn(&State) -> String| read(&shared.lock().expect("the stand-in"));
    let count = |read: &dyn Fn(&State) -> usize| read(&shared.lock().expect("the stand-in"));

    println!("=== no registration");
    let unregistered = drive::export(&small, &tell);
    tally.check(
        unregistered == Err(NOT_REGISTERED.to_string()) && count(&|s| s.calls.len()) == 0 && count(&|s| s.opened as usize) == 0,
        &format!(
            "with no registration in the settings file an export is refused in words, and nothing is called and no browser opened: {unregistered:?}"
        ),
    );
    std::fs::write(
        &settings,
        serde_json::json!({ "drive_client_id": CLIENT.0, "drive_client_secret": CLIENT.1 })
            .to_string(),
    )
    .map_err(|err| err.to_string())?;

    println!("=== the first export: the sign-in, the id first, the link, the upload");
    let first = drive::export(&small, &tell)?;
    let recording = std::fs::read(&small.file).map_err(|err| err.to_string())?;
    let redirect = held(&|s| s.redirect.clone());
    tally.check(
        count(&|s| s.opened as usize) == 1
            && held(&|s| s.scope.clone()) == SCOPE
            && redirect.starts_with("http://127.0.0.1:")
            && count(&|s| s.issued as usize) == 1,
        &format!(
            "the browser is opened once, asked for the one permission {} and to answer on this machine at {redirect}, and the code is proved by PKCE to be this sign-in's",
            held(&|s| s.scope.clone())
        ),
    );
    let sealed = std::fs::read(&token_file).unwrap_or_default();
    let refresh = held(&|s| s.refresh.clone());
    let in_settings = std::fs::read_to_string(&settings).unwrap_or_default();
    tally.check(
        !sealed.is_empty()
            && !sealed.windows(refresh.len()).any(|w| w == refresh.as_bytes())
            && !in_settings.contains(&refresh)
            && !in_settings.contains("stand-in-access")
            && drive::signed_in(),
        &format!(
            "what Google handed out for later is kept in a file of {} bytes that does not hold it as itself, and the settings file holds none of it",
            sealed.len()
        ),
    );
    let (files, name, parent, bytes, shared_so) = {
        let s = shared.lock().expect("the stand-in");
        let file = s.files.get("file-1");
        (
            s.files.len(),
            file.map_or(String::new(), |f| f.name.clone()),
            file.map_or(String::new(), |f| f.parent.clone()),
            file.map_or(Vec::new(), |f| f.bytes.clone()),
            file.is_some_and(|f| f.shared),
        )
    };
    tally.check(
        files == 1 && bytes == recording && parent == "folder-1" && name == first.name && name.starts_with("Recon ") && name.ends_with(".mp4"),
        &format!(
            "exactly one file is in Drive, in Recon's folder, under the name a copy has, and its {} bytes are the recording's own: {name}",
            bytes.len()
        ),
    );
    let link = "https://drive.google.com/file/d/file-1/view?usp=sharing";
    let order: Vec<String> = held(&|s| s.calls.join(" | "))
        .split(" | ")
        .map(str::to_string)
        .collect();
    let made_at = order
        .iter()
        .position(|call| call == "POST /drive/v3/files/file-1/permissions");
    let sent_at = order
        .iter()
        .position(|call| call.starts_with("PUT /session/"));
    tally.check(
        first.link == link
            && first.shared
            && shared_so
            && held(&|s| s.clipboard_then.clone().unwrap_or_default()) == link
            && crate::clipboard::read_text().as_deref() == Ok(link)
            && made_at.is_some()
            && made_at < sent_at,
        &format!(
            "the file is made empty under its id and opened to anyone with the link before a byte is sent, and the link was on the clipboard when the first piece arrived: {link}"
        ),
    );
    let told = steps.borrow().clone();
    tally.check(
        told.first() == Some(&Step::SigningIn)
            && told.contains(&Step::Linked { link: link.to_string(), shared: true })
            && told.last() == Some(&Step::Uploading { sent: first.bytes, total: first.bytes }),
        &format!("the steps are said as they come: the sign-in, the link, then the upload to its end, {} in all", told.len()),
    );

    println!("=== a second export: no browser, the same folder, many pieces");
    steps.borrow_mut().clear();
    let second = drive::export(&big, &tell)?;
    let pieces = shared.lock().expect("the stand-in").pieces.clone();
    let big_pieces: Vec<(u64, u64)> = pieces.iter().skip(1).copied().collect();
    let in_drive = held(&|s| {
        s.files
            .get("file-2")
            .map_or(String::new(), |f| format!("{}", f.bytes == big_bytes))
    });
    tally.check(
        count(&|s| s.opened as usize) == 1
            && count(&|s| s.folders.len()) == 1
            && count(&|s| s.files.len()) == 2
            && in_drive == "true"
            && big_pieces.len() == 6
            && big_pieces.iter().take(5).all(|(_, length)| *length == UNIT)
            && !steps.borrow().contains(&Step::SigningIn)
            && second.link.contains("file-2"),
        &format!(
            "signed in already, a second export opens no browser and makes no second folder; a file of {} bytes goes up in {} pieces, each 256 KB but the last, and arrives whole",
            big_bytes.len(),
            big_pieces.len()
        ),
    );

    println!("=== the network cut in the middle");
    shared.lock().expect("the stand-in").cut_at = Some(2 * UNIT + 1000);
    let cut = drive::export(&big, &tell)?;
    let after_cut = held(&|s| {
        s.files
            .get("file-3")
            .map_or(String::new(), |f| format!("{}", f.bytes == big_bytes))
    });
    tally.check(
        after_cut == "true" && count(&|s| s.files.len()) == 3 && cut.link.contains("file-3") && !pending_file.exists(),
        "a piece that broke off half way is asked about and sent again from where Drive stood: one file for that export, its bytes the recording's, nothing left to carry on",
    );

    println!("=== stopped in the middle, and carried on");
    shared.lock().expect("the stand-in").dead = true;
    let stopped = drive::export(&big, &tell);
    let left = pending_file.exists();
    let partial = held(&|s| {
        s.files
            .get("file-4")
            .map_or(String::new(), |f| f.bytes.len().to_string())
    });
    shared.lock().expect("the stand-in").dead = false;
    let before = count(&|s| s.files.len());
    let carried = drive::carry_on(&tell).ok_or("nothing was left to carry on")??;
    let after_stop = held(&|s| {
        s.files
            .get("file-4")
            .map_or(String::new(), |f| format!("{}", f.bytes == big_bytes))
    });
    tally.check(
        stopped.is_err() && left && after_stop == "true" && count(&|s| s.files.len()) == before && carried.link.contains("file-4") && !pending_file.exists() && drive::carry_on(&tell).is_none(),
        &format!(
            "an upload that stopped says so and is written down, {partial} bytes of it in Drive; carried on, it ends as the same one file with the recording's bytes, and nothing is left written down: {}",
            stopped.err().unwrap_or_default()
        ),
    );

    // The file's id in Drive, from its link.
    let id_of = |link: &str| {
        link.split("/d/")
            .nth(1)
            .and_then(|rest| rest.split('/').next())
            .unwrap_or_default()
            .to_string()
    };
    let has = |id: &str| shared.lock().expect("the stand-in").files.contains_key(id);
    let whole_in_drive = |id: &str| {
        shared
            .lock()
            .expect("the stand-in")
            .files
            .get(id)
            .is_some_and(|file| file.bytes == big_bytes)
    };

    println!("=== an upload Drive no longer knows, and a recording deleted in the middle");
    shared.lock().expect("the stand-in").dead = true;
    let lost = drive::export(&big, &tell);
    let lost_id = {
        let mut s = shared.lock().expect("the stand-in");
        s.dead = false;
        // Drive lets an upload's address go after a week.
        s.sessions.clear();
        format!("file-{}", s.ids)
    };
    let anew = drive::export(&big, &tell)?;
    tally.check(
        lost.is_err()
            && id_of(&anew.link) != lost_id
            && !has(&lost_id)
            && whole_in_drive(&id_of(&anew.link))
            && !pending_file.exists(),
        "an upload whose address Drive no longer knows is let go, its half-made file taken out of Drive, and the export begins anew and arrives whole",
    );
    let doomed_file = data.join("deleted in the middle.mp4");
    std::fs::write(&doomed_file, &big_bytes).map_err(|err| err.to_string())?;
    let doomed = Recorded {
        id: small.id + 2,
        file: doomed_file.clone(),
        ..small.clone()
    };
    shared.lock().expect("the stand-in").dead = true;
    let begun = drive::export(&doomed, &tell);
    let doomed_id = {
        let mut s = shared.lock().expect("the stand-in");
        s.dead = false;
        format!("file-{}", s.ids)
    };
    std::fs::remove_file(&doomed_file).map_err(|err| err.to_string())?;
    let gone = drive::carry_on(&tell);
    tally.check(
        begun.is_err() && matches!(gone, Some(Err(_))) && !has(&doomed_id) && !pending_file.exists(),
        &format!(
            "a recording deleted while its upload waited is not carried on: its part is taken out of Drive, nothing stays written down, and it is said: {:?}",
            gone.and_then(|ended| ended.err())
        ),
    );

    println!("=== a link that cannot be opened to everyone, and a full Drive");
    shared.lock().expect("the stand-in").refuse_share = true;
    let closed = drive::export(&small, &tell)?;
    shared.lock().expect("the stand-in").refuse_share = false;
    let closed_id = id_of(&closed.link);
    let closed_file = held(&|s| {
        s.files
            .get(&closed_id)
            .map_or(String::new(), |f| format!("{} {}", f.bytes.len(), f.shared))
    });
    let files_before_full = count(&|s| s.files.len());
    tally.check(
        !closed.shared && closed_file == format!("{} false", recording.len()),
        "where the account forbids such links the recording still goes up, and the export says its link opens only for people added in Drive",
    );
    shared.lock().expect("the stand-in").full = true;
    let full = drive::export(&small, &tell);
    shared.lock().expect("the stand-in").full = false;
    tally.check(
        full == Err("Your Google Drive is full.".to_string()) && count(&|s| s.files.len()) == files_before_full && small.file.is_file() && !pending_file.exists(),
        &format!("a full Drive is said in plain words, the empty file made for it is taken away again, and the recording is where it was: {full:?}"),
    );

    println!("=== signed out, and a sign-in taken back at Google");
    let kept = refresh.clone();
    drive::sign_out()?;
    tally.check(
        !token_file.exists() && !drive::signed_in() && held(&|s| s.revoked.join(",")) == kept,
        "Sign out tells Google and removes what Windows kept",
    );
    let again = drive::export(&small, &tell)?;
    tally.check(
        count(&|s| s.opened as usize) == 2 && has(&id_of(&again.link)) && drive::signed_in(),
        "after it an export asks for the sign-in again, and goes up",
    );
    // Taken back at Google's own page: the kept sign-in no longer holds, and nothing here knows.
    shared.lock().expect("the stand-in").refresh = "taken-back".into();
    drive::stand_in(
        Some(Endpoints {
            auth: format!("http://127.0.0.1:{}/auth", held(&|s| s.port.to_string())),
            token: format!("http://127.0.0.1:{}/token", held(&|s| s.port.to_string())),
            revoke: format!("http://127.0.0.1:{}/revoke", held(&|s| s.port.to_string())),
            api: format!("http://127.0.0.1:{}", held(&|s| s.port.to_string())),
        }),
        Some(browser),
        UNIT,
        20,
    );
    let regained = drive::export(&small, &tell)?;
    tally.check(
        count(&|s| s.opened as usize) == 3 && has(&id_of(&regained.link)) && regained.link != again.link,
        "a sign-in taken back at Google is found out at the next export, which asks again and goes up",
    );
    shared.lock().expect("the stand-in").refuse_sign_in = true;
    drive::sign_out()?;
    let refused = drive::export(&small, &tell);
    shared.lock().expect("the stand-in").refuse_sign_in = false;
    tally.check(
        refused == Err("The sign-in was refused at Google.".to_string()) && !drive::signed_in(),
        &format!("a no on Google's page is said as that, and nothing is kept: {refused:?}"),
    );

    let wrong = held(&|s| s.wrong.join("; "));
    tally.check(
        wrong.is_empty(),
        &format!(
            "through all of it the stand-in was asked nothing Google would refuse: {}",
            if wrong.is_empty() { "nothing" } else { &wrong }
        ),
    );
    let hosts: Vec<String> = held(&|s| s.calls.len().to_string())
        .split(',')
        .map(str::to_string)
        .collect();
    tally.check(
        super::net::send("GET", "https://example.com/", &[], &[]).is_err(),
        &format!("{} calls were made, all to the stand-in on this machine, and a call to any other host is refused before it is made", hosts[0]),
    );
    println!("=== the history of exports");
    let history_file = root.parent().ok_or("no folder")?.join("drive-exports.json");
    let before = drive::history().len();
    drive::remember(&first)?;
    drive::remember(&drive::Exported {
        link: "https://drive.google.com/file/d/file-9/view?usp=sharing".into(),
        shared: false,
        bytes: 7,
        name: "a second one.mp4".into(),
    })?;
    let list = drive::history();
    let on_disk = std::fs::read(&history_file).unwrap_or_default();
    let holds = |what: &[u8]| on_disk.windows(what.len()).any(|w| w == what);
    tally.check(
        before == 0
            && list.len() == 2
            && list[0].link == first.link
            && list[0].name == first.name
            && list[0].shared
            && list[1].name == "a second one.mp4"
            && !list[1].shared
            && list[1].exported_ms > list[0].exported_ms
            && drive::past(list[0].exported_ms).map(|past| past.link) == Some(first.link.clone())
            && drive::past(1).is_none()
            && !on_disk.is_empty()
            && !holds(b"drive.google.com")
            && !holds(b"file-1")
            && !holds(first.name.as_bytes()),
        &format!(
            "two exports remembered are read back from the disk in their order, each asked for by its moment and with its own link, from a file of {} bytes that holds no link and no name as itself",
            on_disk.len()
        ),
    );
    std::fs::write(&history_file, b"not a history").map_err(|err| err.to_string())?;
    let unread = drive::history().len();
    let aside = || {
        std::fs::read_dir(root.parent().expect("a folder"))
            .map(|all| {
                all.flatten()
                    .filter(|entry| {
                        entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with("drive-exports.broken-")
                    })
                    .count()
            })
            .unwrap_or(0)
    };
    let set_aside = aside();
    drive::remember(&first)?;
    tally.check(
        unread == 0 && set_aside == 1 && aside() == 1 && drive::history().len() == 1,
        &format!(
            "a history that cannot be read is set aside under another name, never written over, and the list starts anew: {set_aside} set aside, {} remembered after it",
            drive::history().len()
        ),
    );
    Ok(())
}
