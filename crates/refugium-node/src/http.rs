//! The HTTP/1.1 JSON-RPC 1.0 client on `std::net::TcpStream` (UI §4.2.1:
//! JSON-RPC 1.0 requests with no `jsonrpc` member; every reply's body read
//! first, at any HTTP status; a 10-second connect timeout and no read
//! timeout). No `jsonrpc` or `corepc` crate (plan lane D23).

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::num::IntErrorKind;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;
use serde_json::value::RawValue;

use crate::cookie::{self, Cookie};
use crate::core::{CallResult, Core, Failure, Method};
use crate::node::NodeValues;

/// Every connection's connect timeout (UI §4.2.1).
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The longest reply body read, in bytes: 64 MiB, far above any reply the
/// round reads (FOLLOWUPS `gui-d23-2-whole-diff-deferred-minors` M-1). A
/// longer body, by its Content-Length, its chunks or its bytes, is a body
/// that is not a JSON-RPC reply: `Failure::Http` with the reply's status.
pub const MAX_BODY: usize = 64 * 1024 * 1024;

/// The longest reply line read (the status line, a header line, a chunk-size
/// line), in bytes with its newline: 64 KiB (FOLLOWUPS
/// `fix-http-cap-whole-diff-deferred-minors` M-1). A line that reaches it
/// with no newline is refused: a status line is no reply, any later line a
/// body that is not a JSON-RPC reply (`Failure::Http` with the status).
pub const MAX_LINE: u64 = 64 * 1024;

/// How a value signs its requests.
#[derive(Clone, Debug)]
enum Signing {
    /// A Connect: the cookie [`Core::read_cookie`] read, once.
    Connect(Option<Cookie>),
    /// Any other job: the file read again before every request, and the
    /// request sent only when it holds exactly this cookie.
    Job(Cookie),
}

/// Bitcoin Core at 127.0.0.1, over HTTP.
#[derive(Debug)]
pub struct HttpCore {
    port: u16,
    cookie_file: PathBuf,
    signing: Signing,
    connect_timeout: Duration,
    next_id: u64,
    last_read_timeout: Option<Option<Duration>>,
}

impl HttpCore {
    /// The client one job uses, from the values it uses.
    pub fn new(values: &NodeValues) -> Self {
        HttpCore {
            port: values.port,
            cookie_file: values.cookie_file.clone(),
            signing: match &values.connect_cookie {
                None => Signing::Connect(None),
                Some(c) => Signing::Job(c.clone()),
            },
            connect_timeout: CONNECT_TIMEOUT,
            next_id: 1,
            last_read_timeout: None,
        }
    }

    /// The connect timeout every connection is opened with.
    pub fn connect_timeout(&self) -> Duration {
        self.connect_timeout
    }

    /// The read timeout of the stream the latest request was sent on, as the
    /// stream reported it (`None` before any request was sent).
    pub fn last_read_timeout(&self) -> Option<Option<Duration>> {
        self.last_read_timeout
    }

    /// The cookie to sign the next request with (rows R12 and R13).
    fn cookie_for_request(&self) -> Result<Cookie, Failure> {
        match &self.signing {
            Signing::Connect(Some(c)) => Ok(c.clone()),
            Signing::Connect(None) => Err(Failure::CookieUnreadable),
            Signing::Job(expected) => {
                let now = cookie::read(&self.cookie_file).map_err(|_| Failure::CookieUnreadable)?;
                if &now == expected {
                    Ok(now)
                } else {
                    Err(Failure::CookieChanged)
                }
            }
        }
    }

    fn post(
        &mut self,
        path: &str,
        body: &[u8],
        cookie: &Cookie,
    ) -> Result<(u16, Vec<u8>), Failure> {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let mut stream = TcpStream::connect_timeout(&addr, self.connect_timeout)
            .map_err(|_| Failure::NoReply)?;
        // No read timeout: Refugium waits as long as a call runs.
        stream
            .set_read_timeout(None)
            .map_err(|_| Failure::NoReply)?;
        self.last_read_timeout = stream.read_timeout().ok();
        let head = format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Basic {auth}\r\n\
             Content-Type: application/json\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n",
            port = self.port,
            auth = base64(cookie.text().as_bytes()),
            len = body.len(),
        );
        stream
            .write_all(head.as_bytes())
            .and_then(|()| stream.write_all(body))
            .and_then(|()| stream.flush())
            .map_err(|_| Failure::NoReply)?;
        read_reply(stream)
    }
}

