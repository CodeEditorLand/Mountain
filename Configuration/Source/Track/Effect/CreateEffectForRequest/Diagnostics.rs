//! # CreateEffectForRequest::Diagnostics: the diagnostics methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `Diagnostic.Set`, `Diagnostic.Clear`
//!   and the MainThread diagnostics methods `changeMany`, `clear` and
//!   `MainThreadDiagnosticsShape.clear` (the shape-qualified fallback Relay
//!   produces for the ambiguous `$clear` name).
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `Diagnostic.Set` MUST forward changed URIs extracted from `entries` to
//!   Cocoon on `$acceptDiagnosticsChanged`; `Diagnostic.Clear` MUST send an
//!   empty URI list.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not wait for the Cocoon notification; its result is ignored.
//! - `Diagnostic.Clear` does not know the prior URI set, so it reports none.

/// Returns `true` when `MethodName` is `Diagnostic.Set` or
/// `Diagnostic.Clear`.
pub fn Matches(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Diagnostics").contains(&MethodName)
}

use std::sync::Arc;

use Common::{
	Diagnostic,
	Diagnostic::Manager::Trait as _,
	Environment::Requires::Trait as _,
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{StringAt, ValAt},
	MappedEffectType::MappedEffect,
};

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
				// change. The matching subscriber lives at
				// `Languages/Namespace.ts:1140` on the
				// `diagnostics.didChange` Emitter channel. Extract the
				// list of changed URIs from the entries payload
				// (`entries` is `[[uriString, diagnostics[]], ...]`).
				let URIs:Vec<Value> = M!(entries
					.as_array()
					.map(|Arr| {
						Arr.iter()
							.filter_map(|Pair| {
								Pair.as_array().and_then(|P| P.first().cloned())
							})
							.collect()
					})
					|> Default);

				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),

					"$acceptDiagnosticsChanged".to_string(),

					json!({ "owner": owner, "uris": URIs }),
				)
				.await;

				Result
			})
		},

		"Diagnostic.Clear" | "clear" | "MainThreadDiagnosticsShape.clear" => {
			effect!(run_time, {
				let provider:Arc<dyn Diagnostic::Manager::Trait> =
					run_time.Environment.Require();

				let owner = StringAt(&Parameters, 0);

				let Result = M!(provider
					.ClearDiagnostics(owner.clone())
					.await
					.map(|_| json!(null))
					|> Text);

				// Clear translates to "every URI previously held by this
				// owner now has zero diagnostics". Without knowing the
				// prior URI set we send an empty `uris` list - the
				// `onDidChangeDiagnostics` subscriber should re-query
				// `getDiagnostics(uri)` if it needs the new state.
				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),

					"$acceptDiagnosticsChanged".to_string(),

					json!({ "owner": owner, "uris": [] }),
				)
				.await;

				Result
			})
		},

		_ => None,
	}
}
