// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What a plan shows and why one is refused, in forms that tests compare.

use std::collections::BTreeMap;
use std::sync::Arc;

use nolishido_engine::{Engine, Plan, PlanRefusal, PlanRequest};
use nolishido_pack::VerifiedPack;

/// The code of a refusal and the input it names.
pub type Refused = (&'static str, Option<String>);

/// The refusal as `code`, which names `input`.
pub fn refused_for<T>(code: &'static str, input: &str) -> Result<T, Refused> {
    Err((code, Some(input.to_owned())))
}

/// The code of `refusal` and the input it names.
pub fn refused(refusal: &PlanRefusal) -> Refused {
    (refusal.code(), refusal.input().map(str::to_owned))
}

/// The values `given`, by input name.
pub fn values(given: &[(&str, &str)]) -> BTreeMap<String, String> {
    given
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

/// The plan that `engine` makes in `en` of the type `type_id` of `pack` with the values `given`.
pub fn plan(
    engine: &Engine,
    pack: &Arc<VerifiedPack>,
    type_id: &str,
    given: &[(&str, &str)],
) -> Result<Plan, Refused> {
    engine
        .plan(pack, &PlanRequest::new(type_id, "en", &values(given)))
        .map_err(|refusal| refused(&refusal))
}

/// Whether a plan is made, as [`plan`] makes it, without what it shows.
pub fn verdict(
    engine: &Engine,
    pack: &Arc<VerifiedPack>,
    type_id: &str,
    given: &[(&str, &str)],
) -> Result<(), Refused> {
    plan(engine, pack, type_id, given).map(|_| ())
}

/// A value of a plan: the name and the description of its input, the value as given, the text that is sent
/// and the name that stands for it.
pub type ShownValue<'p> = (&'p str, &'p str, &'p str, Option<&'p str>, Option<&'p str>);

/// An input of a plan that was not given: its name, its description and what is taken for it.
pub type ShownLeftOut<'p> = (&'p str, &'p str, Option<&'p str>);

/// All that a plan shows but its cost.
#[derive(Debug, PartialEq, Eq)]
pub struct Shown<'p> {
    pub publisher: &'p str,
    pub pack: &'p str,
    pub version: u64,
    pub language: &'p str,
    pub type_id: &'p str,
    pub title: &'p str,
    pub scope: Option<&'p str>,
    pub route: &'p str,
    pub host: &'p str,
    pub address: &'p str,
    pub values: Vec<ShownValue<'p>>,
    pub left_out: Vec<ShownLeftOut<'p>>,
}

/// What `plan` shows.
pub fn shown(plan: &Plan) -> Shown<'_> {
    Shown {
        publisher: plan.publisher().as_str(),
        pack: plan.pack().as_str(),
        version: plan.version().get(),
        language: plan.language(),
        type_id: plan.type_id(),
        title: plan.title(),
        scope: plan.scope(),
        route: plan.route(),
        host: plan.host().as_str(),
        address: plan.address(),
        values: shown_values(plan),
        left_out: shown_left_out(plan),
    }
}

/// The values that `plan` shows, in its order.
pub fn shown_values(plan: &Plan) -> Vec<ShownValue<'_>> {
    plan.inputs()
        .iter()
        .map(|input| {
            (
                input.name.as_str(),
                input.description.as_str(),
                input.given.as_str(),
                input.sent.as_deref(),
                input.known_as.as_deref(),
            )
        })
        .collect()
}

/// The inputs that `plan` shows as left out, in its order.
pub fn shown_left_out(plan: &Plan) -> Vec<ShownLeftOut<'_>> {
    plan.left_out()
        .iter()
        .map(|input| {
            (
                input.name.as_str(),
                input.description.as_str(),
                input.effect.as_deref(),
            )
        })
        .collect()
}
