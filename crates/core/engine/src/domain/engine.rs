// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;
use std::sync::Arc;

use nolishido_pack::{PreviewError, VerifiedPack};
use nolishido_trust::ModuleId;

use super::genuine_values::require_genuine_values;
use super::given_value::given_values;
use super::module_requirement::require_modules;
use super::request_text::request_text;
use super::value_admission::require_admitted_values;
use super::{InputGuard, Plan, PlanRefusal, PlanRequest, ValueCheck};

/// The guard and the checks of a build, which make the plan of a question. It does no I/O and has no clock.
pub struct Engine {
    guard: InputGuard,
    checks: Vec<ValueCheck>,
}

impl Engine {
    /// The engine that judges values with `guard` and with each of `checks`.
    #[must_use]
    pub fn new(guard: InputGuard, checks: Vec<ValueCheck>) -> Self {
        Self { guard, checks }
    }

    /// The guard of the engine, for the text of a question: the same one that judges its values.
    #[must_use]
    pub fn guard(&self) -> &InputGuard {
        &self.guard
    }

    /// The ids of the modules that the engine is built with: those of the detectors of its guard and those
    /// of its checks, each once. A pack is loaded with them, by
    /// [`LoadRequest::with_built_in_modules`](nolishido_pack::LoadRequest::with_built_in_modules).
    #[must_use]
    pub fn modules(&self) -> BTreeSet<ModuleId> {
        self.guard
            .module_ids()
            .chain(self.checks.iter().map(ValueCheck::module_id))
            .map(|module| ModuleId::new(module.to_owned()))
            .collect()
    }

    /// The plan of `request`, a question type of `pack` with its values, for a person to see before anything
    /// is sent. The same pack and request give the same plan.
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use nolishido_engine::{Engine, Plan, PlanRefusal, PlanRequest};
    /// use nolishido_pack::VerifiedPack;
    ///
    /// fn plan_of(
    ///     engine: &Engine,
    ///     pack: &Arc<VerifiedPack>,
    ///     request: &PlanRequest<'_>,
    /// ) -> Result<Plan, PlanRefusal> {
    ///     engine.plan(pack, request)
    /// }
    /// ```
    ///
    /// A catalog that was only read is not a pack whose signature was verified, so this does not compile:
    ///
    /// ```compile_fail,E0308
    /// use std::sync::Arc;
    ///
    /// use nolishido_engine::{Engine, Plan, PlanRefusal, PlanRequest};
    /// use nolishido_pack::Catalog;
    ///
    /// fn plan_of(
    ///     engine: &Engine,
    ///     catalog: &Arc<Catalog>,
    ///     request: &PlanRequest<'_>,
    /// ) -> Result<Plan, PlanRefusal> {
    ///     engine.plan(catalog, request)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`PlanRefusal`] with the first fault, in this order: `Plan.Module` when the pack requires a module
    /// that the engine lacks; input by input in the order of the type, `Input.TooLong`, `Input.Secret` or
    /// `Input.DirectionControl` when the guard refuses the value, and `Input.Hidden` when it holds an
    /// invisible character or white space other than U+0020; the code of
    /// [`build_request`](nolishido_pack::build_request) when there is no request, which is `Input.Missing`
    /// when a required input is not given; `Input.Missing` too when an amount is given and what it counts is
    /// not; and `Input.NotGenuine` when a check denies a value.
    pub fn plan(
        &self,
        pack: &Arc<VerifiedPack>,
        request: &PlanRequest<'_>,
    ) -> Result<Plan, PlanRefusal> {
        require_modules(pack, &self.modules())?;
        let catalog = pack.catalog();
        let question_type = catalog
            .question_types()
            .find(|question_type| question_type.id() == request.type_id)
            .ok_or(PlanRefusal::Request(PreviewError::UnknownType))?;
        require_admitted_values(&self.guard, question_type, request.inputs)?;
        let request_text = request_text(catalog, question_type, request.inputs)?;
        let values = given_values(catalog, question_type, request.inputs)?;
        require_genuine_values(&self.checks, pack, &values)?;
        Ok(Plan::new(
            pack,
            question_type,
            request,
            &values,
            &request_text,
        ))
    }
}
