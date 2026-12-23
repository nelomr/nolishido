// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A plain HTTP server on `127.0.0.1` for the tests, and the client and the time bound that they
//! ask it with. It gives every request the same answer and writes down what each connection asked.
//! It runs on the runtime of its test, so it ends with it.

use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::{Client, Url};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Builder;
use tokio::time::error::Elapsed;
use tokio::time::{sleep, timeout};

use crate::client_rules::client_rules;

/// The longest that a test may take.
const BOUND: Duration = Duration::from_secs(3);

/// A limit of time that is never over within a test.
pub(crate) const FAR: Duration = Duration::from_mins(1);

/// What `test` gives, or an error when it takes longer than [`BOUND`]. TLS has its provider, as in
/// an app.
pub(crate) fn run<T>(test: impl Future<Output = T>) -> Result<T, Elapsed> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime")
        .block_on(async { timeout(BOUND, test).await })
}

/// A client with the common rules, which reaches the server with no proxy and waits for a byte for
/// at most `stall`.
pub(crate) fn client(stall: Duration) -> Client {
    client_rules()
        .no_proxy()
        .read_timeout(stall)
        .build()
        .expect("a client")
}

/// The address of `path` on `server`, over plain HTTP.
pub(crate) fn url(server: SocketAddr, path: &str) -> Url {
    Url::parse(&format!("http://{server}{path}")).expect("an address")
}

/// The bytes of an answer: `head` is its status with its headers, which say the length of `body` or
/// say nothing of it.
pub(crate) fn answer(head: &str, body: &[u8]) -> Vec<u8> {
    [format!("HTTP/1.1 {head}\r\n\r\n").as_bytes(), body].concat()
}

/// What the server does on a connection after its answer.
#[derive(Clone, Copy)]
pub(crate) enum Then {
    /// It closes it.
    Close,
    /// It keeps it open and sends nothing more until another request comes on it.
    KeepOpen,
    /// It sends one more byte each time that this is over, with no end.
    SendByteEvery(Duration),
}

/// The heads of the requests of each connection, in the order in which these came.
type Seen = Arc<Mutex<Vec<Vec<String>>>>;

/// A server that listens for as long as the runtime that it was started on.
pub(crate) struct LoopbackServer {
    pub(crate) address: SocketAddr,
    seen: Seen,
}

impl LoopbackServer {
    /// The server that gives `answer` to every request and then does `then`.
    pub(crate) async fn start(answer: Vec<u8>, then: Then) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = listener.local_addr().expect("the address of the port");
        let seen = Seen::default();
        tokio::spawn(accept(listener, answer, then, Arc::clone(&seen)));
        Self { address, seen }
    }

    /// How many connections it has seen.
    pub(crate) fn connections(&self) -> usize {
        self.seen.lock().expect("what was seen").len()
    }

    /// The head of each request that it has seen, whatever its connection.
    pub(crate) fn requests(&self) -> Vec<String> {
        self.seen.lock().expect("what was seen").concat()
    }
}

/// Serves each connection to `listener` at the same time as the others.
async fn accept(listener: TcpListener, answer: Vec<u8>, then: Then, seen: Seen) {
    while let Ok((stream, _)) = listener.accept().await {
        let connection = {
            let mut seen = seen.lock().expect("what was seen");
            seen.push(Vec::new());
            seen.len() - 1
        };
        let (answer, seen) = (answer.clone(), Arc::clone(&seen));
        tokio::spawn(async move {
            while let Some(head) = read_head(&stream).await {
                seen.lock().expect("what was seen")[connection].push(head);
                answered(&stream, &answer, then).await?;
            }
            Some(())
        });
    }
}

/// Writes `answer` and does `then`; none when the connection has to be closed.
async fn answered(stream: &TcpStream, answer: &[u8], then: Then) -> Option<()> {
    write(stream, answer).await.ok()?;
    match then {
        Then::Close => None,
        Then::KeepOpen => Some(()),
        Then::SendByteEvery(wait) => loop {
            sleep(wait).await;
            write(stream, b"x").await.ok()?;
        },
    }
}

/// The head of the next request on `stream`, or none when it ends before.
async fn read_head(stream: &TcpStream) -> Option<String> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        stream.readable().await.ok()?;
        match stream.try_read(&mut byte) {
            Ok(1) => head.push(byte[0]),
            Err(error) if error.kind() == ErrorKind::WouldBlock => {}
            _ => return None,
        }
    }
    String::from_utf8(head).ok()
}

/// Writes all of `bytes` on `stream`.
async fn write(stream: &TcpStream, mut bytes: &[u8]) -> io::Result<()> {
    while !bytes.is_empty() {
        stream.writable().await?;
        match stream.try_write(bytes) {
            Ok(written) => bytes = &bytes[written..],
            Err(error) if error.kind() == ErrorKind::WouldBlock => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
