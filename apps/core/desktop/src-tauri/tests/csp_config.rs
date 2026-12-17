// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Content security policy of the neutral shell, read from its real `tauri.conf.json`.
//!
//! Tauri accepts `app.security.csp` and `app.security.devCsp` either as one policy string or as an
//! object mapping each directive to a source string or a list of sources (tauri-utils `Csp`). Both
//! shapes are parsed into directives, so the assertions look at the sources of one directive only.
//! Tauri adds nonce and hash sources at compile time; these tests check the configured policy.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use serde_json::Value;

type TestResult = Result<(), Box<dyn Error>>;
type Directives = BTreeMap<String, Vec<String>>;

/// Reads the `app.security` object of this app's `tauri.conf.json`.
fn security_config() -> Result<Value, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    let config: Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    Ok(config["app"]["security"].clone())
}

fn sources_of(value: &str) -> Vec<String> {
    value.split_whitespace().map(str::to_owned).collect()
}

fn parse_policy_string(policy: &str) -> Directives {
    policy
        .split(';')
        .filter_map(|directive| {
            let mut tokens = directive.split_whitespace();
            let name = tokens.next()?.to_ascii_lowercase();
            Some((name, tokens.map(str::to_owned).collect()))
        })
        .collect()
}

fn parse_directive_sources(value: &Value) -> Vec<String> {
    match value {
        Value::String(inline) => sources_of(inline),
        Value::Array(list) => list
            .iter()
            .filter_map(Value::as_str)
            .flat_map(sources_of)
            .collect(),
        _ => Vec::new(),
    }
}

/// Parses a policy in either accepted shape; `None` when the key is absent or has another shape.
fn parse_policy(value: &Value) -> Option<Directives> {
    match value {
        Value::String(policy) => Some(parse_policy_string(policy)),
        Value::Object(map) => Some(
            map.iter()
                .map(|(name, sources)| {
                    (name.to_ascii_lowercase(), parse_directive_sources(sources))
                })
                .collect(),
        ),
        _ => None,
    }
}

fn policy(key: &str) -> Result<Directives, Box<dyn Error>> {
    let security = security_config()?;
    let parsed = parse_policy(&security[key]);
    assert!(
        parsed.is_some(),
        "app.security.{key} must be a policy string or a directive map, found {}",
        security[key]
    );
    Ok(parsed.unwrap_or_default())
}

fn script_sources(directives: &Directives) -> Option<&[String]> {
    directives.get("script-src").map(Vec::as_slice)
}

/// A source is non-remote only when it is a quoted keyword, nonce or hash; schemes, hosts and `*` are remote.
fn is_remote_source(source: &str) -> bool {
    !source.starts_with('\'')
}

/// `script-src` is exactly `'self'`, and the element and attribute variants never allow a remote source.
fn assert_scripts_stay_local(directives: &Directives) {
    assert_eq!(
        script_sources(directives),
        Some(["'self'".to_owned()].as_slice())
    );
    for name in ["script-src-elem", "script-src-attr"] {
        let remote: Vec<&String> = directives
            .get(name)
            .into_iter()
            .flatten()
            .filter(|source| is_remote_source(source))
            .collect();
        assert!(
            remote.is_empty(),
            "{name} allows remote sources: {remote:?}"
        );
    }
}

fn directives_allowing_eval(directives: &Directives) -> Vec<&str> {
    directives
        .iter()
        .filter(|(_, sources)| {
            sources
                .iter()
                .any(|s| s.eq_ignore_ascii_case("'unsafe-eval'"))
        })
        .map(|(name, _)| name.as_str())
        .collect()
}

#[test]
fn remote_script_is_blocked_by_csp() -> TestResult {
    let csp = policy("csp")?;
    assert_scripts_stay_local(&csp);
    assert_eq!(
        csp.get("object-src").map(Vec::as_slice),
        Some(["'none'".to_owned()].as_slice())
    );
    Ok(())
}

#[test]
fn eval_is_blocked_by_csp() -> TestResult {
    let csp = policy("csp")?;
    assert_eq!(directives_allowing_eval(&csp), Vec::<&str>::new());
    Ok(())
}

#[test]
fn remote_script_is_blocked_by_dev_csp() -> TestResult {
    let dev_csp = policy("devCsp")?;
    assert_scripts_stay_local(&dev_csp);
    Ok(())
}

#[test]
fn eval_is_blocked_by_dev_csp() -> TestResult {
    let dev_csp = policy("devCsp")?;
    assert_eq!(directives_allowing_eval(&dev_csp), Vec::<&str>::new());
    Ok(())
}
