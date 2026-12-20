//! # Mountain::Track::Effect::CreateEffectForRequest::Webview: webview methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for `$resolveCustomEditor`, the
//!   `$webview:` prefix and the `webview.` prefix.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `$webview:create`, `webview.create`, `webview.setHtml`,
//!   `webview.setOptions`, `webview.postMessage`, `webview.reveal`,
//!   `webview.dispose`, `webview.registerView`, `webview.unregisterView`,
//!   `webview.registerCustomEditor`, `webview.unregisterCustomEditor` and
//!   `$resolveCustomEditor`; returns `None` otherwise.
//! - The `webview.*` arms emit `sky://webview/<suffix>` and return `null`;
//!   `$resolveCustomEditor` calls the custom-editor provider and returns
//!   `null`.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an empty resource URI, an invalid URI or an empty webview handle
//!   in `$resolveCustomEditor` by returning `Err(String)` (mechanism: early
//!   `return Err` and `Url::parse`).
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$webview:*` or `webview.*` method fails in the dispatcher.
//! - Does not report `LogSkyEmit` failures to the caller; the webview arm logs
//!   a warning and returns `null`.
//! - Does not validate `view_type` in `$resolveCustomEditor`.
//! - Does not interpret `Parameters` beyond object passthrough, first object
//!   argument, or a synthesized `{ method, handle, args, ... }` payload.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a webview method.
pub fn Matches(MethodName:&str) -> bool {

	MethodName == "$resolveCustomEditor"
		|| MethodName.starts_with("$webview:")

		|| MethodName.starts_with("webview.")
}

use std::sync::Arc;

use Common::{
	CustomEditor,
	CustomEditor::Trait as _,
	Environment::Requires::Trait as _,
};

use serde_json::{Value, json};

use tauri::Runtime;

use url::Url;

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{StrAt, StringAt},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the effect for a webview method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to `null` or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"$webview:create"
		| "webview.create"
		| "webview.setHtml"
		| "webview.setOptions"
		| "webview.postMessage"
		| "webview.reveal"
		| "webview.dispose"
		| "webview.registerView"
		| "webview.unregisterView"
		| "webview.registerCustomEditor"
		| "webview.unregisterCustomEditor" => {
			dev_log!(
				"ipc",

				"[WebviewEffect] dispatch-enter method={}",

				MethodName
			);

			let Method = MethodName.to_string();

			effect!(run_time, {
				let Parameters = Parameters.clone();

				let Method = Method.clone();

				let RawSuffix = Method
					.trim_start_matches("$webview:")
					.trim_start_matches("webview.");

				let Suffix:&str = match RawSuffix {
					"setHtml" => "set-html",
					"postMessage" => "postMessage",
					Other => Other,
				};

				let Payload:Value = if Parameters.is_object() {
					Parameters.clone()
				} else {
					match Parameters.get(0) {
						Some(First) => {
							if First.is_object() {
								First.clone()
							} else {
								let mut Object = serde_json::Map::new();

								Object.insert(
									"method".to_string(),

									Value::String(Method.clone()),
								);

								Object.insert(
									"handle".to_string(),

									First.clone(),
								);

								Object.insert(
									"args".to_string(),

									Parameters.clone(),
								);

								match Parameters.get(1) {
									Some(Second) => {
										let Alias = match Method.as_str() {
											"webview.setHtml" => "html",
											"webview.postMessage" => "message",
											"webview.registerView"
											| "webview.unregisterView" => "viewId",
											"webview.registerCustomEditor"
											| "webview.unregisterCustomEditor"
											| "webview.create" => "viewType",
											_ => "value",
										};

										Object.insert(
											Alias.to_string(),

											Second.clone(),
										);

										if Method.as_str() == "webview.create" {
											match Parameters.get(2) {
												Some(Third) => {
													Object.insert(
														"title".to_string(),

														Third.clone(),
													);
												},

												None => {},
											}
										}
									},

									None => {},
								}

								Value::Object(Object)
							}
						},

						_ => {
							json!({
								"method": Method,
								"handle": Parameters.clone(),
							})
						},
					}
				};

				let EventName = format!("sky://webview/{}", Suffix);

				match LogSkyEmit(
					&run_time.Environment.ApplicationHandle,

					&EventName,

					&Payload,
				) {
					Err(Error) => {
						dev_log!(
							"ipc",

							"warn: [WebviewEffect] emit {} failed: {}",

							EventName,

							Error
						);
					},

					Ok(_) => {},
				}

				Store::Discard::Ack(Store::Discard::Reason::New(
					"Effect:Webview",
				))
			})
		},

		"$resolveCustomEditor" => {
			effect!(run_time, {
				let provider:Arc<dyn CustomEditor::Trait> =
					run_time.Environment.Require();

				let view_type = StringAt(&Parameters, 0);

				let resource_uri_str = StrAt(&Parameters, 1);

				// Do not substitute a fallback path for a missing or
				// malformed URI: a silent swap would create a file on
				// every bad call, return success to Cocoon so the
				// extension never sees an error, and make every failure
				// show the same sentinel path in the log. Return `Err` so
				// the gRPC layer logs the real caller input.
				if resource_uri_str.is_empty() {
					dev_log!(
						"grpc",

						"warn: [$resolveCustomEditor] empty resource URI \
						 view_type={}",
						view_type
					);

					return Err(format!(
						"$resolveCustomEditor: empty resource URI for \
						 view_type={}",
						view_type
					));
				}

				let resource_uri =
					M!(Take_Ok(Url::parse(resource_uri_str), u, parse_err, {
						dev_log!(
							"grpc",

							"warn: [$resolveCustomEditor] invalid URI uri={} \
							 err={} view_type={}",
							resource_uri_str,

							parse_err,

							view_type
						);

						return Err(format!(
							"$resolveCustomEditor: invalid resource URI '{}': \
							 {}",
							resource_uri_str, parse_err
						));
					}));

				let webview_handle = StringAt(&Parameters, 2);

				if webview_handle.is_empty() {
					dev_log!(
						"grpc",

						"warn: [$resolveCustomEditor] empty webview handle \
						 uri={} view_type={}",
						resource_uri_str,

						view_type
					);

					return Err(format!(
						"$resolveCustomEditor: empty webview handle for \
						 view_type={} uri={}",
						view_type, resource_uri_str
					));
				}

				M!(provider
					.ResolveCustomEditor(
						view_type,

						resource_uri,

						webview_handle,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}
