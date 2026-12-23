//! # CreateEffectForRequest::Diagnostics: the diagnostics methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `Diagnostic.Set`, `Diagnostic.Clear` and
//!   the MainThread diagnostics methods `changeMany`, `clear` and
//!   `MainThreadDiagnosticsShape.clear` (the shape-qualified fallback Relay
//!   produces for the ambiguous `$clear` name).
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - State machine: `OwnerMarkersSet` -> `MarkersChanged` -> `MarkersCleared`.
//!   The provider owns the per-owner URI->markers map; `Diagnostic.Set`
//!   applies the entry delta and then sends legacy `$acceptDiagnosticsChanged`
//!   (`{ owner, uris, entries }`, where `entries` is
//!   `[[uriComponents, markers], ...]`) to Cocoon for the changed URIs, with
//!   the post-update full marker DTOs from state (severity, 1-based range,
//!   message, source, code, tags and relatedInformation are preserved).
//!   `Diagnostic.Clear` snapshots the owner's prior URIs before clearing and
//!   sends an `entries` pair with an empty marker array for every one of them
//!   (never an empty `[]` list when the owner had URIs), so Cocoon's
//!   `ExtHostDiagnostics.$acceptMarkersChange` deletes each mirror entry and
//!   fires `onDidChangeDiagnostics` once per changed URI.
//! - Cocoon's `Protocol/Reverse` maps both the legacy
//!   `$acceptDiagnosticsChanged` payload and the vanilla workbench
//!   `$acceptMarkersChange` payload (`[[uriComponents, markers], ...]`) to
//!   `ExtHostDiagnostics.$acceptMarkersChange`.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not wait for the Cocoon notification; its result is ignored.
//! - A failed provider call does not fan out to Cocoon (no state changed).
//! - The post-update marker snapshot is read after `SetDiagnostics`; a
//!   concurrent write to the same owner between the two reads can make the
//!   delta reflect the later state for that URI.

/// Returns `true` when `MethodName` is `Diagnostic.Set` or
/// `Diagnostic.Clear`.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Diagnostics").contains(&MethodName)
}

use std::{collections::HashMap, sync::Arc};

use Common::{
	Diagnostic,
	Diagnostic::Manager::Trait as _,
	Environment::Requires::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	ApplicationState::DTO::MarkerDataDTO::MarkerDataDTO,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{StringAt, ValAt},
		MappedEffectType::MappedEffect,
	},
};

/// Returns the URI keys changed by an entries payload, deduplicated in order.
///
/// Accepts the vanilla `[uri, markers, isTruncated]` shape, Mountain's
/// `[uri, markers]` shape and `{ uri, markers }` objects; entries whose URI
/// cannot be parsed are skipped (the provider skips them too).
fn ChangedURIKeysOf(Entries:&Value) -> Vec<String> {
	let mut Keys = Vec::new();

	let mut Seen = std::collections::HashSet::new();

	let Some(Items) = Entries.as_array() else {
		return Keys;
	};

	for Entry in Items {
		let (URIValue, MarkersValue) = match Entry {
			Value::Array(Parts) => (Parts.first(), Parts.get(1)),

			Value::Object(Map) => (
				Map.get("uri")
					.or_else(|| Map.get("resource"))
					.or_else(|| Map.get("uriComponents")),

				Map.get("markers").or_else(|| Map.get("diagnostics")),
			),

			_ => (None, None),
		};

		let Some(URIValue) = URIValue else { continue; };

		// The provider skips an entry whose markers are neither null nor an
		// array; keep the changed-URI list aligned with that rule.
		if let Some(MarkersValue) = MarkersValue {
			if !MarkersValue.is_null() && !MarkersValue.is_array() {
				continue;
			}
		}

		let Ok(URI) = crate::Environment::Utility::URIParsing::Fn(URIValue)
		else {
			continue;
		};

		let Key = URI.to_string();

		if Key.is_empty() || !Seen.insert(Key.clone()) {
			continue;
		}

		Keys.push(Key);
	}

	Keys
}

/// Builds `[[uriComponents, markers], ...]` from `URIs` and the owner state.
fn MarkerChangePairs(
	URIs:&[String],

	MarkersByURI:&HashMap<String, Vec<MarkerDataDTO>>,
) -> Vec<Value> {
	URIs.iter()
		.map(|URIKey| {
			let Markers = MarkersByURI.get(URIKey).cloned().unwrap_or_default();

			json!([crate::IPC::URIComponents::FromURL::Fn(URIKey), Markers])
		})
		.collect()
}

/// Builds `[[uriComponents, []], ...]` for every previously owned URI.
fn ClearMarkerChangePairs(URIs:&[String]) -> Vec<Value> {
	URIs.iter()
		.map(|URIKey| {
			json!([
				crate::IPC::URIComponents::FromURL::Fn(URIKey),
				Vec::<MarkerDataDTO>::new()
			])
		})
		.collect()
}

/// Builds the diagnostics effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `SetDiagnostics` or `ClearDiagnostics` fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Diagnostic.Set" | "changeMany" => {
			effect!(run_time, {
				let provider:Arc<dyn Diagnostic::Manager::Trait> =
					run_time.Environment.Require();

				let owner = StringAt(&Parameters, 0);

				let entries = ValAt(&Parameters, 1);

				let Result = M!(provider
					.SetDiagnostics(owner.clone(), entries.clone())
					.await
					.map(|_| json!(null))
					|> Text);

				// Fan back to Cocoon so peer extensions hooking
				// `vscode.languages.onDidChangeDiagnostics` observe the
				// change. Send the legacy `$acceptDiagnosticsChanged` payload
				// (`{ owner, uris, entries }`) whose `entries` are
				// `[[uriComponents, markers], ...]` built from the
				// post-update owner state, so each changed URI carries its
				// exact full marker DTOs (an empty array when the URI was
				// cleared). Only changed URIs are included so the ext host's
				// mirror collection fires `onDidChangeDiagnostics` once per
				// changed URI.
				if Result.is_ok() {
					let ChangedURIs = ChangedURIKeysOf(&entries);

					if !ChangedURIs.is_empty() {
						let OwnerMarkers = run_time
							.Environment
							.ApplicationState
							.Feature
							.Diagnostics
							.GetByOwner(&owner);

						let Pairs = MarkerChangePairs(&ChangedURIs, &OwnerMarkers);

						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptDiagnosticsChanged".to_string(),
							json!({
								"owner": owner,
								"uris": ChangedURIs,
								"entries": Pairs,
							}),
						)
						.await;
					}
				}

				Result
			})
		},

		"Diagnostic.Clear" | "clear" | "MainThreadDiagnosticsShape.clear" => {
			effect!(run_time, {
				let provider:Arc<dyn Diagnostic::Manager::Trait> =
					run_time.Environment.Require();

				let owner = StringAt(&Parameters, 0);

				// Snapshot the owner's prior URI set before clearing so the
				// ext-host mirror receives an empty marker array for every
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
					let Pairs = ClearMarkerChangePairs(&PriorURIs);

					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$acceptDiagnosticsChanged".to_string(),
						json!({
							"owner": owner,
							"uris": PriorURIs,
							"entries": Pairs,
						}),
					)
					.await;
				}

				Result
			})
		},

		_ => None,
	}
}
