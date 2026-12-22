//! # CreateEffectForRequest::MainThread::MainThreadLanguageModels: stateful language-model and tool family
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread language-model, tool,
//!   embedding, AI related-information and AI settings-search methods
//!   (`registerLanguageModelProvider`, `onLMProviderChange`,
//!   `tryStartChatRequest`, `reportResponsePart`, `reportResponseDone`,
//!   `cancelLanguageModelChatRequest`, `selectChatModels`, `countTokens`,
//!   `countTokensForInvocation`, `fileIsIgnored`, `registerFileIgnoreProvider`,
//!   `unregisterFileIgnoreProvider`, `registerTool`, `registerToolWithDefinition`,
//!   `unregisterTool`, `invokeTool`, `acceptToolProgress`, `getTools`,
//!   `registerEmbeddingProvider`, `unregisterEmbeddingProvider`,
//!   `computeEmbeddings`, `registerAiEmbeddingVectorProvider`,
//!   `unregisterAiEmbeddingVectorProvider`, `registerAiRelatedInformationProvider`,
//!   `unregisterAiRelatedInformationProvider`, `getAiRelatedInformation`,
//!   `registerAiSettingsSearchProvider`, `unregisterAiSettingsSearchProvider` and
//!   `handleSearchResult`).
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in
//!   `ApplicationState.Feature.MainThread.LanguageModels`: providers, tools,
//!   embedding/AI provider registrations, chat requests, streamed response
//!   parts, tool invocations and settings-search results.
//! - `MUST` answer awaited calls with typed values: `getTools` returns the
//!   registered tool DTOs, `invokeTool` records the invocation and returns an
//!   empty `{ content: [] }` result, `countTokens`/
//!   `countTokensForInvocation` return a length-based estimate, and the
//!   remaining notifications return `null`.
//! - Refuses an empty id by dropping the update (mechanism: `if` guards).
//!
//! ## Limits
//!
//! - Does not run extension-owned model providers or tool handlers: the
//!   extension host owns the callbacks, so `selectChatModels` returns `[]`,
//!   `computeEmbeddings` returns `[]`, `getAiRelatedInformation` returns `[]`
//!   and `invokeTool` returns an empty content list.
//! - `fileIsIgnored` returns `false`: the ignore decision needs a reverse call
//!   to the registered provider that Mountain does not issue.
//! - Token counts are byte-length estimates, not model tokenizer output.

use serde_json::{Value, json};
use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect;

/// Reads a handle-ish value (string, number or `{ external/value/path/id }`)
/// into its string form.
fn KeyText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Object(Object) => Object
			.get("external")
			.or_else(|| Object.get("value"))
			.or_else(|| Object.get("path"))
			.or_else(|| Object.get("fsPath"))
			.or_else(|| Object.get("id"))
			.or_else(|| Object.get("handle"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		_ => String::new(),
	}
}

