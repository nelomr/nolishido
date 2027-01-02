// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeMap;
use std::sync::Arc;

use nolishido_pack::{Catalog, QuestionType, VerifiedPack};
use nolishido_trust::{ApiHost, PackId, PublisherId, Version};

use super::given_value::GivenValue;
use super::{Cost, LeftOutInput, PlanRequest, PlannedInput, PlannedRequest};

/// What a person sees before anything is sent, and the only way to its request.
///
/// Its `Debug` says its type alone.
///
/// A plan gives one request, and is used up by it:
///
/// ```
/// use nolishido_engine::{Plan, PlannedRequest};
///
/// fn request_of(plan: Plan) -> PlannedRequest {
///     println!("{}", plan.title());
///     plan.into_request()
/// }
/// ```
///
/// So this does not compile:
///
/// ```compile_fail,E0382
/// use nolishido_engine::{Plan, PlannedRequest};
///
/// fn requests_of(plan: Plan) -> [PlannedRequest; 2] {
///     [plan.into_request(), plan.into_request()]
/// }
/// ```
///
/// Nor does a copy of it:
///
/// ```compile_fail,E0599
/// use nolishido_engine::{Plan, PlannedRequest};
///
/// fn requests_of(plan: Plan) -> [PlannedRequest; 2] {
///     [plan.clone().into_request(), plan.into_request()]
/// }
/// ```
///
/// Only an [`Engine`](crate::Engine) makes one. No other program can write one, not even with the parts of
/// another, so this does not compile:
///
/// ```compile_fail,E0451
/// use nolishido_engine::Plan;
///
/// fn written_from(plan: Plan) -> Plan {
///     Plan { ..plan }
/// }
/// ```
pub struct Plan {
    pack: Arc<VerifiedPack>,
    language: String,
    type_id: String,
    title: String,
    scope: Option<String>,
    route: String,
    address: String,
    /// The path of the address, with no query.
    path: String,
    inputs: Vec<PlannedInput>,
    left_out: Vec<LeftOutInput>,
    given: BTreeMap<String, String>,
}

impl Plan {
    /// The plan of `request`, which asks for `question_type`, one of `pack`. Every rule accepted its `values`,
    /// and `request_text` is the path and the query that they give.
    pub(super) fn new(
        pack: &Arc<VerifiedPack>,
        question_type: &QuestionType,
        request: &PlanRequest<'_>,
        values: &[GivenValue<'_>],
        request_text: &str,
    ) -> Self {
        let catalog = pack.catalog();
        let language = catalog.language(request.language);
        Self {
            pack: Arc::clone(pack),
            language: language.to_owned(),
            type_id: question_type.id().to_owned(),
            title: question_type.title(language).unwrap_or_default().to_owned(),
            scope: scope_title(catalog, question_type, language).map(str::to_owned),
            // A type that has a request has exactly one route.
            route: question_type.routes().first().cloned().unwrap_or_default(),
            address: format!("https://{}{request_text}", pack.api_host().as_str()),
            path: request_text
                .split_once('?')
                .map_or(request_text, |(path, _)| path)
                .to_owned(),
            inputs: values
                .iter()
                .map(|value| PlannedInput::new(catalog, language, value, values))
                .collect(),
            left_out: question_type
                .inputs()
                .filter(|input| !request.inputs.contains_key(input.name()))
                .map(|input| LeftOutInput::new(input, language))
                .collect(),
            given: request.inputs.clone(),
        }
    }

    /// The publisher of the pack.
    #[must_use]
    pub fn publisher(&self) -> &PublisherId {
        self.pack.publisher()
    }

    /// The id of the pack.
    #[must_use]
    pub fn pack(&self) -> &PackId {
        self.pack.id()
    }

    /// The version of the pack.
    #[must_use]
    pub fn version(&self) -> Version {
        self.pack.version()
    }

    /// Whether this plan was made from `pack`: from the same signed bytes, however often they were loaded.
    #[must_use]
    pub fn is_from(&self, pack: &VerifiedPack) -> bool {
        self.pack.is_same_as(pack)
    }

    /// The language of the texts of the plan, as the catalog spells it.
    #[must_use]
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The id of the question type.
    #[must_use]
    pub fn type_id(&self) -> &str {
        &self.type_id
    }

    /// The title of the question type.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The route of the question type, as the catalog writes it.
    #[must_use]
    pub fn route(&self) -> &str {
        &self.route
    }

    /// The one host of the pack, which the request goes to.
    #[must_use]
    pub fn host(&self) -> &ApiHost {
        self.pack.api_host()
    }

    /// The full address that will be asked. It is all that the request of the plan sends.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// The title of the scope of the question type; nothing when it has none.
    #[must_use]
    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }

    /// What the request costs: it goes with no payment, so always no charge. A payment that its host asks for
    /// in the reply is no part of the plan.
    #[must_use]
    pub fn cost(&self) -> Cost {
        Cost::NoCharge
    }

    /// The inputs that were given, in the order of the question type, each with its value.
    #[must_use]
    pub fn inputs(&self) -> &[PlannedInput] {
        &self.inputs
    }

    /// The inputs that were not given, in the order of the question type.
    #[must_use]
    pub fn left_out(&self) -> &[LeftOutInput] {
        &self.left_out
    }

    /// The values as they were given, by input name, to plan the question again.
    #[must_use]
    pub fn given(&self) -> &BTreeMap<String, String> {
        &self.given
    }

    /// The request of this plan, which uses it up.
    pub fn into_request(self) -> PlannedRequest {
        PlannedRequest {
            address: self.address,
            path: self.path,
            pack: self.pack,
            type_id: self.type_id,
            language: self.language,
            given: self.given,
        }
    }
}

/// The title in `language` of the scope of `question_type`, one of `catalog`; nothing when it has none.
fn scope_title<'c>(
    catalog: &'c Catalog,
    question_type: &QuestionType,
    language: &str,
) -> Option<&'c str> {
    let id = question_type.scope()?;
    catalog
        .scopes()
        .find(|scope| scope.id() == id)?
        .title(language)
}

impl std::fmt::Debug for Plan {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Plan").finish_non_exhaustive()
    }
}
