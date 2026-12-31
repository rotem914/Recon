//! The one way Recon speaks to the network (the plan's 3.14; step S5.16): Windows' own HTTP,
//! so no network library and no TLS library join the program, and Windows' own certificates
//! and proxy settings are the ones used.
//!
//! It speaks to Google's sign-in and to Drive, and to nothing else: a call to any other
//! host is refused here, before a socket is opened. The log names the host and the answer's
//! number, never an address's path, a header or a body, since a token is in one of them.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetOption, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
    WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE, WINHTTP_OPEN_REQUEST_FLAGS,
    WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_RAW_HEADERS_CRLF,
    WINHTTP_QUERY_STATUS_CODE,
};

/// The checks' own stand-in for Google, on this machine, is spoken to as well.
static STAND_IN: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "stage0-checks")]
pub fn allow_stand_in(allowed: bool) {
    STAND_IN.store(allowed, Ordering::SeqCst);
}

/// The hosts Recon speaks to: Google's sign-in page is opened in the browser and never
/// called from here, so these are the token's and Drive's.
fn allowed(host: &str) -> bool {
    host == "oauth2.googleapis.com"
        || host == "www.googleapis.com"
        || (STAND_IN.load(Ordering::SeqCst) && host == "127.0.0.1")
}

/// An address taken apart: whether it is secure, its host, its port, and the rest.
#[derive(Debug, PartialEq)]
pub struct Address {
    pub secure: bool,
    pub host: String,
    pub port: u16,
    pub path: String,
}

pub fn address(url: &str) -> Result<Address, String> {
    let (secure, rest) = match (url.strip_prefix("https://"), url.strip_prefix("http://")) {
        (Some(rest), _) => (true, rest),
        (_, Some(rest)) => (false, rest),
        _ => return Err("an address that is neither http nor https".to_string()),
    };
    let (authority, path) = match rest.find('/') {
        Some(at) => (&rest[..at], &rest[at..]),
        None => (rest, "/"),
    };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (
            host,
            port.parse::<u16>()
                .map_err(|_| "an address with a port that is no number".to_string())?,
        ),
        None => (authority, if secure { 443 } else { 80 }),
    };
    if host.is_empty() {
        return Err("an address with no host".to_string());
    }
    Ok(Address {
        secure,
        host: host.to_ascii_lowercase(),
        port,
        path: path.to_string(),
    })
}

/// An answer: its number, its headers by their names in small letters, and its body.
#[derive(Debug, Default)]
pub struct Reply {
    pub status: u32,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or(serde_json::Value::Null)
    }

    /// What Google says went wrong, where it says: its own short words, never the body whole.
    pub fn said(&self) -> String {
        let json = self.json();
        let words = json
            .pointer("/error/message")
            .or_else(|| json.pointer("/error_description"))
            .or_else(|| json.pointer("/error"))
            .and_then(|value| value.as_str())
            .unwrap_or("no reason given");
        format!("{} ({})", words, self.status)
    }
}

/// A handle of Windows' HTTP, closed when it is let go.
struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            let _ = unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

fn opened(handle: *mut c_void, what: &str) -> Result<Handle, String> {
    if handle.is_null() {
        Err(format!(
            "{what}: {}",
            windows::core::Error::from_win32().message()
        ))
    } else {
        Ok(Handle(handle))
    }
}

/// Windows' words for what went wrong on the network, with its number: its HTTP's own
/// numbers, 12000 and up, have no words in every Windows.
fn words(err: &windows::core::Error) -> String {
    let number = err.code().0 & 0xFFFF;
    let known = match number {
        12002 => "the network took too long",
        12007 => "the host's name was not found, so there is probably no network",
        12029 => "the host could not be reached",
        12030 => "the connection broke off",
        12152 => "the answer was not one a server gives",
        12175 => "the secure connection could not be made",
        _ => "",
    };
    match (known, err.message()) {
        ("", message) if message.is_empty() => format!("Windows' network error {number}"),
        ("", message) => format!("{message} ({number})"),
        (known, _) => format!("{known} ({number})"),
    }
}

/// One call and its whole answer. The body is sent as it is given; the headers are added
/// to Windows' own.
pub fn send(
    method: &str,
    url: &str,
    headers: &[(&str, String)],
    body: &[u8],
) -> Result<Reply, String> {
    let to = address(url)?;
    if !allowed(&to.host) {
        return Err(format!("Recon does not speak to {}", to.host));
    }
    let reply = call(method, &to, headers, body);
    crate::log(&format!(
        "network: {method} {}, {}",
        to.host,
        match &reply {
            Ok(reply) => reply.status.to_string(),
            Err(err) => format!("no answer: {err}"),
        }
    ));
    reply
}

