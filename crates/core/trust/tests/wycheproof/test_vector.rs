// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The one test-vector type every Wycheproof vector is mapped into (anti-corruption layer). No vector is excluded: `valid` is
//! accepted and `invalid` refused; Ed25519 `acceptable` with `SmallOrderPublicKey` is refused;
//! Ed25519 `acceptable` with `MixedOrderPublicKey` takes its recorded outcome; ML-DSA-65 with a
//! non-empty `ctx` is refused whatever its result. Fail closed: any vector the mapping does not
//! name, a mixed-order vector with no recorded outcome, a recorded outcome with no vector, or a file
//! whose vectors are not its declared number of tests fails the mapping.

use std::collections::BTreeMap;

use nolishido_trust::AlgorithmId;

use crate::lowercase_hex::bytes_from_hex;
use crate::recorded_outcomes::recorded_outcomes;
use crate::wycheproof_files::{
    ED25519_FILE, Ed25519Group, ML_DSA_65_FILE, MlDsa65Group, VectorFile, WycheproofTest,
    read_vector_file,
};

/// The mapping rule that gave a vector its expected outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappingRule {
    /// `valid` accepted, `invalid` refused.
    WycheproofResult,
    /// Ed25519 `acceptable` with `SmallOrderPublicKey`: refused by the key policy.
    SmallOrderPublicKey,
    /// Ed25519 `acceptable` with `MixedOrderPublicKey`: the recorded outcome.
    MixedOrderPublicKey,
    /// ML-DSA-65 with a non-empty `ctx`: refused, the verifier binds the empty context.
    NonEmptyContext,
}

/// One signature check over a raw message and its expected outcome.
pub struct TestVector {
    pub id: String,
    pub tc_id: u32,
    pub comment: String,
    pub alg: AlgorithmId,
    pub public_key: Vec<u8>,
    pub message: Vec<u8>,
    pub signature: Vec<u8>,
    pub rule: MappingRule,
    pub accepted: bool,
}

type Mapping = (MappingRule, bool);

/// Every pinned Wycheproof Ed25519 and ML-DSA-65 vector as a test vector.
pub fn wycheproof_vectors() -> Result<Vec<TestVector>, String> {
    let mut recorded = recorded_outcomes()?;
    let mut vectors = ed25519_vectors(&mut recorded)?;
    if !recorded.is_empty() {
        let tc_ids: Vec<&u32> = recorded.keys().collect();
        return Err(format!(
            "recorded mixed-order outcomes with no vector (tcId): {tc_ids:?}"
        ));
    }
    vectors.extend(ml_dsa_65_vectors()?);
    Ok(vectors)
}

fn ed25519_vectors(recorded: &mut BTreeMap<u32, bool>) -> Result<Vec<TestVector>, String> {
    let file: VectorFile<Ed25519Group> = read_vector_file(ED25519_FILE)?;
    expect_algorithm(&file, ED25519_FILE, "EDDSA")?;
    let mut vectors = Vec::new();
    for group in &file.test_groups {
        if group.group_type != "EddsaVerify" || group.public_key.curve != "edwards25519" {
            return Err(format!(
                "{ED25519_FILE}: group {} over {} is not an Ed25519 verify group",
                group.group_type, group.public_key.curve
            ));
        }
        let public_key = bytes_from_hex(&group.public_key.pk)?;
        for test in &group.tests {
            let mapping = ed25519_mapping(test, recorded)?;
            vectors.push(test_vector(
                AlgorithmId::Ed25519,
                &public_key,
                test,
                mapping,
            )?);
        }
    }
    expect_count(&file, ED25519_FILE, vectors.len())?;
    Ok(vectors)
}

