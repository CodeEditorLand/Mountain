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
//! - Telemetry emission for fallbacks is owned by `FeatureAvailability::Fallback`
//!   and is compiled out without `Telemetry` plus debug assertions; this form
//!   always answers.

/// Answers the `availability` / `capabilities` form.
pub fn Fn() -> String {
	let Report = crate::FeatureAvailability::Current::Fn();

	let Observed = crate::FeatureAvailability::Fallback::Ledger();

	Reply::Ok(json!({
		"schema": Report.Schema,
		"profile": {
			"name": Report.Profile,
			"base": Report.Base,
			"flavor": Report.Flavor,
			"shell": Report.Shell,
			"workbench": Report.Workbench,
			"extension_host": Report.ExtensionHost,
			"transport": Report.Transport,
			"reactor": Report.Reactor,
			"cargo_profile": Report.CargoProfile,
			"selected_by": Report.SelectedBy,
		},
		"features": Report
			.Features
			.iter()
			.map(|Each| {
				json!({
					"id": Each.ID,
					"enabled": Each.Enabled,
					"declared": Each.Declared.Key(),
					"state": Each.State.Key(),
					"strategy": Each.Strategy,
					"implementation": Each.Implementation,
					"reason": Each.Reason,
					"reactor_compiled": Each.ReactorCompiled,
					"non_reactor_compiled": Each.NonReactorCompiled,
					"degraded": Each.Degraded,
				})
			})
			.collect::<Vec<_>>(),
		"capabilities": Report
			.Capabilities
			.iter()
			.map(|Each| {
				json!({
					"id": Each.ID,
					"name": Each.Name,
					"value": Each.Value,
					"default": Each.Default,
					"strategy": Each.Strategy,
				})
			})
			.collect::<Vec<_>>(),
		"fallbacks": Report
			.Fallbacks
			.iter()
			.map(Notice)
			.collect::<Vec<_>>(),
		"observed_fallbacks": Observed.iter().map(Notice).collect::<Vec<_>>(),
		"warnings": Report.Warnings,
		"counts": {
			"features": Report.Counts.Features,
			"enabled": Report.Counts.Enabled,
			"reactor": Report.Counts.Reactor,
			"degraded": Report.Counts.Degraded,
			"unavailable": Report.Counts.Unavailable,
			"fallbacks": Report.Counts.Fallbacks,
			"warnings": Report.Counts.Warnings,
			"capabilities": Report.Counts.Capabilities,
			"observed_fallbacks": Observed.len(),
		},
	}))
}

/// Renders one fallback/degradation notice as JSON.
fn Notice(Each:&crate::FeatureAvailability::Fallback::Notice) -> Value {
	json!({
		"feature": Each.Feature,
		"declared": Each.Declared.Key(),
		"runtime": Each.Runtime.Key(),
		"reason": Each.Reason,
	})
}

use serde_json::{Value, json};

use super::super::Reply;
