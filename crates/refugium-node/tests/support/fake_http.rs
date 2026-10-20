//! A fake HTTP server for refugium-node's tests (plan lane D23, "Test
//! seams"): it answers each request with the next scripted status and body,
//! in order, and records each request it receives. With no answer left it
//! records the request and closes the connection without a reply.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};

/// One scripted answer.
pub enum Answer {
    /// A JSON-RPC result (HTTP 200).
    Result(Value),
    /// A JSON-RPC error in the body, at this HTTP status.
    RpcError {
        status: u16,
        code: i64,
        message: String,
    },
    /// This status and body, as given (not a JSON-RPC reply).
    Raw { status: u16, body: String },
    /// Close the connection before any reply.
    Close,
    /// Wait, then answer.
    After(Duration, Box<Answer>),
}

impl Answer {
    pub fn result(v: Value) -> Answer {
        Answer::Result(v)
    }
    pub fn rpc_error(status: u16, code: i64, message: &str) -> Answer {
        Answer::RpcError {
            status,
            code,
            message: message.to_owned(),
        }
    }
    pub fn raw(status: u16, body: &str) -> Answer {
        Answer::Raw {
            status,
            body: body.to_owned(),
        }
    }
    pub fn after(d: Duration, a: Answer) -> Answer {
        Answer::After(d, Box::new(a))
    }
}

/// One request as received.
#[derive(Clone, Debug)]
pub struct Request {
    pub path: String,
    pub authorization: Option<String>,
    pub body: String,
}

impl Request {
    pub fn json(&self) -> Option<Value> {
        serde_json::from_str(&self.body).ok()
    }
    /// The JSON-RPC method, or "" when the body has none.
    pub fn method(&self) -> String {
        self.json()
            .and_then(|v| v.get("method").and_then(Value::as_str).map(str::to_owned))
            .unwrap_or_default()
    }
}

#[derive(Default)]
struct State {
    answers: VecDeque<Answer>,
    requests: Vec<Request>,
}

pub struct FakeHttp {
    port: u16,
    state: Arc<Mutex<State>>,
    stopped: Arc<AtomicBool>,
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        401 => "Unauthorized",
        404 => "Not Found",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Status",
    }
}

fn read_request(stream: &TcpStream) -> Option<Request> {
    let mut r = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    if r.read_line(&mut line).ok()? == 0 {
        return None;
    }
    let path = line.split_whitespace().nth(1)?.to_owned();
    let mut length = 0usize;
    let mut authorization = None;
    loop {
        let mut h = String::new();
        r.read_line(&mut h).ok()?;
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        let (name, value) = h.split_once(':')?;
        let value = value.trim().to_owned();
        if name.eq_ignore_ascii_case("content-length") {
            length = value.parse().ok()?;
        } else if name.eq_ignore_ascii_case("authorization") {
            authorization = Some(value);
        }
    }
    let mut body = vec![0; length];
    r.read_exact(&mut body).ok()?;
    Some(Request {
        path,
        authorization,
        body: String::from_utf8(body).ok()?,
    })
}

fn respond(mut stream: TcpStream, answer: Answer, id: Value) {
    let (status, body) = match answer {
        Answer::Result(v) => (
            200,
            json!({"result": v, "error": null, "id": id}).to_string(),
        ),
        Answer::RpcError {
            status,
            code,
            message,
        } => (
            status,
            json!({"result": null, "error": {"code": code, "message": message}, "id": id})
                .to_string(),
        ),
        Answer::Raw { status, body } => (status, body),
        Answer::Close => return,
        Answer::After(d, a) => {
            std::thread::sleep(d);
            return respond(stream, *a, id);
        }
    };
    let head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        reason(status),
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

impl FakeHttp {
    pub fn start() -> FakeHttp {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(Mutex::new(State::default()));
        let stopped = Arc::new(AtomicBool::new(false));
        let (st, stop) = (state.clone(), stopped.clone());
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = conn else { continue };
                let st = st.clone();
                std::thread::spawn(move || {
                    let Some(req) = read_request(&stream) else {
                        return;
                    };
                    let id = req
                        .json()
                        .and_then(|v| v.get("id").cloned())
                        .unwrap_or(Value::Null);
                    let answer = {
                        let mut s = st.lock().unwrap();
                        s.requests.push(req);
                        s.answers.pop_front()
                    };
                    match answer {
                        Some(a) => respond(stream, a, id),
                        None => drop(stream),
                    }
                });
            }
        });
        FakeHttp {
            port,
            state,
            stopped,
        }
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn push(&self, a: Answer) {
        self.state.lock().unwrap().answers.push_back(a);
    }

    pub fn requests(&self) -> Vec<Request> {
        self.state.lock().unwrap().requests.clone()
    }

    pub fn count(&self) -> usize {
        self.state.lock().unwrap().requests.len()
    }

    /// Close the listener: from now on a connection is refused.
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        // Wake the accept loop so it sees the flag and drops the listener.
        let _ = TcpStream::connect(("127.0.0.1", self.port));
        // Wait until the port refuses.
        for _ in 0..200 {
            if TcpStream::connect(("127.0.0.1", self.port)).is_err() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the fake server's port still accepts");
    }
}