fn ml_dsa_65_vectors() -> Result<Vec<TestVector>, String> {
    let file: VectorFile<MlDsa65Group> = read_vector_file(ML_DSA_65_FILE)?;
    expect_algorithm(&file, ML_DSA_65_FILE, "ML-DSA-65")?;
    let mut vectors = Vec::new();
    for group in &file.test_groups {
        if group.group_type != "MlDsaVerify" {
            return Err(format!(
                "{ML_DSA_65_FILE}: group {} is not an ML-DSA verify group",
                group.group_type
            ));
        }
        let public_key = bytes_from_hex(&group.public_key)?;
        for test in &group.tests {
            let mapping = ml_dsa_65_mapping(test)?;
            vectors.push(test_vector(
                AlgorithmId::MlDsa65,
                &public_key,
                test,
                mapping,
            )?);
        }
    }
    expect_count(&file, ML_DSA_65_FILE, vectors.len())?;
    Ok(vectors)
}

fn ed25519_mapping(
    test: &WycheproofTest,
    recorded: &mut BTreeMap<u32, bool>,
) -> Result<Mapping, String> {
    if test.ctx.is_some() {
        return Err(format!("Ed25519 tcId {} carries a context", test.tc_id));
    }
    if test.result != "acceptable" {
        return result_mapping(test, ED25519_FILE);
    }
    let has_flag = |flag: &str| test.flags.iter().any(|carried| carried == flag);
    match (
        has_flag("SmallOrderPublicKey"),
        has_flag("MixedOrderPublicKey"),
    ) {
        (true, false) => Ok((MappingRule::SmallOrderPublicKey, false)),
        (false, true) => recorded
            .remove(&test.tc_id)
            .map(|accepted| (MappingRule::MixedOrderPublicKey, accepted))
            .ok_or_else(|| {
                format!(
                    "mixed-order Ed25519 tcId {} has no recorded outcome",
                    test.tc_id
                )
            }),
        _ => Err(format!(
            "acceptable Ed25519 tcId {} carries {:?}, not exactly one order flag",
            test.tc_id, test.flags
        )),
    }
}

fn ml_dsa_65_mapping(test: &WycheproofTest) -> Result<Mapping, String> {
    if test.ctx.as_deref().is_some_and(|ctx| !ctx.is_empty()) {
        return Ok((MappingRule::NonEmptyContext, false));
    }
    result_mapping(test, ML_DSA_65_FILE)
}

fn result_mapping(test: &WycheproofTest, file: &str) -> Result<Mapping, String> {
    match test.result.as_str() {
        "valid" => Ok((MappingRule::WycheproofResult, true)),
        "invalid" => Ok((MappingRule::WycheproofResult, false)),
        other => Err(format!(
            "{file}: tcId {} result {other:?} has no mapping",
            test.tc_id
        )),
    }
}

fn test_vector(
    alg: AlgorithmId,
    public_key: &[u8],
    test: &WycheproofTest,
    (rule, accepted): Mapping,
) -> Result<TestVector, String> {
    let wire_id = match alg {
        AlgorithmId::Ed25519 => "ed25519",
        AlgorithmId::MlDsa65 => "ml-dsa-65",
        _ => return Err(format!("no wire id for {alg:?}")),
    };
    Ok(TestVector {
        id: format!("{wire_id}-tc-{}", test.tc_id),
        tc_id: test.tc_id,
        comment: test.comment.clone(),
        alg,
        public_key: public_key.to_vec(),
        message: bytes_from_hex(&test.msg)?,
        signature: bytes_from_hex(&test.sig)?,
        rule,
        accepted,
    })
}

fn expect_algorithm<G>(file: &VectorFile<G>, name: &str, algorithm: &str) -> Result<(), String> {
    if file.algorithm == algorithm {
        Ok(())
    } else {
        Err(format!(
            "{name}: algorithm {} is not {algorithm}",
            file.algorithm
        ))
    }
}

fn expect_count<G>(file: &VectorFile<G>, name: &str, read: usize) -> Result<(), String> {
    if file.number_of_tests == read {
        Ok(())
    } else {
        Err(format!(
            "{name}: read {read} vectors, the file declares {}",
            file.number_of_tests
        ))
    }
}
