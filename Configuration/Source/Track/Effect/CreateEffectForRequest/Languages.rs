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
//! - `setLanguageConfiguration`, `changeLanguage`, `setLanguageStatus`,
//!   `removeLanguageStatus` and `computeFullSyntaxHighlighting` delegate to the
//!   matching `LanguageFeature::Registry::Trait` method on the run-time
//!   environment; provider errors propagate as effect error strings.
//! - `setLanguageConfiguration` also mirrors the configuration's `wordPattern`
//!   (`{ pattern, flags }` from the ext host `IRegExpDto`) to the ext host
//!   through `MainThreadServices::SendSetWordDefinitions`
//!   (`ExtHostLanguageFeatures$setWordDefinitions([{ languageId, regexSource,
//!   regexFlags }])`) so `ExtHostDocuments` uses the real word definition.
//!   Configurations without a `wordPattern` send nothing.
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

use std::collections::HashMap;

use Common::LanguageFeature::{DTO::LanguageStatusItem, Registry::Trait as _};
use serde_json::{Value, json};
use tauri::Runtime;
use url::Url;

use crate::{Track::Effect::MappedEffectType::MappedEffect, dev_log};

/// Reads a URI-shaped value (bare string or `UriComponents` object) into a
/// parseable URL.
fn UrlOf(Value:&Value) -> Option<Url> {
	let Text = match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				External.to_string()
			} else if let Some(Value_) =
				Object.get("value").and_then(Value::as_str)
			{
				Value_.to_string()
			} else {
				let Scheme = Object
					.get("scheme")
					.and_then(Value::as_str)
					.unwrap_or("file");

				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				format!("{}://{}{}", Scheme, Authority, Path)
			}
		},

		_ => return None,
	};

	match Text.is_empty() {
		true => None,

		false => Url::parse(&Text).ok(),
	}
}

/// Maps the extension host's `ILanguageStatusDto` shape onto the common
/// language status item DTO.
///
/// The ext host serialises the item text as `label` and sends the VS Code
/// `Severity` discriminant (1 Information, 2 Warning, 3 Error).
fn LanguageStatusItemOf(Status:&Value) -> LanguageStatusItem::Struct {
	let Severity = match Status.get("severity").and_then(Value::as_u64) {
		Some(3) => LanguageStatusItem::LanguageStatusSeverity::Error,

		Some(2) => LanguageStatusItem::LanguageStatusSeverity::Warning,

		_ => LanguageStatusItem::LanguageStatusSeverity::Information,
	};

	LanguageStatusItem::Struct {
		AccessibilityInformation:Status
			.get("accessibilityInformation")
			.or_else(|| Status.get("accessibilityInfo"))
			.filter(|Value_| !Value_.is_null())
			.cloned(),

		Busy:Status.get("busy").and_then(Value::as_bool).unwrap_or(false),

		Command:Status
			.get("command")
			.filter(|Value_| !Value_.is_null())
			.cloned(),

		Detail:Status.get("detail").and_then(Value::as_str).map(str::to_string),

		ID:Status.get("id").and_then(Value::as_str).unwrap_or("").to_string(),

		Name:Status.get("name").and_then(Value::as_str).map(str::to_string),

		Selector:Status.get("selector").cloned().unwrap_or(Value::Null),

		Severity,

		Text:Status
			.get("text")
			.or_else(|| Status.get("label"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),
	}
}

/// Reads the numeric language-status handle from the first positional argument
/// or the named `handle` field.
fn StatusHandleOf(Parameters:&Value) -> u32 {
	match Parameters {
		Value::Array(Items) => {
			Items.first().and_then(Value::as_u64).unwrap_or(0) as u32
		},

		Value::Object(Object) => {
			Object.get("handle").and_then(Value::as_u64).unwrap_or(0) as u32
		},

		_ => 0,
	}
}

/// Reads `(source, languageId)` from the positional
/// `[source, languageId]` or object `{ source, languageId | language }` shape.
fn SourceAndLanguageOf(Parameters:&Value) -> (String, String) {
	match Parameters {
		Value::Array(Items) => {
			(
				Items.first().and_then(Value::as_str).unwrap_or("").to_string(),
				Items.get(1).and_then(Value::as_str).unwrap_or("").to_string(),
			)
		},

		Value::Object(Object) => {
			(
				Object
					.get("source")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Object
					.get("languageId")
					.or_else(|| Object.get("language"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		_ => (String::new(), String::new()),
	}
}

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
							super::MainThread::MainThreadServices::SendSetWordDefinitions(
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

				let Some(URI) = UrlOf(&RawResource) else {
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
				let Handle = StatusHandleOf(&Parameters);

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

				let Item = LanguageStatusItemOf(&Status);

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
				let Handle = StatusHandleOf(&Parameters);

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
				let (Source, LanguageID) = SourceAndLanguageOf(&Parameters);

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
