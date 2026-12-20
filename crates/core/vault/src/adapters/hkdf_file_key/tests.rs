// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Tests of the HKDF-SHA256 core and the file key derivation.

/// Decodes a hex string copied from RFC 5869 Appendix A into bytes.
fn decode_hex(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks(2)
        .map(|pair| {
            let pair = std::str::from_utf8(pair).expect("ASCII hex");
            u8::from_str_radix(pair, 16).expect("hex digit pair")
        })
        .collect()
}

/// RFC 5869 Appendix A.1 (Test Case 1): basic test case with SHA-256, L = 42.
#[test]
fn rfc5869_test_case_1_basic_sha256_matches_the_okm() {
    let ikm = decode_hex("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b");
    let salt = decode_hex("000102030405060708090a0b0c");
    let info = decode_hex("f0f1f2f3f4f5f6f7f8f9");
    let mut okm = [0_u8; 42];

    super::hkdf_sha256(&salt, &ikm, &info, &mut okm).expect("RFC 5869 A.1 derivation");

    assert_eq!(
        okm.as_slice(),
        decode_hex(concat!(
            "3cb25f25faacd57a90434f64d0362f2a",
            "2d2d0a90cf1a5a4c5db02d56ecc4c5bf",
            "34007208d5b887185865",
        ))
    );
}

/// RFC 5869 Appendix A.2 (Test Case 2): SHA-256 with longer inputs and outputs, L = 82.
#[test]
fn rfc5869_test_case_2_longer_inputs_and_outputs_match_the_okm() {
    let ikm = decode_hex(concat!(
        "000102030405060708090a0b0c0d0e0f",
        "101112131415161718191a1b1c1d1e1f",
        "202122232425262728292a2b2c2d2e2f",
        "303132333435363738393a3b3c3d3e3f",
        "404142434445464748494a4b4c4d4e4f",
    ));
    let salt = decode_hex(concat!(
        "606162636465666768696a6b6c6d6e6f",
        "707172737475767778797a7b7c7d7e7f",
        "808182838485868788898a8b8c8d8e8f",
        "909192939495969798999a9b9c9d9e9f",
        "a0a1a2a3a4a5a6a7a8a9aaabacadaeaf",
    ));
    let info = decode_hex(concat!(
        "b0b1b2b3b4b5b6b7b8b9babbbcbdbebf",
        "c0c1c2c3c4c5c6c7c8c9cacbcccdcecf",
        "d0d1d2d3d4d5d6d7d8d9dadbdcdddedf",
        "e0e1e2e3e4e5e6e7e8e9eaebecedeeef",
        "f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff",
    ));
    let mut okm = [0_u8; 82];

    super::hkdf_sha256(&salt, &ikm, &info, &mut okm).expect("RFC 5869 A.2 derivation");

    assert_eq!(
        okm.as_slice(),
        decode_hex(concat!(
            "b11e398dc80327a1c8e7f78c596a4934",
            "4f012eda2d4efad8a050cc4c19afa97c",
            "59045a99cac7827271cb41c65e590e09",
            "da3275600c2f09b8367793a9aca3db71",
            "cc30c58179ec3e87c14c01d5c1f3434f",
            "1d87",
        ))
    );
}

/// RFC 5869 Appendix A.3 (Test Case 3): SHA-256 with zero-length salt and info, L = 42.
#[test]
fn rfc5869_test_case_3_zero_length_salt_and_info_match_the_okm() {
    let ikm = decode_hex("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b");
    let mut okm = [0_u8; 42];

    super::hkdf_sha256(&[], &ikm, &[], &mut okm).expect("RFC 5869 A.3 derivation");

    assert_eq!(
        okm.as_slice(),
        decode_hex(concat!(
            "8da4e775a563c18f715f802a063c5a31",
            "b8a11f5c5ee1879ec3454e5f3c738d2d",
            "9d201395faa4b61a96c8",
        ))
    );
}
