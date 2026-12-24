// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A plain HTTP server on `127.0.0.1` for the tests, and the client, the time bound and the long
//! texts that they ask it with. It gives every request the same answer and writes down what each
//! connection asked. It runs on the runtime of its test, so it ends with it. It can also be a proxy
//! of the system: for that a test runs again in a program of its own, whose environment names it.

use std::env;
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use reqwest::{Client, Url};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Builder;
use tokio::time::error::Elapsed;
use tokio::time::{sleep, timeout};

use crate::client_rules::client_rules;

/// The longest that a test may take.
const BOUND: Duration = Duration::from_secs(3);

/// The longest that a test may take when it runs again beside a proxy, within [`BOUND`].
const BOUND_BESIDE_PROXY: Duration = Duration::from_millis(2_500);

/// The time that a server has to write down what is left of a program that has ended.
const SETTLING: Duration = Duration::from_millis(50);

/// The variable that tells a test that it runs again beside a proxy.
const BESIDE_PROXY: &str = "NOLISHIDO_TEST_BESIDE_PROXY";

/// The variables that say which proxy is used, each also read in lower case.
const PROXY_VARIABLES: [&str; 5] = [
    "ALL_PROXY",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "NO_PROXY",
    "REQUEST_METHOD",
];

/// The time between two looks at something that a test waits for.
pub(crate) const TICK: Duration = Duration::from_millis(5);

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

/// The characters that the text of a header of a payment may have.
const PAYMENT_CHARACTERS: &str =
    "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";

/// The characters that come just before and just after those of [`PAYMENT_CHARACTERS`] in ASCII,
/// and that the text of a header of a payment may not have.
pub(crate) const NEXT_TO_PAYMENT_CHARACTERS: &str = "*,.:<>@[`{";

/// A text of `length` characters, with every one of [`PAYMENT_CHARACTERS`] when they fit.
pub(crate) fn payment_text(length: usize) -> String {
    PAYMENT_CHARACTERS.chars().cycle().take(length).collect()
}

/// What a lookup does that blocks its thread, as the check of a certificate does, and how far it is.
#[derive(Default)]
pub(crate) struct BlockedLookup {
    begun: AtomicBool,
    released: AtomicBool,
    ended: AtomicBool,
}

impl BlockedLookup {
    /// Blocks this thread until [`Self::release`], and for two seconds when it does not come.
    pub(crate) fn block(&self) {
        self.begun.store(true, Ordering::SeqCst);
        let start = Instant::now();
        while !self.released.load(Ordering::SeqCst) && start.elapsed() < Duration::from_secs(2) {
            thread::sleep(TICK);
        }
        self.ended.store(true, Ordering::SeqCst);
    }

    pub(crate) fn release(&self) {
        self.released.store(true, Ordering::SeqCst);
    }

    pub(crate) fn has_begun(&self) -> bool {
        self.begun.load(Ordering::SeqCst)
    }

    pub(crate) fn has_ended(&self) -> bool {
        self.ended.load(Ordering::SeqCst)
    }

    /// Whether it has begun and has not ended.
    pub(crate) fn is_blocking(&self) -> bool {
        self.has_begun() && !self.has_ended()
    }
}

/// Whether this test runs again beside a proxy, which is then certain to be on this computer.
pub(crate) fn is_beside_proxy() -> bool {
    if env::var_os(BESIDE_PROXY).is_none() {
        return false;
    }
    let proxy = env::var("HTTPS_PROXY").expect("a proxy");
    assert!(
        proxy.starts_with("http://127.0.0.1:"),
        "{proxy} must be on this computer"
    );
    true
}

/// Runs only `test`, by its whole name, in a program of its own where `proxy` is the one that the
/// system has set. Gives whether it passed, and what it wrote. It is stopped when it takes longer
/// than [`BOUND_BESIDE_PROXY`].
pub(crate) async fn run_beside_proxy(test: &str, proxy: SocketAddr) -> (bool, String) {
    let mut command = Command::new(env::current_exe().expect("this program"));
    for variable in PROXY_VARIABLES {
        command.env_remove(variable);
        command.env_remove(variable.to_lowercase());
    }
    let mut child = command
        .args([test, "--exact"])
        .env(BESIDE_PROXY, "yes")
        .env("HTTPS_PROXY", format!("http://{proxy}"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("this program again");

    let start = Instant::now();
    while child.try_wait().expect("its state").is_none() {
        if start.elapsed() > BOUND_BESIDE_PROXY {
            child.kill().expect("its end");
            break;
        }
        sleep(TICK).await;
    }
    let ended = child.wait_with_output().expect("what it wrote");
    sleep(SETTLING).await;

    let written = [ended.stdout, ended.stderr].concat();
    let written = String::from_utf8_lossy(&written).into_owned();
    // A name that no test has would also end well, with none passed.
    let passed = ended.status.success() && written.contains("1 passed");
    (passed, written)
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
    /// It writes down each part of what comes next, and answers it with bytes that are no TLS.
    AnswerNoTls,
}

/// What each connection asked, in the order in which these came: the head of each request, and what
/// [`Then::AnswerNoTls`] writes down.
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

    /// The head of each request that it has seen, whatever its connection, and what was written down
    /// after it.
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
        let note = move |text| seen.lock().expect("what was seen")[connection].push(text);
        tokio::spawn(async move {
            while let Some(head) = read_head(&stream).await {
                note(head);
                answered(&stream, &answer, then, &note).await?;
            }
            Some(())
        });
    }
}

/// Writes `answer` and does `then`; none when the connection has to be closed.
async fn answered(
    stream: &TcpStream,
    answer: &[u8],
    then: Then,
    note: &(impl Fn(String) + Sync),
) -> Option<()> {
    write(stream, answer).await.ok()?;
    match then {
        Then::Close => None,
        Then::KeepOpen => Some(()),
        Then::SendByteEvery(wait) => loop {
            sleep(wait).await;
            write(stream, b"x").await.ok()?;
        },
        Then::AnswerNoTls => answer_no_tls(stream, note).await,
    }
}

/// Gives each part of what comes to `note` and answers it with bytes that are no TLS, until the
/// connection ends.
async fn answer_no_tls(stream: &TcpStream, note: &(impl Fn(String) + Sync)) -> Option<()> {
    let mut part = [0; 4_096];
    loop {
        let length = read(stream, &mut part).await?;
        note(String::from_utf8_lossy(&part[..length]).into_owned());
        write(stream, b"this is no TLS").await.ok()?;
    }
}

/// The head of the next request on `stream`, or none when it ends before.
async fn read_head(stream: &TcpStream) -> Option<String> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0];
        read(stream, &mut byte).await?;
        head.extend(byte);
    }
    String::from_utf8(head).ok()
}

/// How many bytes of `stream` are now at the start of `bytes`, or none when it has ended.
async fn read(stream: &TcpStream, bytes: &mut [u8]) -> Option<usize> {
    loop {
        stream.readable().await.ok()?;
        match stream.try_read(bytes) {
            Ok(0) => return None,
            Ok(length) => return Some(length),
            Err(error) if error.kind() == ErrorKind::WouldBlock => {}
            Err(_) => return None,
        }
    }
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
