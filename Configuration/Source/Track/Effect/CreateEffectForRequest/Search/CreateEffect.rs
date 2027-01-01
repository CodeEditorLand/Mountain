//! # CreateEffectForRequest::Search::CreateEffect: search effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for each of those methods.
//! - `findTextInFiles` and `Search.TextSearch` MUST call the search provider's
//!   `TextSearch`; `findFiles` MUST call
//!   `WorkspaceProvider::FindFilesInWorkSpace` and return an empty array for a
//!   null pattern.
//! - `findFiles` MUST default `useIgnoreFiles` to `true` and `followSymlinks`
//!   to `false`.
//! - `handleFileMatch`, `handleTextMatch` and `handleKeywordResult` emit
//!   `sky://search/progress` with the session batch; `handleFileMatch` and
//!   `handleTextMatch` also record the batch in the active reverse-bridged
//!   provider-invocation collector
//!   (`WorkspaceProvider::Search::Session::RecordSearchBatch::Fn`) before
//!   emitting, so `InvokeFileSearchProvider`/`InvokeTextSearchProvider` return
//!   the streamed results; `handleTelemetry` logs;
//!   `registerFileSearchProvider`/`registerTextSearchProvider`/
//!   `registerAITextSearchProvider` store the handle, scheme and sidecar in the
//!   `MainThread.Services` search-provider registries through the workspace
//!   provider instead of only acknowledging.
//! - Refuses any other method with `Matches::Fn == false` and `CreateEffect::Fn
//!   == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not implement a search engine; it delegates to the providers.
//! - `findFiles` accepts only the object, array or bare-pattern call shapes.
//! - Provider unregistration (`$unregisterProvider`) is routed by the
//!   GenericRequest Dispatcher to the file-system unregister atom, so these
//!   registries are not pruned by this module.
//! - Provider registrations record the default `cocoon-main` sidecar because
//!   the Track effect receives no sidecar identifier.

/// Builds the search effect for `MethodName`, or returns `None` for a method
/// this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `TextSearch` or `FindFilesInWorkSpace` fails.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"findFiles" | "findTextInFiles" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let _workspace:Arc<dyn Workspace::Provider::WorkspaceProviderTrait> =
					run_time.Environment.Require();

				let provider:Arc<dyn Search::WorkbenchSearch> =
					run_time.Environment.Require();

				// Accept three call shapes:
				//   - `{pattern, options}` named form
				//   - `[pattern, options]` positional from
				//     `TryMountainThenNode` Cocoon path
				//   - `pattern` bare (legacy single-arg)
				let Args = match Parameters.as_object() {
					Some(Object) => {
						(
							M!(Object |> Key("pattern") |> Clone |> Null),

							M!(Object |> Key("options") |> Clone |> Null),
						)
					},

					_ => {
						if Parameters.is_array() {
							(ValAt(&Parameters, 0), ValAt(&Parameters, 1))
						} else {
							(Parameters.clone(), Value::Null)
						}
					},
				};

				let (Pattern, Options) = Args;

				if MethodNameOwned == "findTextInFiles" {
					return M!(provider
						.TextSearch(Pattern, Options)
						.await
						|> Text);
				}

				// `findFiles` - delegate to
				// `WorkspaceProvider::FindFilesInWorkSpace` so we
				// get the same `ignore`-aware glob walker that
				// `search:fileSearch` uses. The trait returns
				// `Vec<URL>`; map to `Vec<String>` for the wire.
				if Pattern.is_null() {
					return Ok(json!([]));
				}

				let Exclude = M!(Options
					|> Key("exclude")
					|> Clone
					|> Filtered(|V| !V.is_null()));

				let MaxResults = M!(Options
					|> Key("maxResults")
					|> Numbered
					|> Map(|N| N as usize));

				let UseIgnoreFiles =
					M!(Options |> Key("useIgnoreFiles") |> Flagged |> Or(true));

				let FollowSymlinks = M!(Options |> Key("followSymlinks") |> Flagged |> Or(false));

				let URLs = run_time
					.Environment
					.FindFilesInWorkSpace(
						Pattern,

						Exclude,

						MaxResults,

						UseIgnoreFiles,

						FollowSymlinks,
					)
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!(
					URLs.into_iter().map(|U| U.to_string()).collect::<Vec<_>>()
				))
			})
		},

		"Search.TextSearch" => {
			effect!(run_time, {
				let provider:Arc<dyn Search::WorkbenchSearch> =
					run_time.Environment.Require();

				let query = ValAt(&Parameters, 0);

				let options = ValAt(&Parameters, 1);

				M!(provider
					.TextSearch(query, options)
					.await
					|> Text)
			})
		},

		// MainThreadSearchShape result batches: forward each provider batch to
		// the renderer's search progress channel so an in-flight search can
		// stream results.
		"handleFileMatch" | "handleTextMatch" | "handleKeywordResult" => {
			let Kind = MethodName.to_string();

			effect!(run_time, {
				if Kind == "handleFileMatch" || Kind == "handleTextMatch" {
					crate::Environment::WorkspaceProvider::Search::Session::RecordSearchBatch::Fn(
						&Parameters,
					);
				}

				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,

					"sky://search/progress",

					json!({
						"data": Parameters.get(2).cloned().unwrap_or(Value::Null),
						"handle": Parameters.get(0).cloned().unwrap_or(Value::Null),
						"kind": Kind,
						"session": Parameters.get(1).cloned().unwrap_or(Value::Null),
					}),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Search",
					),
				)
			})
		},

		// MainThreadSearchShape.$handleTelemetry(eventName, data): no
		// telemetry sink is wired for extension-host search events.
		"handleTelemetry" => {
			effect!(run_time, {
				let _ = run_time;

				dev_log!(
					"search",

					"[handleTelemetry] {}",

					Parameters.get(0).and_then(Value::as_str).unwrap_or("")
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Search",
					),
				)
			})
		},

		// MainThreadSearchShape.$register*SearchProvider(handle, scheme):
		// store the provider handle, scheme and owning sidecar in the
		// `MainThread.Services` registry so a non-file scheme can be invoked
		// over the reverse bridge.
		"registerFileSearchProvider"
		| "registerTextSearchProvider"
		| "registerAITextSearchProvider" => {
			let Kind = MethodName.to_string();

			effect!(run_time, {
				let Handle =
					Parameters.get(0).and_then(Value::as_u64).unwrap_or(0)

						as u32;

				let Scheme = Parameters
					.get(1)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let SideCar = "cocoon-main".to_string();

				match Kind.as_str() {
					"registerFileSearchProvider" => {
						run_time
							.Environment
							.RegisterFileSearchProvider(Scheme, Handle, SideCar)
							.await
							.map_err(|Error| Error.to_string())?;
					},

					"registerTextSearchProvider" => {
						run_time
							.Environment
							.RegisterTextSearchProvider(Scheme, Handle, SideCar)
							.await
							.map_err(|Error| Error.to_string())?;
					},

					_ => {
						run_time
							.Environment
							.RegisterAITextSearchProvider(Handle, SideCar)
							.await
							.map_err(|Error| Error.to_string())?;
					},
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Search",
					),
				)
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{Emitter, Runtime};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Search,
	Search::WorkbenchSearch as _,
	Workspace,
	Workspace::Provider::WorkspaceProviderTrait as _,
};

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::Value::ValAt::Fn as ValAt,
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