/// Read one HTTP reply: its status and body. No status line is no reply.
fn read_reply(stream: TcpStream) -> Result<(u16, Vec<u8>), Failure> {
    let mut r = BufReader::new(stream);
    let mut line = String::new();
    // A status line over MAX_LINE has no status: no reply.
    if read_line(&mut r, &mut line, Failure::NoReply)? == 0 {
        return Err(Failure::NoReply);
    }
    let status = line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or(Failure::NoReply)?;
    let mut length: Option<usize> = None;
    let mut chunked = false;
    loop {
        let mut h = String::new();
        if read_line(&mut r, &mut h, Failure::Http { status })? == 0 {
            return Err(Failure::NoReply);
        }
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((name, value)) = h.split_once(':') {
            let value = value.trim();
            if name.eq_ignore_ascii_case("content-length") {
                // A length too large for usize is over the cap.
                length = match value.parse::<usize>() {
                    Ok(n) => Some(n),
                    Err(e) if *e.kind() == IntErrorKind::PosOverflow => Some(usize::MAX),
                    Err(_) => None,
                };
            } else if name.eq_ignore_ascii_case("transfer-encoding")
                && value.eq_ignore_ascii_case("chunked")
            {
                chunked = true;
            }
        }
    }
    // Never sized from a header: memory follows the bytes received, and a
    // body over MAX_BODY is refused before it is read.
    let over_cap = || Failure::Http { status };
    let mut body = Vec::new();
    if chunked {
        loop {
            let mut size = String::new();
            read_line(&mut r, &mut size, over_cap())?;
            let n = match usize::from_str_radix(size.trim().split(';').next().unwrap_or("0"), 16) {
                Ok(n) => n,
                Err(e) if *e.kind() == IntErrorKind::PosOverflow => return Err(over_cap()),
                Err(_) => return Err(Failure::NoReply),
            };
            match body.len().checked_add(n) {
                Some(total) if total <= MAX_BODY => {}
                _ => return Err(over_cap()),
            }
            read_exactly(&mut r, &mut body, n)?;
            // The chunk's CRLF (n + 2 bytes in all, never allocated as one).
            let mut crlf = [0; 2];
            r.read_exact(&mut crlf).map_err(|_| Failure::NoReply)?;
            if n == 0 {
                break;
            }
        }
    } else if let Some(n) = length {
        if n > MAX_BODY {
            return Err(over_cap());
        }
        read_exactly(&mut r, &mut body, n)?;
    } else {
        let limit = u64::try_from(MAX_BODY)
            .ok()
            .and_then(|m| m.checked_add(1))
            .ok_or_else(over_cap)?;
        (&mut r)
            .take(limit)
            .read_to_end(&mut body)
            .map_err(|_| Failure::NoReply)?;
        if body.len() > MAX_BODY {
            return Err(over_cap());
        }
    }
    Ok((status, body))
}

/// Append one line of at most [`MAX_LINE`] bytes, its newline included, to
/// `line`, returning how many bytes were read (0 at end of stream). A line
/// that reaches MAX_LINE bytes with no newline is `over`, and nothing more of
/// it is read.
fn read_line<R: BufRead>(r: &mut R, line: &mut String, over: Failure) -> Result<usize, Failure> {
    let n = r
        .take(MAX_LINE)
        .read_line(line)
        .map_err(|_| Failure::NoReply)?;
    if !line.ends_with('\n') && u64::try_from(n).is_ok_and(|n| n >= MAX_LINE) {
        return Err(over);
    }
    Ok(n)
}

/// Append exactly `n` more bytes from `r` to `body`, growing it only as they
/// arrive; fewer than `n` before the connection closes is no reply.
fn read_exactly<R: Read>(r: &mut R, body: &mut Vec<u8>, n: usize) -> Result<(), Failure> {
    let want = u64::try_from(n).map_err(|_| Failure::NoReply)?;
    let got = r
        .take(want)
        .read_to_end(body)
        .map_err(|_| Failure::NoReply)?;
    if got == n {
        Ok(())
    } else {
        Err(Failure::NoReply)
    }
}

