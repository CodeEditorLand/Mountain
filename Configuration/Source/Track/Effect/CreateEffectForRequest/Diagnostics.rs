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
//!   The provider owns the per-owner URI->markers map; `Diagnostic.Set` applies
//!   the entry delta and then sends legacy `$acceptDiagnosticsChanged` (`{
//!   owner, uris, entries }`, where `entries` is `[[uriComponents, markers],
//!   ...]`) to Cocoon for the changed URIs, with the post-update full marker
//!   DTOs from state (severity, 1-based range, message, source, code, tags,
//!   relatedInformation and origin are preserved). `changeMany` (the ext-host
//!   collection path) stamps `origin: "extHost0"` on markers that carry no
//!   origin; the fan-out reads every owner's markers for the changed URIs and
//!   omits markers whose origin is the reporting ext host, mirroring vanilla
//!   `MainThreadDiagnostics`'s origin filter so the ext host's own collection
//!   and `_generated_mirror` do not both hold the same markers.
//!   `Diagnostic.Clear` snapshots the owner's prior URIs before clearing and
//!   sends an `entries` pair for every one of them (the remaining markers from
//!   other owners, or an empty array when none remain), so Cocoon's
//!   `ExtHostDiagnostics.$acceptMarkersChange` deletes or refreshes each mirror
//!   entry and fires `onDidChangeDiagnostics` once per changed URI.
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

			Value::Object(Map) => {
				(
					Map.get("uri")
						.or_else(|| Map.get("resource"))
						.or_else(|| Map.get("uriComponents")),
					Map.get("markers").or_else(|| Map.get("diagnostics")),
				)
			},

			_ => (None, None),
		};

		let Some(URIValue) = URIValue else {
			continue;
		};

		// The provider skips an entry whose markers are neither null nor an
		// array; keep the changed-URI list aligned with that rule.
		if let Some(MarkersValue) = MarkersValue {
			if !MarkersValue.is_null() && !MarkersValue.is_array() {
				continue;
			}
		}

		let Ok(URI) = crate::VSCode::base::common::uri::URI::from::Fn(URIValue)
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

/// Builds tagged URI components from a stored URI key, preserving query and
/// fragment (unlike `parse::Fn`, which keeps them inside `path`).
fn UriComponentsOf(URIKey:&str) -> Value {
	match url::Url::parse(URIKey) {
		Ok(URL) => {
			crate::VSCode::base::common::uri::URI::toJSON::Fn(json!({
				"authority": URL.authority(),
				"fragment": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					URL.fragment().unwrap_or("")
				),
				"path": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					URL.path()
				),
				"query": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					URL.query().unwrap_or("")
				),
				"scheme": URL.scheme(),
			}))
		},

		Err(_) => crate::VSCode::base::common::uri::URI::parse::Fn(URIKey),
	}
}

/// Ext-host id stamped on markers reported through the MainThread
/// `changeMany` path. Land hosts one shared extension host (`extHost0`), so
/// the origin filter matches vanilla `MainThreadDiagnostics`'s
/// `extHost<N>` filter.
const EXT_HOST_ORIGIN:&str = "extHost0";

/// Stamps `origin: "extHost0"` on every marker in `Entries` that has no origin.
fn StampExtHostOrigin(Entries:&Value) -> Value {
	let mut Stamped = Entries.clone();

	let Some(Items) = Stamped.as_array_mut() else {
		return Stamped;
	};

	for Entry in Items.iter_mut() {
		let Markers = match Entry {
			Value::Array(Parts) => Parts.get_mut(1),

			Value::Object(Map) => {
				if Map.contains_key("markers") {
					Map.get_mut("markers")
				} else {
					Map.get_mut("diagnostics")
				}
			},

			_ => None,
		};

		let Some(Value::Array(Markers)) = Markers else {
			continue;
		};

		for Marker in Markers.iter_mut() {
			if let Value::Object(Map) = Marker {
				Map.entry("origin".to_string())
					.or_insert_with(|| json!(EXT_HOST_ORIGIN));
			}
		}
	}

	Stamped
}

/// Builds `[[uriComponents, markers], ...]` for `URIs` from every owner's
/// post-update state, omitting markers whose origin is the reporting ext host.
fn MirrorPairsFor(
	URIs:&[String],

	AllOwners:&HashMap<String, HashMap<String, Vec<MarkerDataDTO>>>,
) -> Vec<Value> {
	let mut Owners:Vec<&String> = AllOwners.keys().collect();

	Owners.sort();

	URIs.iter()
		.map(|URIKey| {
			let mut Markers:Vec<MarkerDataDTO> = Vec::new();

			for Owner in &Owners {
				let Some(OwnerMarkers) = AllOwners
					.get(*Owner)
					.and_then(|Resources| Resources.get(URIKey))
				else {
					continue;
				};

				Markers.extend(
					OwnerMarkers
						.iter()
						.filter(|Marker| {
							Marker.Origin.as_deref() != Some(EXT_HOST_ORIGIN)
						})
						.cloned(),
				);
			}

			json!([UriComponentsOf(URIKey), Markers])
		})
		.collect()
}

/// Sends the legacy `$acceptDiagnosticsChanged` mirror notification to Cocoon;
/// the result is best-effort and ignored.
async fn NotifyDiagnosticsChanged(
	Owner:&str,

	URIs:Vec<String>,

	Entries:Vec<Value>,
) {
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$acceptDiagnosticsChanged".to_string(),
		json!({ "entries": Entries, "owner": Owner, "uris": URIs }),
	)
	.await;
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
	let MethodName = MethodName.to_string();

	match MethodName.as_str() {
		"Diagnostic.Set" | "changeMany" => {
			let MethodName = MethodName.clone();

			effect!(run_time, {
				let provider:Arc<dyn Diagnostic::Manager::Trait> =
					run_time.Environment.Require();

				let owner = StringAt(&Parameters, 0);

				let entries = match MethodName == "changeMany" {
					true => StampExtHostOrigin(&ValAt(&Parameters, 1)),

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
					let ChangedURIs = ChangedURIKeysOf(&entries);

					if !ChangedURIs.is_empty() {
						let AllMarkers = run_time
							.Environment
							.ApplicationState
							.Feature
							.Diagnostics
							.GetAll();

						let Pairs = MirrorPairsFor(&ChangedURIs, &AllMarkers);

						NotifyDiagnosticsChanged(&owner, ChangedURIs, Pairs)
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

					let Pairs = MirrorPairsFor(&PriorURIs, &AllMarkers);

					NotifyDiagnosticsChanged(&owner, PriorURIs, Pairs).await;
				}

				Result
			})
		},

		_ => None,
	}
}