/// Reads the positional argument at `Index` as text.
fn KeyAt(Parameters:&Value, Index:usize) -> String {
	KeyText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

/// Reads the positional argument at `Index` as an owned value.
fn ValueAt(Parameters:&Value, Index:usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Estimates a token count from the serialized size of a value.
fn EstimateTokens(Value:&Value) -> u64 {
	let Length = match Value {
		Value::String(Text) => Text.len(),

		_ => Value.to_string().len(),
	};

	((Length / 4) as u64).max(1)
}

/// Extracts an array from a bare array or a `{ value: [...] }` envelope.
fn ArrayOf(Raw:&Value) -> Vec<Value> {
	Raw
		.get("value")
		.and_then(Value::as_array)
		.cloned()
		.or_else(|| Raw.as_array().cloned())
		.unwrap_or_default()
}

/// Returns whether `MethodName` belongs to the language-model family.
pub fn Matches(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"registerLanguageModelProvider"
			| "onLMProviderChange"
			| "tryStartChatRequest"
			| "reportResponsePart"
			| "reportResponseDone"
			| "cancelLanguageModelChatRequest"
			| "selectChatModels"
			| "countTokens"
			| "countTokensForInvocation"
			| "fileIsIgnored"
			| "registerFileIgnoreProvider"
			| "unregisterFileIgnoreProvider"
			| "registerTool"
			| "registerToolWithDefinition"
			| "unregisterTool"
			| "invokeTool"
			| "acceptToolProgress"
			| "getTools"
			| "registerEmbeddingProvider"
			| "unregisterEmbeddingProvider"
			| "computeEmbeddings"
			| "registerAiEmbeddingVectorProvider"
			| "unregisterAiEmbeddingVectorProvider"
			| "registerAiRelatedInformationProvider"
			| "unregisterAiRelatedInformationProvider"
			| "getAiRelatedInformation"
			| "registerAiSettingsSearchProvider"
			| "unregisterAiSettingsSearchProvider"
			| "handleSearchResult"
	)
}

/// Builds the language-model effect for `MethodName`, or `None` when not
/// matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"registerLanguageModelProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Vendor = KeyAt(&Parameters, 0);

				if !Vendor.is_empty() {
					State.Providers.Insert(
						Vendor.clone(),
						json!({
							"registeredAt": NowMillis(),
							"vendor": Vendor,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"onLMProviderChange" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Vendor = KeyAt(&Parameters, 0);

				State.Providers.UpdateEntry(&Vendor, |Provider| {
					Provider.insert("changedAt".to_string(), json!(NowMillis()));
				});

				Ok(json!(null))
			})
		},

		"tryStartChatRequest" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let From = ValueAt(&Parameters, 0);

				let ModelID = KeyAt(&Parameters, 1);

				let RequestID = KeyAt(&Parameters, 2);

				let Messages = ArrayOf(&ValueAt(&Parameters, 3));

				let Options = ValueAt(&Parameters, 4);

				if !RequestID.is_empty() {
					State.ChatRequests.Insert(
						RequestID.clone(),
						json!({
							"from": From,
							"messages": Messages,
							"modelId": ModelID,
							"options": Options,
							"requestId": RequestID,
							"startedAt": NowMillis(),
							"status": "started",
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"reportResponsePart" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				let Parts = ArrayOf(&ValueAt(&Parameters, 1));

				if !RequestID.is_empty() {
					for Part in Parts {
						State.Responses.Append(RequestID.clone(), Part);
					}

					State.ChatRequests.UpdateEntry(&RequestID, |Request| {
						Request.insert("status".to_string(), json!("streaming"));

						let Count = Request
							.get("partCount")
							.and_then(Value::as_u64)
							.unwrap_or(0)
							+ 1;

						Request.insert("partCount".to_string(), json!(Count));
					});
				}

				Ok(json!(null))
			})
		},

		"reportResponseDone" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				let Error = ValueAt(&Parameters, 1);

				if !RequestID.is_empty() {
					let Failed = !Error.is_null();

					State.ChatRequests.UpdateEntry(&RequestID, |Request| {
						Request.insert(
							"status".to_string(),
							json!(if Failed { "errored" } else { "done" }),
						);

						Request.insert("error".to_string(), Error.clone());

						Request.insert(
							"finishedAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				Ok(json!(null))
			})
		},

		"cancelLanguageModelChatRequest" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				if !RequestID.is_empty() {
					State.ChatRequests.UpdateEntry(&RequestID, |Request| {
						Request.insert("cancelled".to_string(), json!(true));

						Request.insert(
							"cancelledAt".to_string(),
							json!(NowMillis()),
						);

						if Request
							.get("status")
							.and_then(Value::as_str)
							.is_some_and(|Status| {
								Status == "started" || Status == "streaming"
							})
						{
							Request.insert(
								"status".to_string(),
								json!("cancelled"),
							);
						}
					});
				}

				Ok(json!(null))
			})
		},

		"selectChatModels" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Selector = ValueAt(&Parameters, 0);

				let Vendor = Selector
					.get("vendor")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !Vendor.is_empty() {
					State.SelectedModels.Insert(
						Vendor,
						json!({
							"selector": Selector,
							"selectedAt": NowMillis(),
						}),
					);
				}

				Ok(json!([]))
			})
		},

		"countTokens" => {
			effect!(_run_time, {
				Ok(json!(EstimateTokens(&ValueAt(&Parameters, 1))))
			})
		},

		"countTokensForInvocation" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let CallID = KeyAt(&Parameters, 0);

				let Input = ValueAt(&Parameters, 1);

				let Count = EstimateTokens(&Input);

				if !CallID.is_empty() {
					State.ToolInvocations.UpdateEntry(&CallID, |Invocation| {
						Invocation.insert("tokenCount".to_string(), json!(Count));
					});
				}

				Ok(json!(Count))
			})
		},

		"fileIsIgnored" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let URI = KeyAt(&Parameters, 0);

				State.FileIgnoreProviders.Increment("queries");

				State.FileIgnoreProviders.Append(
					"queriedUris",
					json!({ "uri": URI, "at": NowMillis() }),
				);

				Ok(json!(false))
			})
		},

		"registerFileIgnoreProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.FileIgnoreProviders.Insert(
						Handle.clone(),
						json!({ "handle": Handle, "registeredAt": NowMillis() }),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterFileIgnoreProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				State.FileIgnoreProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerTool" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let ID = KeyAt(&Parameters, 0);

				let Streaming = ValueAt(&Parameters, 1).as_bool().unwrap_or(false);

				if !ID.is_empty() {
					State.Tools.Insert(
						ID.clone(),
						json!({
							"displayName": ID,
							"id": ID,
							"inputSchema": {},
							"registeredAt": NowMillis(),
							"source": { "label": "", "type": "extension" },
							"streaming": Streaming,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"registerToolWithDefinition" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let ExtensionID = ValueAt(&Parameters, 0);

				let DTO = ValueAt(&Parameters, 1);

				let Streaming = ValueAt(&Parameters, 2).as_bool().unwrap_or(false);

				let ID = DTO
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					let mut Entry = DTO;

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert("extensionId".to_string(), ExtensionID);

						Object.insert("streaming".to_string(), json!(Streaming));

						Object.insert(
							"registeredAt".to_string(),
							json!(NowMillis()),
						);
					}

					State.Tools.Insert(ID, Entry);
				}

				Ok(json!(null))
			})
		},

		"unregisterTool" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				State.Tools.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"invokeTool" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Request = ValueAt(&Parameters, 0);

				let ToolID = Request
					.get("toolId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let CallID = Request
					.get("callId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !CallID.is_empty() {
					State.ToolInvocations.Insert(
						CallID.clone(),
						json!({
							"callId": CallID,
							"chatRequestId": Request.get("chatRequestId").cloned().unwrap_or(Value::Null),
							"knownTool": State.Tools.Contains(&ToolID),
							"parameters": Request.get("parameters").cloned().unwrap_or(Value::Null),
							"startedAt": NowMillis(),
							"status": "invoked",
							"toolId": ToolID,
						}),
					);
				}

				Ok(json!({ "content": [] }))
			})
		},

		"acceptToolProgress" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let CallID = KeyAt(&Parameters, 0);

				let Progress = ValueAt(&Parameters, 1);

				if !CallID.is_empty() {
					State.ToolInvocations.UpdateEntry(&CallID, |Invocation| {
						Invocation.insert(
							"progress".to_string(),
							Progress.clone(),
						);

						Invocation.insert(
							"progressUpdatedAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				Ok(json!(null))
			})
		},

		"getTools" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				Ok(Value::Array(State.Tools.Values()))
			})
		},

		"registerEmbeddingProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.EmbeddingProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"model": KeyAt(&Parameters, 1),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterEmbeddingProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				State.EmbeddingProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"computeEmbeddings" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Model = KeyAt(&Parameters, 0);

				let Input = ArrayOf(&ValueAt(&Parameters, 1));

				State.Embeddings.Insert(
					Model,
					json!({ "count": Input.len(), "computedAt": NowMillis() }),
				);

				Ok(json!([]))
			})
		},

		"registerAiEmbeddingVectorProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.AiEmbeddingVectorProviders.Insert(
						Handle.clone(),
						json!({ "handle": Handle, "registeredAt": NowMillis() }),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterAiEmbeddingVectorProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				State.AiEmbeddingVectorProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerAiRelatedInformationProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.RelatedInformationProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"registeredAt": NowMillis(),
							"type": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterAiRelatedInformationProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				State
					.RelatedInformationProviders
					.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"getAiRelatedInformation" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				State.RelatedInformation.Append(
					"queries",
					json!({
						"query": ValueAt(&Parameters, 0),
						"types": ValueAt(&Parameters, 1),
					}),
				);

				Ok(json!([]))
			})
		},

		"registerAiSettingsSearchProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.SettingsSearchProviders.Insert(
						Handle.clone(),
						json!({ "handle": Handle, "registeredAt": NowMillis() }),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterAiSettingsSearchProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				State.SettingsSearchProviders.Remove(&Handle);

				State.SettingsSearchResults.Remove(&Handle);

				Ok(json!(null))
			})
		},

		"handleSearchResult" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.SettingsSearchResults.Append(
						Handle,
						ValueAt(&Parameters, 1),
					);
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}