/// Classify a reply by its body first: a JSON-RPC reply with a non-null
/// `error` is that error whatever the status; one with a null `error` is its
/// result; any other body is the HTTP status.
pub fn classify_body(status: u16, body: &[u8]) -> CallResult {
    let not_rpc = Failure::Http { status };
    let Ok(text) = std::str::from_utf8(body) else {
        return Err(not_rpc);
    };
    // The members as Core sent them: the result stays its own JSON text.
    let Ok(members) = serde_json::from_str::<HashMap<String, Box<RawValue>>>(text) else {
        return Err(not_rpc);
    };
    let (Some(result), Some(error)) = (members.get("result"), members.get("error")) else {
        return Err(not_rpc);
    };
    let Ok(error) = serde_json::from_str::<Value>(error.get()) else {
        return Err(not_rpc);
    };
    if error.is_null() {
        return Ok(result.clone());
    }
    match (
        error.get("code").and_then(Value::as_i64),
        error.get("message"),
    ) {
        (Some(code), Some(Value::String(message))) => Err(Failure::Rpc {
            code,
            message: message.clone(),
        }),
        _ => Err(not_rpc),
    }
}

/// Percent-encode a wallet name for its URL path.
fn wallet_path(name: &str) -> String {
    let mut out = String::from("/wallet/");
    for b in name.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Standard base64 with padding (the `Authorization: Basic` value).
fn base64(input: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        let sym = |shift: u32| char::from(A[((n >> shift) & 63) as usize]);
        out.push(sym(18));
        out.push(sym(12));
        out.push(if chunk.len() > 1 { sym(6) } else { '=' });
        out.push(if chunk.len() > 2 { sym(0) } else { '=' });
    }
    out
}

impl Core for HttpCore {
    fn read_cookie(&mut self) -> Result<Cookie, Failure> {
        match &self.signing {
            Signing::Job(c) => Ok(c.clone()),
            Signing::Connect(_) => {
                let c = cookie::read(&self.cookie_file).map_err(|_| Failure::CookieUnreadable)?;
                self.signing = Signing::Connect(Some(c.clone()));
                Ok(c)
            }
        }
    }

    fn call(&mut self, wallet: Option<&str>, method: Method, params: Vec<Value>) -> CallResult {
        self.send(wallet, method, Value::Array(params))
    }

    fn call_named(
        &mut self,
        wallet: Option<&str>,
        method: Method,
        params: serde_json::Map<String, Value>,
    ) -> CallResult {
        self.send(wallet, method, Value::Object(params))
    }

    fn check_cookie(&mut self) -> Result<(), Failure> {
        self.cookie_for_request().map(|_| ())
    }
}

impl HttpCore {
    /// One JSON-RPC 1.0 request, its `params` an array or an object.
    fn send(&mut self, wallet: Option<&str>, method: Method, params: Value) -> CallResult {
        let cookie = self.cookie_for_request()?;
        let id = self.next_id;
        self.next_id += 1;
        let body = serde_json::json!({ "method": method.name(), "params": params, "id": id });
        let path = wallet.map_or_else(|| "/".to_owned(), wallet_path);
        let (status, reply) = self.post(&path, body.to_string().as_bytes(), &cookie)?;
        classify_body(status, &reply)
    }
}

/// The production factory: an [`HttpCore`] per job.
pub fn factory() -> impl Fn(&NodeValues) -> Box<dyn Core + Send> + 'static {
    |v: &NodeValues| -> Box<dyn Core + Send> { Box::new(HttpCore::new(v)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc4648() {
        for (i, o) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(i.as_bytes()), o);
        }
    }

    #[test]
    fn wallet_names_are_percent_encoded() {
        assert_eq!(wallet_path("refugium-ab12"), "/wallet/refugium-ab12");
        assert_eq!(wallet_path("a b/c"), "/wallet/a%20b%2Fc");
    }
}
