//! A recording handed to the page a slice at a time, at an address of its own (the plan's 3.8).
//!
//! The page's `<video>` asks for a range of bytes, and is answered with exactly the bytes the
//! answer names, a few megabytes at the most: the web view reads whatever it is given, and a
//! whole recording in one answer would be the whole recording in memory. A request that names
//! no range is refused, never answered with a slice and never with the whole file.
//!
//! The address stays on the web view's `http://<name>.localhost` form: ranged video does not
//! play from a scheme of another kind (Microsoft's word, in the plan's 3.8), so nobody tidies it
//! into one. A file is named by a number and never by a path, and it is opened for one answer
//! and closed again, so Windows can move or delete it between two.
//!
//! And the address names the file's version, its length and when it was written. The web view
//! keeps what it fetched from an address for five minutes and, for a film it holds whole, asks
//! nothing more of it: S5.5 put another film behind the same address and the page went on
//! showing the first, whatever tag the answers carried. So other bytes are another address,
//! handed out by `address` alone, and a request whose version is not the file's is refused.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::http::{Method, Request, Response, StatusCode};

/// The scheme's name: a recording is at `http://video.localhost/<number>?<version>`.
pub const NAME: &str = "video";

/// The most one answer carries.
pub const MOST: u64 = 4 << 20;

/// Why a request gets no bytes.
#[derive(Debug, PartialEq)]
pub enum Refused {
    /// It names no range at all.
    NoRange,
    /// It names more than one, which a video never does.
    Several,
    /// What it names is not a range of bytes.
    Malformed,
    /// It begins past the file's end, or the file is empty.
    Past,
}

/// The first and the last byte to answer with, both counted from 0 and both sent, for a `Range`
/// header as a request carries it, a file of `whole` bytes and `most` bytes an answer.
pub fn slice(range: Option<&str>, whole: u64, most: u64) -> Result<(u64, u64), Refused> {
    let range = range.ok_or(Refused::NoRange)?;
    let (unit, named) = range.split_once('=').ok_or(Refused::Malformed)?;
    if !unit.trim().eq_ignore_ascii_case("bytes") {
        return Err(Refused::Malformed);
    }
    if named.contains(',') {
        return Err(Refused::Several);
    }
    let (first, last) = named.split_once('-').ok_or(Refused::Malformed)?;
    // Digits and nothing else: a sign is no part of a range.
    let number = |text: &str| {
        let text = text.trim();
        (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.parse::<u64>().ok())
            .flatten()
            .ok_or(Refused::Malformed)
    };
    let end = whole.saturating_sub(1);
    let (from, to) = match (first.trim().is_empty(), last.trim().is_empty()) {
        (true, true) => return Err(Refused::Malformed),
        // The file's last so many bytes.
        (true, false) => match number(last)? {
            0 => return Err(Refused::Past),
            many => (whole.saturating_sub(many), end),
        },
        (false, true) => (number(first)?, end),
        (false, false) => {
            let (from, to) = (number(first)?, number(last)?);
            if to < from {
                return Err(Refused::Malformed);
            }
            (from, to.min(end))
        }
    };
    if whole == 0 || from >= whole {
        return Err(Refused::Past);
    }
    Ok((from, to.min(from.saturating_add(most.max(1) - 1))))
}

/// What says which bytes a file holds, its length and when it was last written, as an answer
/// carries it: a strong tag. Where the web view does ask again, this tells it the bytes are
/// others now; where it does not ask, only another address does (the head of this file).
fn tag(length: u64, modified: SystemTime) -> String {
    format!("\"{}\"", version(length, modified))
}

/// The same without its quotes, as an address carries it.
fn version(length: u64, modified: SystemTime) -> String {
    let since = modified
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    format!("{length:x}-{since:x}")
}

