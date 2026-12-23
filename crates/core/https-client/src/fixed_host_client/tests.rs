// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The host of the build is asked through the proxy of the system. Its name is given to the proxy
//! and never looked up: a request is made only where the proxy is certain to be on this computer.

use super::FixedHostClient;
use crate::Request;
use crate::loopback_server::{
    FAR, LoopbackServer, Then, answer, is_beside_proxy, run, run_beside_proxy,
};

#[test]
fn host_of_the_build_through_a_proxy_that_is_no_server() {
    if is_beside_proxy() {
        let failure = run(async {
            let client = FixedHostClient::new("files.example.org").expect("a client");
            let reply = client.get(&Request::new("/books", FAR)).await;
            reply.map(|reply| reply.status())
        })
        .expect("a failure in time")
        .expect_err("the proxy is no server");
        assert!(
            failure.nothing_was_sent(),
            "{failure:?} must say that nothing was sent"
        );
        return;
    }

    let (asked, (passed, written)) = run(async {
        let proxy = LoopbackServer::start(answer("200 OK", b""), Then::AnswerNoTls).await;
        let test = "fixed_host_client::tests::host_of_the_build_through_a_proxy_that_is_no_server";
        let beside = run_beside_proxy(test, proxy.address).await;
        (proxy.requests(), beside)
    })
    .expect("an end in time");

    let tunnel = asked.first().map_or("", String::as_str);
    assert!(
        tunnel.starts_with("CONNECT files.example.org:443 "),
        "the proxy must be asked for a tunnel, got {asked:?}; the request wrote:\n{written}"
    );
    let inside = asked[1..].concat();
    assert!(
        inside.starts_with("\u{16}\u{3}") && !inside.contains("books"),
        "a TLS handshake must come through the tunnel and never the request, got {inside:?}"
    );
    assert!(passed, "the request beside the proxy failed:\n{written}");
}
