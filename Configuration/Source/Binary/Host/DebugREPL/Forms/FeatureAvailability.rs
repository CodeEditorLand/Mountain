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
			.Capabilities
			.iter()
			.map(|Each| {
				json!({
					"default": Each.Default,
					"id": Each.ID,
					"name": Each.Name,
					"strategy": Each.Strategy,
					"value": Each.Value,
				})
			})
			.collect::<Vec<_>>(),
		"counts": {
			"capabilities": Report.Counts.Capabilities,
			"degraded": Report.Counts.Degraded,
			"enabled": Report.Counts.Enabled,
			"fallbacks": Report.Counts.Fallbacks,
			"features": Report.Counts.Features,
			"observed_fallbacks": Observed.len(),
			"reactor": Report.Counts.Reactor,
			"unavailable": Report.Counts.Unavailable,
			"warnings": Report.Counts.Warnings,
		},
		"fallbacks": Report
			.Fallbacks
			.iter()
			.map(Notice)
			.collect::<Vec<_>>(),
		"features": Report
			.Features
			.iter()
			.map(|Each| {
				json!({
					"declared": Each.Declared.Key(),
					"degraded": Each.Degraded,
					"enabled": Each.Enabled,
					"id": Each.ID,
					"implementation": Each.Implementation,
					"non_reactor_compiled": Each.NonReactorCompiled,
					"reactor_compiled": Each.ReactorCompiled,
					"reason": Each.Reason,
					"state": Each.State.Key(),
					"strategy": Each.Strategy,
				})
			})
			.collect::<Vec<_>>(),
		"observed_fallbacks": Observed.iter().map(Notice).collect::<Vec<_>>(),
		"profile": {
			"base": Report.Base,
			"cargo_profile": Report.CargoProfile,
			"extension_host": Report.ExtensionHost,
			"flavor": Report.Flavor,
			"name": Report.Profile,
			"reactor": Report.Reactor,
			"selected_by": Report.SelectedBy,
			"shell": Report.Shell,
			"transport": Report.Transport,
			"workbench": Report.Workbench,
		},
		"schema": Report.Schema,
		"warnings": Report.Warnings,
	}))
}

/// Renders one fallback/degradation notice as JSON.
fn Notice(Each:&crate::FeatureAvailability::Fallback::Notice) -> Value {

	json!({
		"declared": Each.Declared.Key(),
		"feature": Each.Feature,
		"reason": Each.Reason,
		"runtime": Each.Runtime.Key(),
	})
}

use serde_json::{Value, json};

use super::super::Reply;