fn call(
    method: &str,
    to: &Address,
    headers: &[(&str, String)],
    body: &[u8],
) -> Result<Reply, String> {
    let wide = |text: &str| HSTRING::from(text);
    let (agent, host, verb, path) = (wide("Recon"), wide(&to.host), wide(method), wide(&to.path));
    unsafe {
        let session = opened(
            WinHttpOpen(
                PCWSTR(agent.as_ptr()),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            ),
            "the network could not be opened",
        )?;
        // To find the host, to reach it, to send, and to hear back: half a minute for the
        // first two and two minutes for the others, so a network that went away is said and
        // not waited on for ever, and a slow one still gets a piece of the upload through.
        let _ = WinHttpSetTimeouts(session.0, 30_000, 30_000, 120_000, 120_000);
        let connection = opened(
            WinHttpConnect(session.0, PCWSTR(host.as_ptr()), to.port, 0),
            "no way to the host",
        )?;
        let request = opened(
            WinHttpOpenRequest(
                connection.0,
                PCWSTR(verb.as_ptr()),
                PCWSTR(path.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                if to.secure {
                    WINHTTP_FLAG_SECURE
                } else {
                    WINHTTP_OPEN_REQUEST_FLAGS(0)
                },
            ),
            "the call could not be made",
        )?;
        // Nothing is followed anywhere: Recon speaks to the address it was given and no
        // other. And Drive answers a piece of an upload with 308, which is its word for
        // "go on" and which Windows would take for a move to an address that is not there.
        WinHttpSetOption(
            Some(request.0.cast_const()),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(&WINHTTP_DISABLE_REDIRECTS.to_le_bytes()),
        )
        .map_err(|err| {
            format!(
                "the call could not be told to follow nothing: {}",
                words(&err)
            )
        })?;
        let lines: String = headers
            .iter()
            .map(|(name, value)| format!("{name}: {value}\r\n"))
            .collect();
        let lines: Vec<u16> = lines.encode_utf16().collect();
        WinHttpSendRequest(
            request.0,
            (!lines.is_empty()).then_some(lines.as_slice()),
            (!body.is_empty()).then_some(body.as_ptr().cast()),
            body.len() as u32,
            body.len() as u32,
            0,
        )
        .map_err(|err| format!("not sent: {}", words(&err)))?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())
            .map_err(|err| format!("no answer: {}", words(&err)))?;

        let mut status = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status as *mut u32).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
        .map_err(|err| format!("the answer has no number: {}", err.message()))?;

        // The headers, asked for twice: once for their length, once for themselves.
        let mut length = 0u32;
        let _ = WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_RAW_HEADERS_CRLF,
            PCWSTR::null(),
            None,
            &mut length,
            std::ptr::null_mut(),
        );
        let mut raw = vec![0u16; (length as usize).div_ceil(2) + 1];
        let mut length = (raw.len() * 2) as u32;
        let mut reply = Reply {
            status,
            ..Reply::default()
        };
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_RAW_HEADERS_CRLF,
            PCWSTR::null(),
            Some(raw.as_mut_ptr().cast()),
            &mut length,
            std::ptr::null_mut(),
        )
        .is_ok()
        {
            let text = String::from_utf16_lossy(&raw[..(length as usize / 2).min(raw.len())]);
            reply.headers = text
                .lines()
                .filter_map(|line| line.split_once(':'))
                .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
                .collect();
        }

        loop {
            let mut waiting = 0u32;
            WinHttpQueryDataAvailable(request.0, &mut waiting)
                .map_err(|err| format!("the answer broke off: {}", err.message()))?;
            if waiting == 0 {
                break;
            }
            let mut piece = vec![0u8; waiting as usize];
            let mut read = 0u32;
            WinHttpReadData(request.0, piece.as_mut_ptr().cast(), waiting, &mut read)
                .map_err(|err| format!("the answer broke off: {}", err.message()))?;
            if read == 0 {
                break;
            }
            reply.body.extend_from_slice(&piece[..read as usize]);
        }
        Ok(reply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_taken_apart() {
        assert_eq!(
            address("https://www.googleapis.com/drive/v3/files?q=x"),
            Ok(Address {
                secure: true,
                host: "www.googleapis.com".into(),
                port: 443,
                path: "/drive/v3/files?q=x".into()
            })
        );
        assert_eq!(
            address("http://127.0.0.1:5123"),
            Ok(Address {
                secure: false,
                host: "127.0.0.1".into(),
                port: 5123,
                path: "/".into()
            })
        );
        assert!(address("ftp://x").is_err());
        assert!(address("https:///x").is_err());
        assert!(address("http://x:port/").is_err());
    }

    #[test]
    fn only_googles_two_hosts_are_spoken_to() {
        for host in ["oauth2.googleapis.com", "www.googleapis.com"] {
            assert!(allowed(host));
        }
        for host in [
            "accounts.google.com",
            "example.com",
            "www.googleapis.com.evil.example",
            "evilwww.googleapis.com",
            "localhost",
        ] {
            assert!(!allowed(host), "{host}");
        }
        // And the refusal comes before any socket: an address of another host is an error.
        let refused = send("GET", "https://example.com/", &[], &[]);
        assert_eq!(refused.unwrap_err(), "Recon does not speak to example.com");
    }
}