/// The address of a number's file as the file is now. The only way to an address: a page is
/// handed one, and asks for another when it is told the file has changed.
pub fn address(number: u64, file: &Path) -> Result<String, String> {
    let facts = std::fs::metadata(file).map_err(|err| format!("{}: {err}", file.display()))?;
    Ok(format!(
        "http://{NAME}.localhost/{number}?{}",
        version(facts.len(), facts.modified().unwrap_or(UNIX_EPOCH))
    ))
}

/// A moment as an answer's `Last-Modified` writes it: Sun, 06 Nov 1994 08:49:37 GMT.
fn http_date(moment: SystemTime) -> String {
    let seconds = moment
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let (days, of_day) = (seconds / 86_400, seconds % 86_400);
    // The civil date of a day counted from 1970, by Howard Hinnant's arithmetic: eras of 400
    // years that begin on a first of March, so the leap day is an era's last.
    let shifted = days + 719_468;
    let (era, day_of_era) = (shifted / 146_097, shifted % 146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{}, {day:02} {} {year} {:02}:{:02}:{:02} GMT",
        DAYS[(days % 7) as usize],
        MONTHS[(month - 1) as usize],
        of_day / 3_600,
        of_day % 3_600 / 60,
        of_day % 60
    )
}

/// The number a request's address names: `/17` and nothing after it.
fn number(path: &str) -> Option<u64> {
    let digits = path.strip_prefix('/')?;
    (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.parse().ok())
        .flatten()
}

fn refusal(status: StatusCode, origin: &str, why: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header("Content-Type", "text/plain; charset=utf-8")
        .header("Access-Control-Allow-Origin", origin)
        .body(why.as_bytes().to_vec())
        .expect("a refusal")
}

/// The answer to one request. `find` says where a number's file is, and `origin` is the one
/// page that may read it. It reads the disk, so whoever calls it is on a thread of its own:
/// never the window's, where every answer is completed and anything slow stalls the video, and
/// never the one worker that serves a picture's regions, which lets go of an older request for
/// a newer one.
pub fn answer(
    request: &Request<Vec<u8>>,
    find: impl Fn(u64) -> Option<PathBuf>,
    origin: &str,
) -> Response<Vec<u8>> {
    if request.method() != Method::GET {
        return refusal(
            StatusCode::METHOD_NOT_ALLOWED,
            origin,
            "a recording is only read",
        );
    }
    let Some(file) = number(request.uri().path()).and_then(find) else {
        return refusal(StatusCode::NOT_FOUND, origin, "no such recording");
    };
    let range = request
        .headers()
        .get("range")
        .and_then(|value| value.to_str().ok());
    match read(&file, request.uri().query(), range) {
        Ok(Outcome::Another) => refusal(
            StatusCode::NOT_FOUND,
            origin,
            "the recording at this address is another file now",
        ),
        Ok(Outcome::Slice(found)) => Response::builder()
            .status(StatusCode::PARTIAL_CONTENT)
            .header("Content-Type", "video/mp4")
            .header("Accept-Ranges", "bytes")
            .header(
                "Content-Range",
                format!("bytes {}-{}/{}", found.first, found.last, found.whole),
            )
            .header("Content-Length", found.bytes.len())
            .header("ETag", tag(found.whole, found.modified))
            .header("Last-Modified", http_date(found.modified))
            .header("Access-Control-Allow-Origin", origin)
            .body(found.bytes)
            .expect("a slice"),
        Ok(Outcome::Refused(Refused::Past, whole)) => Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header("Content-Range", format!("bytes */{whole}"))
            .header("Access-Control-Allow-Origin", origin)
            .body(Vec::new())
            .expect("a refusal"),
        Ok(Outcome::Refused(why, _)) => refusal(
            StatusCode::BAD_REQUEST,
            origin,
            match why {
                Refused::NoRange => "a recording is asked for a range at a time",
                Refused::Several => "one range at a time",
                _ => "that is not a range of bytes",
            },
        ),
        Err(err) => refusal(StatusCode::INTERNAL_SERVER_ERROR, origin, &err),
    }
}

