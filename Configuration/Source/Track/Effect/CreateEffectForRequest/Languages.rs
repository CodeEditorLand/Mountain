//! # CreateEffectForRequest::Languages: the language-list method
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `Languages.GetAll`, the
//!   language-configuration / language-status methods
//!   `setLanguageConfiguration`, `changeLanguage`, `setLanguageStatus`,
//!   `removeLanguageStatus`, and the tokenization queries
//!   `computeFullSyntaxHighlighting` and `tokensAtPosition`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect that merges contributed languages from all
//!   scanned extensions into one list.
//! - `MUST` merge `aliases`, `extensions`, `filenames`, `filenamePatterns` and
//!   `mimetypes` as de-duplicated arrays and keep the first non-null
//!   `configuration`.
//! - Refuses any other method with `Matches == false` and `CreateEffect ==
//!   None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not write the merged list back or cache it; each call re-scans the
//!   extension snapshot.
//! - Skips entries with a missing or empty `id` or a non-array `languages`
//!   contribution.

/// Returns `true` when `MethodName` is `Languages.GetAll`.
pub fn Matches(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Languages").contains(&MethodName)
}

use std::{collections::HashMap, sync::Arc};

use serde_json::{Value, json};

use tauri::{Emitter, Runtime};

use crate::{Track::Effect::MappedEffectType::MappedEffect, dev_log};

/// Builds the `Languages.GetAll` effect, or returns `None` for a method this
/// module does not handle.
///
/// # Errors
///
/// The effect currently resolves to `Ok`; an unknown method returns `None`
/// before an effect is built.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"Languages.GetAll" => {
			effect!(run_time, {
				let Parameters = Parameters.clone();

				let scanned = run_time
					.Environment
					.ApplicationState
					.Extension
					.ScannedExtensions
					.ScannedExtensions
					.clone();

				let Snapshot:HashMap<String, crate::ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO> = scanned
					.range_cloned::<String, _>(..)
					.collect();

				let mut merged:HashMap<String, serde_json::Map<String, Value>> =
					HashMap::new();

				for Dto in Snapshot.values() {
					let Contributes =
						M!(Take_Some_Or(Dto.Contributes.as_ref(), c, continue));

					let Languages =
						M!(Contributes |> Key("languages") |> Listed);

					let Languages = M!(Let_Some(Languages, Languages, {
						continue;
					}));

					for Entry in Languages {
						let ID = match M!(Entry |> Key("id") |> Texted) {
							Some(id) if !id.is_empty() => id.to_string(),
							_ => continue,
						};

						let Existing =
							merged.entry(ID.clone()).or_insert_with(|| {
								let mut seed = serde_json::Map::new();

								seed.insert("id".to_string(), json!(ID));

								seed.insert("aliases".to_string(), json!([]));

								seed.insert(
									"extensions".to_string(),

									json!([]),
								);

								seed.insert("filenames".to_string(), json!([]));

								seed.insert(
									"filenamePatterns".to_string(),

									json!([]),
								);

								seed.insert("mimetypes".to_string(), json!([]));

								seed.insert(
									"configuration".to_string(),

									Value::Null,
								);

								seed
							});

						let merge_array =
							|Target:&mut serde_json::Map<String, Value>,
							 key:&str,
							 incoming:&Value| {
								let incoming_arr = M!(Let_Some(
									incoming.get(key).and_then(Value::as_array),

									incoming_arr,

									{
										return;
									}
								));

								let bucket = Target
									.entry(key.to_string())
									.or_insert_with(|| json!([]));

								match bucket.as_array_mut() {
									Some(bucket_arr) => {
										for v in incoming_arr {
											if !bucket_arr
												.iter()
												.any(|e| e == v)

											{
												bucket_arr.push(v.clone());
											}
										}
									},

									None => {},
								}
							};

						merge_array(Existing, "aliases", Entry);

						merge_array(Existing, "extensions", Entry);

						merge_array(Existing, "filenames", Entry);

						merge_array(Existing, "filenamePatterns", Entry);

						merge_array(Existing, "mimetypes", Entry);

						if M!(Existing
							|> Key("configuration")
							|> Map(Value::is_null)
							|> Or(true))

						{
							match M!(Entry |> Key("configuration")) {
								Some(cfg) => {
									Existing.insert(
										"configuration".to_string(),

										cfg.clone(),
									);
								},

								None => {},
							}
						}
					}
				}

				let result:Vec<Value> =
					merged.into_values().map(Value::Object).collect();

				dev_log!(
					"ipc",

					"[Languages.GetAll] returning {} languages",

					result.len()
				);

				Ok(json!(result))
			})
		},

		// MainThreadLanguageFeaturesShape.$setLanguageConfiguration(handle,
		// languageId, configuration): Sky applies the configuration to
		// Monaco through `sky://language/configure`.
		"setLanguageConfiguration" => {
			effect!(run_time, {
				let (LanguageID, Configuration) = match Parameters.as_object()

				{
					Some(Object) => {
						let ID = Object
							.get("languageId")
							.or_else(|| Object.get("language"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string();

						let Config = Object
							.get("configuration")
							.cloned()
							.unwrap_or(Value::Null);

						(ID, Config)
					},

					None => {
						let ID = Parameters
							.get(1)
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string();

						let Config =
							Parameters.get(2).cloned().unwrap_or(Value::Null);

						(ID, Config)
					},
				};

				let _ = run_time
					.Environment
					.ApplicationHandle
					.emit(
						"sky://language/configure",

						json!({
							"configuration": Configuration,
							"language": LanguageID,
							"languageId": LanguageID,
						}),
					);

				Ok(json!(null))
			})
		},

		// MainThreadLanguagesShape.$changeLanguage(resource, languageId).
		"changeLanguage" => {
			effect!(run_time, {
				let URI = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let LanguageID = Parameters
					.get(1)
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let _ = run_time
					.Environment
					.ApplicationHandle
					.emit(
						"sky://languages/setDocumentLanguage",

						json!({
							"languageId": LanguageID,
							"uri": URI,
						}),
					);

				Ok(json!(null))
			})
		},

		// MainThreadLanguagesShape.$setLanguageStatus / $removeLanguageStatus:
		// no language-status registry in Mountain yet; acknowledged.
		"setLanguageStatus" | "removeLanguageStatus" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// MainThreadLanguagesShape.$computeFullSyntaxHighlighting(source,
		// languageId): Mountain has no TextMate tokenizer; answer with the
		// empty token list and colour map the DTO requires instead of failing
		// the awaited call.
		"computeFullSyntaxHighlighting" => {
			effect!(_run_time, {
				Ok(json!({ "colorMap": [], "tokens": [] }))
			})
		},

		// MainThreadLanguagesShape.$tokensAtPosition(resource, position):
		// no tokenizer is available to classify the token, so the optional
		// result is `undefined` (`null` on the wire).
		"tokensAtPosition" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		_ => None,
	}
}
