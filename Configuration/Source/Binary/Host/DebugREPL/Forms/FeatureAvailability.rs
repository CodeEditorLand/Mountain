//! # LibraryMountain::Binary::Host::DebugREPL::Forms::FeatureAvailability: runtime feature availability
//!
//! ## Contract
//!
//! - `Fn() -> String` answers the `availability` form (alias `capabilities`)
//!   with `ok <compact JSON>`:
//!   - `schema` (`land.feature-availability/1`);
//!   - `profile`: name, base, flavor, shell, workbench, extension_host,
//!     transport, reactor, cargo_profile and `selected_by`
//!     (`environment`/`compiled-features`/`none`);
//!   - `features`: one row per feature with `id`, `enabled`, `declared`,
//!     `state` (the typed runtime availability: `Native`/`Reactor`/`Legacy`/
//!     `Echo`/`UpstreamShim`/`Extension`/`Cocoon`/`Unavailable`/`Degraded`),
//!     `strategy`, `implementation`, `reason`, `reactor_compiled`,
//!     `non_reactor_compiled` and `degraded`;
//!   - `capabilities`: one row per tier capability with `id`, `name`, `value`,
//!     `default` and `strategy`;
//!   - `fallbacks`: the report's fallback/degradation notices;
//!   - `observed_fallbacks`: the bounded runtime ledger recorded by
//!     `FeatureAvailability::Fallback` (startup plus post-boot dispatch
//!     fallbacks);
//!   - `warnings` and `counts`.
//! - Read-only: queries `FeatureAvailability::Current::Fn()` (lazy, immutable)
//!   and never alters dispatch or feature selection.
//!
//! ## Limits
//!
//! - The report is a process-lifetime snapshot of the generated manifest and
//!   compiled gates; it is not recomputed on each query.
//! - Telemetry emission for fallbacks is owned by
//!   `FeatureAvailability::Fallback` and is compiled out without `Telemetry`
//!   plus debug assertions; this form always answers.

/// Answers the `availability` / `capabilities` form.
pub fn Fn() -> String {

	let Report = crate::FeatureAvailability::Current::Fn();

	let Observed = crate::FeatureAvailability::Fallback::Ledger();

	Reply::Ok(json!({
		"capabilities": Report
			.Body
			.Capabilities
			.iter()
			.map(|Each| {
				json!({
					"default": Each.Body.Default,
					"id": Each.Body.ID,
					"name": Each.Body.Name,
					"strategy": Each.Body.Strategy,
					"value": Each.Body.Value,
				})
			})
			.collect::<Vec<_>>(),
		"counts": {
			"capabilities": Report.Body.Counts.Body.Capabilities.Value(),
			"degraded": Report.Body.Counts.Body.Degraded.Value(),
			"enabled": Report.Body.Counts.Body.Enabled.Value(),
			"fallbacks": Report.Body.Counts.Body.Fallbacks.Value(),
			"features": Report.Body.Counts.Body.Features.Value(),
			"observed_fallbacks": Observed.len(),
			"reactor": Report.Body.Counts.Body.Reactor.Value(),
			"unavailable": Report.Body.Counts.Body.Unavailable.Value(),
			"warnings": Report.Body.Counts.Body.Warnings.Value(),
		},
		"fallbacks": Report
			.Body
			.Fallbacks
			.iter()
			.map(Notice)
			.collect::<Vec<_>>(),
		"features": Report
			.Body
			.Features
			.iter()
			.map(|Each| {
				json!({
					"declared": Each.Body.Declared.Key(),
					"degraded": Each.Body.Degraded,
					"enabled": Each.Body.Enabled,
					"id": Each.Body.ID,
					"implementation": Each.Body.Implementation,
					"non_reactor_compiled": Each.Body.NonReactorCompiled,
					"reactor_compiled": Each.Body.ReactorCompiled,
					"reason": Each.Body.Reason,
					"state": Each.Body.State.Key(),
					"strategy": Each.Body.Strategy,
				})
			})
			.collect::<Vec<_>>(),
		"observed_fallbacks": Observed.iter().map(Notice).collect::<Vec<_>>(),
		"profile": {
			"base": Report.Body.Base,
			"cargo_profile": Report.Body.CargoProfile,
			"extension_host": Report.Body.ExtensionHost,
			"flavor": Report.Body.Flavor,
			"name": Report.Body.Profile,
			"reactor": Report.Body.Reactor,
			"selected_by": Report.Body.SelectedBy,
			"shell": Report.Body.Shell,
			"transport": Report.Body.Transport,
			"workbench": Report.Body.Workbench,
		},
		"schema": Report.Body.Schema,
		"warnings": Report.Body.Warnings,
	}))
}

/// Renders one fallback/degradation notice as JSON.
fn Notice(Each:&crate::FeatureAvailability::Fallback::Notice) -> Value {

	let Body = &Each.Body;

	json!({
		"declared": Body.Declared.Key(),
		"feature": Body.Feature,
		"reason": Body.Reason,
		"runtime": Body.Runtime.Key(),
	})
}

use serde_json::{Value, json};

use super::super::Reply;