struct Found {
    first: u64,
    last: u64,
    whole: u64,
    modified: SystemTime,
    bytes: Vec<u8>,
}

/// What reading a file for one request came to.
enum Outcome {
    Slice(Found),
    /// The range is none this answers, of a file so many bytes long.
    Refused(Refused, u64),
    /// The address names a version the file is not, or none.
    Another,
}

/// The slice a range names, read from a file opened for this one answer. The length and the
/// time are the opened file's own, so the version held against the address, and the tag sent,
/// are of the very bytes that are sent.
fn read(file: &Path, asked_for: Option<&str>, range: Option<&str>) -> Result<Outcome, String> {
    let step = |err: std::io::Error| format!("{}: {err}", file.display());
    let mut opened = std::fs::File::open(file).map_err(step)?;
    let facts = opened.metadata().map_err(step)?;
    let (whole, modified) = (facts.len(), facts.modified().unwrap_or(UNIX_EPOCH));
    if asked_for != Some(version(whole, modified).as_str()) {
        return Ok(Outcome::Another);
    }
    let (first, last) = match slice(range, whole, MOST) {
        Ok(found) => found,
        Err(why) => return Ok(Outcome::Refused(why, whole)),
    };
    let mut bytes = vec![0; (last - first + 1) as usize];
    opened.seek(SeekFrom::Start(first)).map_err(step)?;
    opened.read_exact(&mut bytes).map_err(step)?;
    Ok(Outcome::Slice(Found {
        first,
        last,
        whole,
        modified,
        bytes,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const MB: u64 = 1 << 20;

    #[test]
    fn a_range_is_answered_with_the_bytes_it_names_and_never_more_than_a_slice() {
        // From a place on, as a video first asks: a slice's worth and no more.
        assert_eq!(
            slice(Some("bytes=0-"), 100 * MB, 4 * MB),
            Ok((0, 4 * MB - 1))
        );
        assert_eq!(
            slice(Some("bytes=4194304-"), 100 * MB, 4 * MB),
            Ok((4 * MB, 8 * MB - 1))
        );
        // Both ends named, and shorter than a slice: exactly those.
        assert_eq!(slice(Some("bytes=10-19"), 100, 4 * MB), Ok((10, 19)));
        assert_eq!(slice(Some("bytes=7-7"), 100, 4 * MB), Ok((7, 7)));
        // Both ends named, and longer: cut to a slice from its first byte.
        assert_eq!(slice(Some("bytes=10-99"), 100, 16), Ok((10, 25)));
        assert_eq!(slice(Some(" Bytes = 10 - 19 "), 100, 4 * MB), Ok((10, 19)));
    }

    #[test]
    fn the_last_slice_is_as_short_as_the_file_is() {
        assert_eq!(slice(Some("bytes=96-"), 100, 16), Ok((96, 99)));
        assert_eq!(slice(Some("bytes=96-200"), 100, 16), Ok((96, 99)));
        assert_eq!(slice(Some("bytes=99-"), 100, 16), Ok((99, 99)));
        // A file shorter than one slice is one answer.
        assert_eq!(slice(Some("bytes=0-"), 100, 4 * MB), Ok((0, 99)));
        // Past four gigabytes nothing wraps.
        let big = 5 * 1024 * MB + 3;
        assert_eq!(
            slice(Some("bytes=5368709120-"), big, 4 * MB),
            Ok((5 * 1024 * MB, big - 1))
        );
    }

    #[test]
    fn a_request_past_the_end_is_refused_as_past_it() {
        assert_eq!(slice(Some("bytes=100-"), 100, 16), Err(Refused::Past));
        assert_eq!(slice(Some("bytes=100-120"), 100, 16), Err(Refused::Past));
        assert_eq!(slice(Some("bytes=5000-"), 100, 16), Err(Refused::Past));
        assert_eq!(slice(Some("bytes=0-"), 0, 16), Err(Refused::Past));
        assert_eq!(slice(Some("bytes=-5"), 0, 16), Err(Refused::Past));
    }

    #[test]
    fn the_last_so_many_bytes_are_counted_from_the_end() {
        assert_eq!(slice(Some("bytes=-5"), 100, 16), Ok((95, 99)));
        // More than the file holds is the whole file, a slice of it at a time.
        assert_eq!(slice(Some("bytes=-500"), 100, 4 * MB), Ok((0, 99)));
        assert_eq!(slice(Some("bytes=-500"), 100, 16), Ok((0, 15)));
        // More than a slice: it begins where it was asked to and is cut to a slice.
        assert_eq!(slice(Some("bytes=-40"), 100, 16), Ok((60, 75)));
        assert_eq!(slice(Some("bytes=-0"), 100, 16), Err(Refused::Past));
    }

    #[test]
    fn a_request_with_no_range_is_refused_and_so_is_anything_that_is_not_one() {
        assert_eq!(slice(None, 100, 16), Err(Refused::NoRange));
        assert_eq!(slice(Some("bytes=0-1,5-6"), 100, 16), Err(Refused::Several));
        for not_one in [
            "",
            "bytes",
            "bytes=",
            "bytes=-",
            "bytes=5",
            "bytes=a-b",
            "bytes=+5-9",
            "bytes=9-5",
            "bytes=1.5-9",
            "pictures=0-9",
            "bytes=0-9-12",
        ] {
            assert_eq!(
                slice(Some(not_one), 100, 16),
                Err(Refused::Malformed),
                "{not_one}"
            );
        }
    }

    /// The numbers a request can name, each tried against a few files: whatever is answered
    /// lies inside the file, begins where it was asked to, and is no longer than a slice.
    #[test]
    fn every_answer_lies_inside_the_file_and_begins_where_it_was_asked_to() {
        for whole in [1u64, 2, 15, 16, 17, 100, 4 * MB, 4 * MB + 1] {
            for from in [0u64, 1, 14, 15, 16, 99, 4 * MB - 1, 4 * MB] {
                for most in [1u64, 16, 4 * MB] {
                    match slice(Some(&format!("bytes={from}-")), whole, most) {
                        Ok((first, last)) => {
                            assert_eq!(first, from);
                            assert!(last >= first && last < whole && last - first < most);
                            // Short only where the file ends.
                            assert!(last - first + 1 == most || last == whole - 1);
                        }
                        Err(why) => {
                            assert_eq!(why, Refused::Past);
                            assert!(from >= whole);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_tag_changes_with_the_length_and_with_the_moment_and_only_then() {
        let moment = UNIX_EPOCH + Duration::from_nanos(1_766_000_000_123_456_789);
        assert_eq!(tag(4096, moment), tag(4096, moment));
        assert_ne!(tag(4096, moment), tag(4097, moment));
        assert_ne!(
            tag(4096, moment),
            tag(4096, moment + Duration::from_nanos(100))
        );
        // A strong tag: quoted, and no W/ before it.
        assert!(tag(4096, moment).starts_with('"') && tag(4096, moment).ends_with('"'));
    }

    #[test]
    fn a_moment_is_written_as_an_answer_writes_it() {
        let at = |seconds| http_date(UNIX_EPOCH + Duration::from_secs(seconds));
        assert_eq!(at(0), "Thu, 01 Jan 1970 00:00:00 GMT");
        // The example of the HTTP specification itself.
        assert_eq!(at(784_111_777), "Sun, 06 Nov 1994 08:49:37 GMT");
        // A leap day, and the day after it.
        assert_eq!(at(1_709_208_000), "Thu, 29 Feb 2024 12:00:00 GMT");
        assert_eq!(at(1_709_251_200), "Fri, 01 Mar 2024 00:00:00 GMT");
        assert_eq!(at(1_798_761_599), "Thu, 31 Dec 2026 23:59:59 GMT");
    }

    #[test]
    fn an_address_names_a_number_and_nothing_else() {
        assert_eq!(number("/17"), Some(17));
        assert_eq!(number("/0"), Some(0));
        for not_one in [
            "",
            "/",
            "17",
            "/17/",
            "/17.mp4",
            "/../17",
            "/-1",
            "/1 7",
            "/C:/a.mp4",
        ] {
            assert_eq!(number(not_one), None, "{not_one}");
        }
    }

    /// A real file through the whole answer: the status, the range written, the bytes.
    #[test]
    fn an_answer_holds_exactly_the_bytes_it_says_and_says_which_file_they_are_of() {
        // Beside the test executable, inside the project, as every test's files are.
        let file = std::env::current_exe()
            .expect("the test executable")
            .with_file_name(format!("serve-test-{}.bin", std::process::id()));
        let bytes: Vec<u8> = (0..=255u8).cycle().take(1000).collect();
        std::fs::write(&file, &bytes).expect("a file to serve");
        let ask = |range: Option<&str>, address: &str| {
            let mut request = Request::builder().method("GET").uri(address);
            if let Some(range) = range {
                request = request.header("Range", range);
            }
            let found = file.clone();
            answer(
                &request.body(Vec::new()).expect("a request"),
                move |number| (number == 7).then(|| found.clone()),
                "http://tauri.localhost",
            )
        };
        let said = |answer: &Response<Vec<u8>>, name: &str| {
            answer
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .to_string()
        };
        let at = address(7, &file).expect("the file's address");
        let (place, its_version) = at.split_once('?').expect("an address with a version");
        assert_eq!(place, "http://video.localhost/7");
        assert!(its_version.starts_with("3e8-"), "{its_version}");
        let got = ask(Some("bytes=10-19"), &at);
        assert_eq!(got.status(), 206);
        assert_eq!(said(&got, "Content-Range"), "bytes 10-19/1000");
        assert_eq!(said(&got, "Content-Length"), "10");
        assert_eq!(got.body()[..], bytes[10..20]);
        assert_eq!(
            said(&got, "Access-Control-Allow-Origin"),
            "http://tauri.localhost"
        );
        // The tag is the address's version in quotes: a strong one.
        assert_eq!(said(&got, "ETag"), format!("\"{its_version}\""));
        assert!(said(&got, "Last-Modified").ends_with(" GMT"));
        let last = ask(Some("bytes=990-"), &at);
        assert_eq!(said(&last, "Content-Range"), "bytes 990-999/1000");
        assert_eq!(last.body()[..], bytes[990..]);
        // Refused, each in its own way, and never with a byte of the file.
        let nothing_of_it = |refused: &Response<Vec<u8>>, status: u16| {
            assert_eq!(
                (refused.status().as_u16(), refused.body().len() < 100),
                (status, true)
            );
            assert!(!refused.headers().contains_key("ETag"));
        };
        nothing_of_it(&ask(None, &at), 400);
        let past = ask(Some("bytes=1000-"), &at);
        assert_eq!(past.status(), 416);
        assert_eq!(said(&past, "Content-Range"), "bytes */1000");
        assert!(past.body().is_empty());
        // Another number, a path through the number, the number alone, another version.
        for other in [
            format!("http://video.localhost/8?{its_version}"),
            format!("http://video.localhost/7/../8?{its_version}"),
            place.to_string(),
            format!("{place}?3e8-1"),
        ] {
            nothing_of_it(&ask(Some("bytes=0-"), &other), 404);
        }
        // The file written again is another file: the address it had gets nothing of it, and
        // the address it has now is another one.
        std::fs::write(&file, &bytes[..999]).expect("the file written again");
        nothing_of_it(&ask(Some("bytes=10-19"), &at), 404);
        let now = address(7, &file).expect("the file's address");
        assert_ne!(now, at);
        assert_eq!(ask(Some("bytes=10-19"), &now).body()[..], bytes[10..20]);
        let _ = std::fs::remove_file(&file);
    }
}
