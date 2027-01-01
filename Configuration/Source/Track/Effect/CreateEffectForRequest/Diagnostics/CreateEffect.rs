//! # CreateEffectForRequest::Diagnostics::CreateEffect: diagnostics effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for each of those methods: `Diagnostic.Set` and the
//!   ext-host `changeMany` wire, `Diagnostic.Clear` and the ext-host `clear`
//!   and `MainThreadDiagnosticsShape.clear` wires.
//! - State machine: `OwnerMarkersSet` -> `MarkersChanged` -> `MarkersCleared`.
//!   The provider owns the per-owner URI->markers map; `Diagnostic.Set` applies
//!   the entry delta and then sends legacy `$acceptDiagnosticsChanged` (`{
//!   owner, uris, entries }`, where `entries` is `[[uriComponents, markers],
//!   ...]`) to Cocoon for the changed URIs, with the post-update full marker
//!   DTOs from state (severity, 1-based range, message, source, code, tags,
//!   relatedInformation and origin are preserved). `changeMany` (the ext-host
//!   collection path) stamps `origin: "extHost0"` on markers that carry no
//!   origin. The stock renderer `MainThreadDiagnostics` owns the native
//!   ext-host path; these aliases keep the non-native Relay fallback and the
//!   wire vocabulary complete. The fan-out reads every owner's markers for the
//!   changed URIs and omits markers whose origin is the reporting ext host,
//!   mirroring vanilla `MainThreadDiagnostics`'s origin filter.
//!   `Diagnostic.Clear` snapshots the owner's prior URIs before clearing and
//!   sends an `entries` pair for every one of them (the remaining markers from
//!   other owners, or an empty array when none remain), so Cocoon's
//!   `ExtHostDiagnostics.$acceptMarkersChange` deletes or refreshes each mirror
//!   entry and fires `onDidChangeDiagnostics` once per changed URI.
//! - Cocoon's `Protocol/Reverse` maps both the legacy
//!   `$acceptDiagnosticsChanged` payload and the vanilla workbench
//!   `$acceptMarkersChange` payload (`[[uriComponents, markers], ...]`) to
//!   `ExtHostDiagnostics.$acceptMarkersChange`.
//! - Refuses a method outside the list with `Matches::Fn == false` and
//!   `CreateEffect::Fn == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not wait for the Cocoon notification; its result is ignored.
//! - A failed provider call does not fan out to Cocoon (no state changed).
//! - The post-update marker snapshot is read after `SetDiagnostics`; a
//!   concurrent write to the same owner between the two reads can make the
//!   delta reflect the later state for that URI.

/// Builds the diagnostics effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `SetDiagnostics` or `ClearDiagnostics` fails.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	let MethodName = MethodName.to_string();

	match MethodName.as_str() {
		"Diagnostic.Set" | "changeMany" => {
			let MethodName = MethodName.clone();

			effect!(run_time, {
				let provider:Arc<dyn Diagnostic::Manager::DiagnosticManager> =
					run_time.Environment.Require();

				let owner = StringAt(&Parameters, 0);

				let entries = match MethodName == "changeMany" {
					true => StampExtHostOrigin::Fn(&ValAt(&Parameters, 1)),

					false => ValAt(&Parameters, 1),
				};

				let Result = M!(provider
					.SetDiagnostics(owner.clone(), entries.clone())
					.await
					.map(|_| json!(null))
					|> Text);

				// Fan back to Cocoon so peer extensions hooking
				// `vscode.languages.onDidChangeDiagnostics` observe the
				// change. Send the legacy `$acceptDiagnosticsChanged` payload
				// (`{ owner, uris, entries }`) whose `entries` are
				// `[[uriComponents, markers], ...]` built from every owner's
				// post-update state minus markers whose origin is the reporting
				// ext host, so each changed URI carries its exact foreign
				// marker DTOs (an empty array when only ext-host markers
				// remain). Only changed URIs are included so the ext host's
				// mirror collection fires `onDidChangeDiagnostics` once per
				// changed URI.
				if Result.is_ok() {
					let ChangedURIs = ChangedURIKeysOf::Fn(&entries);

					if !ChangedURIs.is_empty() {
						let AllMarkers = run_time
							.Environment
							.ApplicationState
							.Feature
							.Diagnostics
							.GetAll();

						let Pairs =
							MirrorPairsFor::Fn(&ChangedURIs, &AllMarkers);

						NotifyDiagnosticsChanged::Fn(
							&owner,

							ChangedURIs,

							Pairs,
						)
						.await;
					}
				}

				Result
			})
		},

		"Diagnostic.Clear" | "clear" | "MainThreadDiagnosticsShape.clear" => {
			effect!(run_time, {
				let provider:Arc<dyn Diagnostic::Manager::DiagnosticManager> =
					run_time.Environment.Require();

				let owner = StringAt(&Parameters, 0);

				// Snapshot the owner's prior URI set before clearing so the
				// ext-host mirror receives a refreshed pair for every
				// previously owned URI (the old `uris: []` payload left stale
				// markers behind). Sorted for deterministic wire output.
				let mut PriorURIs:Vec<String> = run_time
					.Environment
					.ApplicationState
					.Feature
					.Diagnostics
					.GetByOwner(&owner)
					.keys()
					.cloned()
					.collect();

				PriorURIs.sort();

				let Result = M!(provider
					.ClearDiagnostics(owner.clone())
					.await
					.map(|_| json!(null))
					|> Text);

				if Result.is_ok() {
					let AllMarkers = run_time
						.Environment
						.ApplicationState
						.Feature
						.Diagnostics
						.GetAll();

					let Pairs = MirrorPairsFor::Fn(&PriorURIs, &AllMarkers);

					NotifyDiagnosticsChanged::Fn(&owner, PriorURIs, Pairs)
						.await;
				}

				Result
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Diagnostic,
	Diagnostic::Manager::DiagnosticManager as _,
	Environment::Requires::EnvironmentRequires as _,
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{
		Text::StringAt::Fn as StringAt,
		Value::ValAt::Fn as ValAt,
	},
	MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
};

use super::{
	Mirror::{MirrorPairsFor, NotifyDiagnosticsChanged},
	Origin::StampExtHostOrigin,
	URI::ChangedURIKeysOf,
};
