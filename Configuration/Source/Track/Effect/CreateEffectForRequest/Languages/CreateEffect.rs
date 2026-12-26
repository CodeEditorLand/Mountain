//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::CreateEffect: language effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect that merges contributed languages from all scanned
//!   extensions into one list, and handles the language-configuration /
//!   language-status / tokenization methods.
//! - `MUST` merge `aliases`, `extensions`, `filenames`, `filenamePatterns` and
//!   `mimetypes` as de-duplicated arrays and keep the first non-null
//!   `configuration`.
//! - `setLanguageConfiguration`, `changeLanguage`, `setLanguageStatus`,
//!   `removeLanguageStatus` and `computeFullSyntaxHighlighting` delegate to the
//!   matching `LanguageFeature::Registry::Trait` method on the run-time
//!   environment; provider errors propagate as effect error strings.
//! - `setLanguageConfiguration` mirrors `wordPattern` to the ext host through
//!   `MainThread::Families::MainThreadServices::SendSetWordDefinitions::Fn`.
//!
//! ## Limits
//!
//! - Does not write the merged list back or cache it; each call re-scans the
//!   extension snapshot.
//! - Skips entries with a missing or empty `id` or a non-array `languages`
//!   contribution.

/// Builds the `Languages.GetAll` effect, or returns `None` for a method this
/// module does not handle.
///
/// # Errors
///
/// The effect currently resolves to `Ok`; an unknown method returns `None`
/// before an effect is built.
pub fn Fn<R:Runtime>(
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

				let Snapshot:HashMap<String, crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct> = scanned
					.range_cloned::<String, _>(..)
					.collect();

				let mut merged:HashMap<String, serde_json::Map<String, Value>> =
					HashMap::new();

				for DTO in Snapshot.values() {
					let Contributes =
						M!(Take_Some_Or(DTO.Contributes.as_ref(), c, continue));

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
				let (LanguageID, Configuration) = match Parameters.as_object() {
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

				run_time
					.Environment
					.SetLanguageConfiguration(
						LanguageID.clone(),

						Configuration.clone(),
					)
					.await
					.map_err(|Error| Error.to_string())?;

				if let Some(WordPattern) = Configuration.get("wordPattern") {
					let Source = WordPattern
						.get("pattern")
						.and_then(Value::as_str)
						.unwrap_or("");

					let Flags = WordPattern
						.get("flags")
						.and_then(Value::as_str)
						.unwrap_or("");

					if !LanguageID.is_empty() && !Source.is_empty() {
						let Definitions = json!([{
							"languageId": LanguageID,
							"regexFlags": Flags,
							"regexSource": Source,
						}]);

						if let Err(Error) =
							crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadServices::SendSetWordDefinitions::Fn(
								&run_time.Environment,

								Definitions,
							)
							.await
						{
							dev_log!(
								"language-features",

								"warn: [setLanguageConfiguration] setWordDefinitions failed: {}",

								Error
							);
						}
					}
				}

				Ok(json!(null))
			})
		},

		// MainThreadLanguagesShape.$changeLanguage(resource, languageId).
		"changeLanguage" => {
			effect!(run_time, {
				let RawResource = match Parameters.get(0) {
					Some(Resource) => Resource.clone(),

					None => {
						Parameters
							.get("resource")
							.or_else(|| Parameters.get("uri"))
							.cloned()
							.unwrap_or(Value::Null)
					},
				};

				let LanguageID = Parameters
					.get(1)
					.or_else(|| Parameters.get("languageId"))
					.or_else(|| Parameters.get("language"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Some(URI) = super::Mapping::URLOf::Fn(&RawResource) else {
					return Ok(Value::Null);
				};

				run_time
					.Environment
					.SetTextDocumentLanguage(URI, LanguageID)
					.await
					.map_err(|Error| Error.to_string())
			})
		},

		// MainThreadLanguagesShape.$setLanguageStatus(handle, status) and
		// $removeLanguageStatus(handle): the extension host assigns the
		// status-item handle, so the update upserts the item in Mountain's
		// language-status registry and removal disposes it by that handle.
		"setLanguageStatus" => {
			effect!(run_time, {
				let Handle = super::Parameters::StatusHandleOf::Fn(&Parameters);

				let Status = match &Parameters {
					Value::Array(Items) => {
						Items.get(1).cloned().unwrap_or(Value::Null)
					},

					Value::Object(Object) => {
						Object
							.get("status")
							.or_else(|| Object.get("item"))
							.cloned()
							.unwrap_or(Value::Null)
					},

					_ => Value::Null,
				};

				if !Status.is_object() {
					return Ok(Value::Null);
				}

				let Item = super::Mapping::LanguageStatusItemOf::Fn(&Status);

				run_time
					.Environment
					.UpdateLanguageStatusItem(Handle, Item)
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!(null))
			})
		},

		"removeLanguageStatus" => {
			effect!(run_time, {
				let Handle = super::Parameters::StatusHandleOf::Fn(&Parameters);

				run_time
					.Environment
					.DisposeLanguageStatusItem(Handle)
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!(null))
			})
		},

		// MainThreadLanguagesShape.$computeFullSyntaxHighlighting(source,
		// languageId): delegate to the trait method, which returns the
		// whole-source default token list and colour map.
		"computeFullSyntaxHighlighting" => {
			effect!(run_time, {
				let (Source, LanguageID) =
					super::Parameters::SourceAndLanguageOf::Fn(&Parameters);

				let Highlighting = run_time
					.Environment
					.ComputeFullSyntaxHighlighting(Source, LanguageID)
					.await
					.map_err(|Error| Error.to_string())?;

				serde_json::to_value(Highlighting)
					.map_err(|Error| Error.to_string())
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

use std::collections::HashMap;

use Common::LanguageFeature::Registry::Trait as _;

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect,
	dev_log,
};
