//! # CreateEffectForRequest::Webview: the webview methods
//!
//! ## What this is
//!
//! `$resolveCustomEditor`, every method under the `$webview:` prefix, and every
//! method under the `webview.` prefix.
//!
//! ## What it refuses
//!
//! - A webview that resolves to nothing: custom-editor resolution is a distinct
//!   matched method rather than a fallback, so an unresolved editor is not
//!   mistaken for an empty one.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	MethodName == "$resolveCustomEditor"
		|| MethodName.starts_with("$webview:")
		|| MethodName.starts_with("webview.")
}

use std::sync::Arc;

use CommonLibrary::{
	CustomEditor,
	CustomEditor::Provider::Trait as _,
	Environment::Requires::Trait as _,
};
use serde_json::{Value, json};
use tauri::Runtime;
use url::Url;

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{str_at, string_at},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Creates effect.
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

			crate::effect!(run_time, {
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

				Ok(json!(null))
			})
		},

		"$resolveCustomEditor" => {
			crate::effect!(run_time, {
				let provider:Arc<dyn CustomEditor::Provider::Trait> =
					run_time.Environment.Require();

				let view_type = string_at(&Parameters, 0);

				let resource_uri_str = str_at(&Parameters, 1);

				// Do not substitute a fallback path for a missing
				// or malformed URI. A silent swap to
				// `file:///tmp/test.txt` would:
				//   - create that file on disk on every bad call,
				//   - return success to Cocoon so the extension never receives
				//     an error,
				//   - make the log undiagnosable (every failure shows the same
				//     sentinel path).
				// Return Err instead so the grpc layer logs the
				// real caller input.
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

				let resource_uri = match Url::parse(resource_uri_str) {
					Ok(u) => u,
					Err(parse_err) => {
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
					},
				};

				let webview_handle = string_at(&Parameters, 2);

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

				provider
					.ResolveCustomEditor(
						view_type,
						resource_uri,
						webview_handle,
					)
					.await
					.map(|_| json!(null))
					.map_err(|e| e.to_string())
			})
		},

		_ => None,
	}
}
