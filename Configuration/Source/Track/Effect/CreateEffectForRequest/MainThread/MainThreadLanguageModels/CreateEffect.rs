//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::CreateEffect: language-model effect constructor
//!
//! Reverse requests (`startChatRequest`, `provideLanguageModelChatInfo`,
//! `provideTokenLength`, `countTokensForInvocation`, `isFileIgnored`,
//! `invokeTool`, `provideAiEmbeddingVector`, `provideEmbeddings`,
//! `provideAiRelatedInformation`) go through `ReverseRequest`, which under
//! `ReactorProviders` is the shared protocol proactor helper
//! (`Protocols::Language_Model_Request`) and otherwise the original
//! `Utilities::ReverseRequest`; both keep the caller's timeout and error text.
//! `acceptResponsePart` and `acceptResponseDone` are manifest notifications:
//! under `ReactorProviders` + `ReactorBestEffort` they are submitted through
//! `Protocols::Notify_Best_Effort` with non-accepted outcomes logged; otherwise
//! they stay on the direct `SendNotification` route with transport failures
//! logged instead of silently discarded.

/// Builds the language-model effect for `MethodName`, or `None` when not
/// matched.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"registerLanguageModelProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Vendor = KeyAt(&Parameters, 0);

				if !Vendor.is_empty() {
					crate::MainThreadWrite!(
						State.Providers,
						Insert(
							Vendor.clone(),
							json!({
								"registeredAt": NowMillis(),
								"vendor": Vendor,
							}),
						)
					);

					super::Models::ChatModels::RefreshChatModelSet::Fn(
						&run_time,
					)
					.await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"onLMProviderChange" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Vendor = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.Providers,
					UpdateEntry(&Vendor, |Provider| {
						Provider.insert(
							"changedAt".to_string(),
							json!(NowMillis()),
						);
					})
				);

				super::Models::ChatModels::RefreshChatModelSet::Fn(&run_time)
					.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"tryStartChatRequest" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let From = ValueAt(&Parameters, 0);

				let ModelID = KeyAt(&Parameters, 1);

				let RequestID = KeyAt(&Parameters, 2);

				let MessagesRaw = ValueAt(&Parameters, 3);

				M!((super::Values::VerifyChatBinaryParts::Fn(
					&MessagesRaw,

					"messages",
				)) |> Context("tryStartChatRequest"))?;

				let Messages = super::Values::ArrayOf::Fn(&MessagesRaw);

				let Options = ValueAt(&Parameters, 4);

				if !RequestID.is_empty() {
					crate::MainThreadWrite!(
						State.ChatRequests,
						Insert(
							RequestID.clone(),
							json!({
								"from": From,
								"messages": Messages.clone(),
								"modelId": ModelID,
								"options": Options,
								"requestId": RequestID,
								"startedAt": NowMillis(),
								"status": "started",
							}),
						)
					);

					// Hand the request to the extension host's model provider:
					// `ExtHostChatProvider.$startChatRequest(modelId,
					// requestId, from, messages, options, token)`;
					// `MessagesRaw` keeps the `{ value, buffers }` envelope
					// when the ext host sent one.
					// The ext host streams parts back through
					// `reportResponsePart`/`reportResponseDone`.
					let Start = ReverseRequest(
						&run_time,
						"ExtHostChatProvider$startChatRequest",
						json!([
							ModelID,
							HandleValue(&RequestID),
							From,
							MessagesRaw,
							Options,
						]),
						15000,
					)
					.await;

					if let Err(Error) = Start {
						// The reactor command closure owns its captures; keep
						// the error for the returned failure text.
						let ErrorForUpdate = Error.clone();

						crate::MainThreadWrite!(
							State.ChatRequests,
							UpdateEntry(&RequestID, move |Request| {
								Request.insert(
									"error".to_string(),
									json!(ErrorForUpdate.clone()),
								);

								Request.insert(
									"status".to_string(),
									json!("errored"),
								);

								Request.insert(
									"finishedAt".to_string(),
									json!(NowMillis()),
								);
							})
						);

						return Err(format!(
							"tryStartChatRequest failed: {}",
							Error
						));
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"reportResponsePart" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				let ChunkRaw = ValueAt(&Parameters, 1);

				M!((super::Values::VerifyChatBinaryParts::Fn(
					&ChunkRaw,

					"responsePart",
				)) |> Context("reportResponsePart"))?;

				let Parts = super::Values::ArrayOf::Fn(&ChunkRaw);

				if !RequestID.is_empty() {
					for Part in &Parts {
						crate::MainThreadWrite!(
							State.Responses,
							Append(RequestID.clone(), Part.clone())
						);
					}

					crate::MainThreadWrite!(
						State.ChatRequests,
						UpdateEntry(&RequestID, |Request| {
							let Cancelled = Request
								.get("cancelled")
								.and_then(Value::as_bool)
								.unwrap_or(false);

							let Status = Request
								.get("status")
								.and_then(Value::as_str)
								.unwrap_or("");

							let Terminal = matches!(
								Status,
								"done" | "errored" | "cancelled"
							);

							if !Cancelled && !Terminal {
								Request.insert(
									"status".to_string(),
									json!("streaming"),
								);
							}

							let Count = Request
								.get("partCount")
								.and_then(Value::as_u64)
								.unwrap_or(0)
								+ 1;

							Request
								.insert("partCount".to_string(), json!(Count));
						})
					);

					// Deliver the chunk to the requesting extension:
					// `ExtHostChatProvider.$acceptResponsePart(requestId,
					// chunk)`; `ChunkRaw` keeps the `{ value, buffers }`
					// envelope when the ext host sent one. A manifest
					// notification, never a request: under `ReactorProviders`
					// + `ReactorBestEffort` submit it verbatim to the bounded
					// best-effort notification proactor and log a non-accepted
					// outcome; otherwise keep the direct `SendNotification`
					// and log a failure.
					let AcceptWire = "ExtHostChatProvider$acceptResponsePart";

					let AcceptPayload =
						json!([HandleValue(&RequestID), ChunkRaw]);

					#[cfg(all(
						feature = "ReactorProviders",
						feature = "ReactorBestEffort"
					))]
					{
						let Submitted =
							crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
								AcceptWire,
								AcceptPayload,
							);

						if let Some(Detail) =
							crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
								&Submitted,
							)
						{
							crate::dev_log!(
								"cocoon",
								"warn: [MainThreadLanguageModels] {} \
								 notification not accepted: {}",
								AcceptWire,
								Detail
							);
						}
					}

					#[cfg(not(all(
						feature = "ReactorProviders",
						feature = "ReactorBestEffort"
					)))]
					{
						M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),
							AcceptWire.to_string(),
							AcceptPayload,
						)
						.await |> Best_Effort(|Error| crate::dev_log!(
							"cocoon",
							"warn: [MainThreadLanguageModels] {} \
							 notification failed: {:?}",
							AcceptWire,
							Error
						)));
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"reportResponseDone" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				let Error = ValueAt(&Parameters, 1);

				if !RequestID.is_empty() {
					let Failed = !Error.is_null();

					let Cancelled = State
						.ChatRequests
						.Get(&RequestID)
						.and_then(|Request| {
							Request.get("cancelled").and_then(Value::as_bool)
						})
						.unwrap_or(false);

					// The reactor command closure owns its captures; keep the
					// error for the `$acceptResponseDone` reply below.
					let ErrorForUpdate = Error.clone();

					crate::MainThreadWrite!(
						State.ChatRequests,
						UpdateEntry(&RequestID, move |Request| {
							Request.insert(
								"status".to_string(),
								json!(if Cancelled {
									"cancelled"
								} else if Failed {
									"errored"
								} else {
									"done"
								}),
							);

							Request.insert(
								"error".to_string(),
								ErrorForUpdate.clone(),
							);

							Request.insert(
								"finishedAt".to_string(),
								json!(NowMillis()),
							);
						})
					);

					// Resolve/reject the requesting extension's stream:
					// `ExtHostChatProvider.$acceptResponseDone(requestId,
					// error)`. A manifest notification, never a request: under
					// `ReactorProviders` + `ReactorBestEffort` submit it
					// verbatim to the bounded best-effort notification proactor
					// and log a non-accepted outcome; otherwise keep the direct
					// `SendNotification` and log a failure.
					let DoneWire = "ExtHostChatProvider$acceptResponseDone";

					let DonePayload = json!([HandleValue(&RequestID), Error]);

					#[cfg(all(
						feature = "ReactorProviders",
						feature = "ReactorBestEffort"
					))]
					{
						let Submitted =
							crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
								DoneWire,
								DonePayload,
							);

						if let Some(Detail) =
							crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
								&Submitted,
							)
						{
							crate::dev_log!(
								"cocoon",
								"warn: [MainThreadLanguageModels] {} \
								 notification not accepted: {}",
								DoneWire,
								Detail
							);
						}
					}

					#[cfg(not(all(
						feature = "ReactorProviders",
						feature = "ReactorBestEffort"
					)))]
					{
						M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),
							DoneWire.to_string(),
							DonePayload,
						)
						.await |> Best_Effort(|Error| crate::dev_log!(
							"cocoon",
							"warn: [MainThreadLanguageModels] {} \
							 notification failed: {:?}",
							DoneWire,
							Error
						)));
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"cancelLanguageModelChatRequest" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				if !RequestID.is_empty() {
					crate::MainThreadWrite!(
						State.ChatRequests,
						UpdateEntry(&RequestID, |Request| {
							Request
								.insert("cancelled".to_string(), json!(true));

							Request.insert(
								"cancelledAt".to_string(),
								json!(NowMillis()),
							);

							if Request
								.get("status")
								.and_then(Value::as_str)
								.is_some_and(|Status| {
									Status == "started" || Status == "streaming"
								}) {
								Request.insert(
									"status".to_string(),
									json!("cancelled"),
								);
							}
						})
					);

					// Cancel the extension-owned provider token:
					// `ExtHostChatProvider.$cancelLanguageModelChatRequest`.
					// A manifest notification, never a request: under
					// `ReactorProviders` + `ReactorBestEffort` submit it
					// verbatim to the bounded best-effort notification
					// proactor and log a non-accepted outcome; otherwise keep
					// the direct `SendNotification` and log a failure.
					let CancelWire =
						"ExtHostChatProvider$cancelLanguageModelChatRequest";

					let CancelPayload = json!([HandleValue(&RequestID)]);

					#[cfg(all(
						feature = "ReactorProviders",
						feature = "ReactorBestEffort"
					))]
					{
						let Submitted =
							crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
								CancelWire,

								CancelPayload,
							);

						if let Some(Detail) =
							crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
								&Submitted,
							)
						{
							crate::dev_log!(
								"cocoon",

								"warn: [MainThreadLanguageModels] {} \
								 notification not accepted: {}",
								CancelWire,

								Detail
							);
						}
					}

					#[cfg(not(all(
						feature = "ReactorProviders",
						feature = "ReactorBestEffort"
					)))]
					{
						M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),
							CancelWire.to_string(),
							CancelPayload,
						)
						.await |> Best_Effort(|Error| crate::dev_log!(
							"cocoon",
							"warn: [MainThreadLanguageModels] {} \
							 notification failed: {:?}",
							CancelWire,
							Error
						)));
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"selectChatModels" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Selector = ValueAt(&Parameters, 0);

				let Vendor = Selector
					.as_str()
					.map(str::to_string)
					.unwrap_or_else(|| {
						Selector
							.get("vendor")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					});

				let WantedID = Selector
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let WantedFamily = Selector
					.get("family")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Requester =
					Selector.get("extension").map(KeyText).unwrap_or_default();

				// Remember every extension that resolved chat models so an
				// authentication session change can push the revoked/restored
				// access list back to the ext host (`$updateModelAccesslist`).
				if !Requester.is_empty() {
					let mut Requesters:Vec<String> = State
						.SelectedModels
						.Get("accessRequesters")
						.and_then(|Value_| Value_.as_array().cloned())
						.map(|Items| {
							Items
								.iter()
								.filter_map(Value::as_str)
								.map(str::to_string)
								.collect()
						})
						.unwrap_or_default();

					if !Requesters.contains(&Requester) {
						Requesters.push(Requester.clone());
						crate::MainThreadWrite!(
							State.SelectedModels,
							Insert(
								"accessRequesters".to_string(),
								json!(Requesters),
							)
						);
					}
				}
				crate::MainThreadWrite!(
					State.SelectedModels,
					Insert(
						"selector".to_string(),
						json!({
							"selector": Selector.clone(),
							"selectedAt": NowMillis(),
						}),
					)
				);

				// Ask every registered vendor's ext-host model provider for its
				// models: `ExtHostChatProvider.$provideLanguageModelChatInfo`
				// also fills the ext host's `_localModels` cache, and its
				// `identifier` values are what `$selectChatModels` returns.
				let Vendors:Vec<String> = State
					.Providers
					.Keys()
					.into_iter()
					.filter(|Key| {
						if Vendor.is_empty() {
							return true;
						}

						Key == &Vendor
							|| State
								.Providers
								.Get(Key)
								.and_then(|Entry| {
									Entry
										.get("vendor")
										.and_then(Value::as_str)
										.map(|Text| Text == Vendor.as_str())
								})
								.unwrap_or(false)
					})
					.collect();

				let mut Identifiers:Vec<Value> = Vec::new();

				let mut AccessEntries:Vec<Value> = Vec::new();

				let mut AccessSeen:Vec<String> = Vec::new();

				for VendorKey in Vendors {
					let VendorName = State
						.Providers
						.Get(&VendorKey)
						.and_then(|Entry| {
							Entry
								.get("vendor")
								.and_then(Value::as_str)
								.map(str::to_string)
						})
						.unwrap_or_else(|| VendorKey.clone());

					let Ok(Answer) = ReverseRequest(
						&run_time,
						"ExtHostChatProvider$provideLanguageModelChatInfo",
						json!([VendorName, { "silent": true }]),
						15000,
					)
					.await
					else {
						continue;
					};

					let Some(Models) = Answer.as_array() else {
						continue;
					};

					for Model in Models {
						let Metadata = Model
							.get("metadata")
							.cloned()
							.unwrap_or(Value::Null);

						let ModelID = Metadata
							.get("id")
							.and_then(Value::as_str)
							.unwrap_or("");

						let Family = Metadata
							.get("family")
							.and_then(Value::as_str)
							.unwrap_or("");

						if !WantedID.is_empty() && ModelID != WantedID.as_str()
						{
							continue;
						}

						if !WantedFamily.is_empty()
							&& Family != WantedFamily.as_str()
						{
							continue;
						}

						let Some(Identifier) = Model.get("identifier") else {
							continue;
						};

						if let Some(Text) = Identifier.as_str() {
							crate::MainThreadWrite!(
								State.SelectedModels,
								Insert(Text.to_string(), Model.clone())
							);
						}

						// Mirror vanilla MainThreadLanguageModels'
						// `_registerAuthenticationProvider`: an extension
						// with a stored internal auth session may use the
						// provider extension's models.
						if !Requester.is_empty() {
							let ProviderExtension = Metadata
								.get("extension")
								.map(KeyText)
								.unwrap_or_default();

							let HasAuth = Metadata
								.get("auth")
								.map(|Auth| !Auth.is_null())
								.unwrap_or(false);

							if HasAuth
								&& !ProviderExtension.is_empty()
								&& ProviderExtension != Requester
								&& !AccessSeen.contains(&ProviderExtension)
								&& super::Models::ChatModels::HasAuthSession::Fn(
									&run_time,
									&ProviderExtension,
								) {
								AccessSeen.push(ProviderExtension.clone());

								AccessEntries.push(json!({
									"enabled": true,
									"from": super::Models::ChatModels::IdentifierRecord::Fn(&Requester),
									"to": super::Models::ChatModels::IdentifierRecord::Fn(&ProviderExtension),
								}));
							}
						}

						Identifiers.push(Identifier.clone());
					}
				}

				super::Models::ChatModels::NotifyModelAccessChanged::Fn(
					AccessEntries,
				)
				.await;

				Ok(Value::Array(Identifiers))
			})
		},

		"countTokens" => {
			effect!(run_time, {
				let ModelID = KeyAt(&Parameters, 0);

				let Input = ValueAt(&Parameters, 1);

				if !ModelID.is_empty() {
					let Text = match &Input {
						Value::String(Text) => Text.clone(),

						_ => Input.to_string(),
					};

					if let Ok(Answer) = ReverseRequest(
						&run_time,
						"ExtHostChatProvider$provideTokenLength",
						json!([ModelID, Text]),
						5000,
					)
					.await
					{
						if let Some(Count) = Answer.as_u64() {
							return Ok(json!(Count));
						}

						if let Some(Count) = Answer.as_f64() {
							return Ok(json!(Count.max(0.0) as u64));
						}
					}
				}

				Ok(json!(super::Values::EstimateTokens::Fn(&Input)))
			})
		},

		"countTokensForInvocation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let CallID = KeyAt(&Parameters, 0);

				let Input = ValueAt(&Parameters, 1);

				let mut Count = super::Values::EstimateTokens::Fn(&Input);

				if !CallID.is_empty() {
					if let Ok(Answer) = ReverseRequest(
						&run_time,
						"ExtHostLanguageModelTools$countTokensForInvocation",
						json!([CallID.clone(), Input.clone()]),
						5000,
					)
					.await
					{
						if let Some(Value_) = Answer.as_u64() {
							Count = Value_;
						} else if let Some(Value_) = Answer.as_f64() {
							Count = Value_.max(0.0) as u64;
						}
					}
					crate::MainThreadWrite!(
						State.ToolInvocations,
						UpdateEntry(&CallID, move |Invocation| {
							Invocation
								.insert("tokenCount".to_string(), json!(Count));
						})
					);
				}

				Ok(json!(Count))
			})
		},

		"fileIsIgnored" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let URI = KeyAt(&Parameters, 0);

				let URIValue =
					Parameters.get(0).cloned().unwrap_or(Value::Null);
				crate::MainThreadWrite!(
					State.FileIgnoreProviders,
					Increment("queries")
				);
				crate::MainThreadWrite!(
					State.FileIgnoreProviders,
					Append(
						"queriedUris",
						json!({ "uri": URI, "at": NowMillis() }),
					)
				);

				// The trait impl asks every registered ext-host ignored-file
				// provider first (`ExtHostChatProvider.$isFileIgnored`) and
				// falls back to the local pattern decision. A URI that cannot
				// be parsed is still offered to the providers verbatim.
				let Ignored = match super::Values::URLOfValue::Fn(&URIValue) {
					Some(URI) => {
						run_time
							.Environment
							.IsFileIgnored(URI)
							.await
							.unwrap_or(false)
					},

					None => {
						let mut Matched = false;

						for Key in State.FileIgnoreProviders.Keys() {
							let IsProvider = State
								.FileIgnoreProviders
								.Get(&Key)
								.and_then(|Entry| Entry.get("handle").cloned())
								.is_some();

							if !IsProvider {
								continue;
							}

							if let Ok(Answer) = ReverseRequest(
								&run_time,
								"ExtHostChatProvider$isFileIgnored",
								json!([HandleValue(&Key), URIValue]),
								5000,
							)
							.await
							{
								if Answer.as_bool() == Some(true) {
									Matched = true;

									break;
								}
							}
						}

						Matched
					},
				};

				Ok(json!(Ignored))
			})
		},

		"registerFileIgnoreProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					let mut Entry = State
						.FileIgnoreProviders
						.Get(&Handle)
						.unwrap_or_else(|| json!({}));

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							"handle".to_string(),
							json!(Handle.clone()),
						);

						Object.insert(
							"registeredAt".to_string(),
							json!(NowMillis()),
						);

						Object.insert(
							"sidecar".to_string(),
							json!("cocoon-main"),
						);

						Object
							.entry("patterns".to_string())
							.or_insert_with(|| json!([]));

						Object
							.entry("uris".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Options) = Parameters.get(1).cloned() {
							if let Some(Source) = Options.as_object() {
								for Key in [
									"patterns",
									"globs",
									"uris",
									"ignoredUris",
									"files",
									"prefixes",
									"paths",
									"extensions",
									"suffixes",
								] {
									if let Some(Value_) = Source.get(Key) {
										Object.insert(
											Key.to_string(),
											Value_.clone(),
										);
									}
								}

								if let Some(Flag) = Source
									.get("ignoreAll")
									.and_then(Value::as_bool)
								{
									Object.insert(
										"ignoreAll".to_string(),
										json!(Flag),
									);
								}
							} else if let Some(Array) = Options.as_array() {
								Object.insert(
									"patterns".to_string(),
									Value::Array(Array.clone()),
								);
							}
						}
					}

					crate::MainThreadWrite!(
						State.FileIgnoreProviders,
						Insert(Handle, Entry)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"unregisterFileIgnoreProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				crate::MainThreadWrite!(
					State.FileIgnoreProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"registerTool" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let ID = KeyAt(&Parameters, 0);

				let Streaming =
					ValueAt(&Parameters, 1).as_bool().unwrap_or(false);

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.Tools,
						Insert(
							ID.clone(),
							json!({
								"displayName": ID,
								"id": ID,
								"inputSchema": {},
								"registeredAt": NowMillis(),
								"source": { "label": "", "type": "extension" },
								"streaming": Streaming,
							}),
						)
					);

					super::Models::Tools::NotifyToolsChanged::Fn(
						super::Models::Tools::ToolDTOs::Fn(State),
					)
					.await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"registerToolWithDefinition" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let ExtensionID = ValueAt(&Parameters, 0);

				let DTO = ValueAt(&Parameters, 1);

				let Streaming =
					ValueAt(&Parameters, 2).as_bool().unwrap_or(false);

				let ID = DTO
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					let mut Entry = DTO;

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert("extensionId".to_string(), ExtensionID);

						Object
							.insert("streaming".to_string(), json!(Streaming));

						Object.insert(
							"registeredAt".to_string(),
							json!(NowMillis()),
						);
					}

					crate::MainThreadWrite!(State.Tools, Insert(ID, Entry));

					super::Models::Tools::NotifyToolsChanged::Fn(
						super::Models::Tools::ToolDTOs::Fn(State),
					)
					.await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"unregisterTool" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				crate::MainThreadWrite!(
					State.Tools,
					Remove(&KeyAt(&Parameters, 0))
				);

				super::Models::Tools::NotifyToolsChanged::Fn(
					super::Models::Tools::ToolDTOs::Fn(State),
				)
				.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"invokeTool" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Request = ValueAt(&Parameters, 0);

				let ToolID = Request
					.get("toolId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !State.Tools.Contains(&ToolID) {
					return Err(format!(
						"Unknown language model tool: {}",
						ToolID
					));
				}

				let CallID = Request
					.get("callId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !CallID.is_empty() {
					crate::MainThreadWrite!(
						State.ToolInvocations,
						Insert(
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
						)
					);
				}

				// Run the extension-owned tool handler through Cocoon:
				// `ExtHostLanguageModelTools.$invokeTool(dto, token)` returns
				// the serialized `LanguageModelToolResult` DTO.
				let Result = ReverseRequest(
					&run_time,
					"ExtHostLanguageModelTools$invokeTool",
					json!([Request]),
					15000,
				)
				.await;

				let Answer = match Result {
					Ok(Answer) => Answer,

					Err(Error) => {
						if !CallID.is_empty() {
							// The reactor command closure owns its captures;
							// keep the error for the returned failure text.
							let ErrorForUpdate = Error.clone();

							crate::MainThreadWrite!(
								State.ToolInvocations,
								UpdateEntry(&CallID, move |Invocation| {
									Invocation.insert(
										"error".to_string(),
										json!(ErrorForUpdate.clone()),
									);

									Invocation.insert(
										"status".to_string(),
										json!("failed"),
									);

									Invocation.insert(
										"finishedAt".to_string(),
										json!(NowMillis()),
									);
								},)
							);
						}

						return Err(format!("invokeTool failed: {}", Error));
					},
				};

				if !CallID.is_empty() {
					crate::MainThreadWrite!(
						State.ToolInvocations,
						UpdateEntry(&CallID, |Invocation| {
							Invocation.insert(
								"status".to_string(),
								json!("completed"),
							);

							Invocation.insert(
								"finishedAt".to_string(),
								json!(NowMillis()),
							);
						})
					);
				}

				Ok(Answer)
			})
		},

		"acceptToolProgress" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let CallID = KeyAt(&Parameters, 0);

				let Progress = ValueAt(&Parameters, 1);

				if !CallID.is_empty() {
					crate::MainThreadWrite!(
						State.ToolInvocations,
						UpdateEntry(&CallID, move |Invocation| {
							Invocation.insert(
								"progress".to_string(),
								Progress.clone(),
							);

							Invocation.insert(
								"progressUpdatedAt".to_string(),
								json!(NowMillis()),
							);
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"getTools" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				Ok(Value::Array(super::Models::Tools::ToolDTOs::Fn(State)))
			})
		},

		"registerEmbeddingProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.EmbeddingProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"model": KeyAt(&Parameters, 1),
								"registeredAt": NowMillis(),
							}),
						)
					);

					// ProviderRegistered -> ModelsChanged -> Notified:
					// announce the new embedding-model set to the ext host.
					super::Models::Embeddings::RefreshEmbeddingModelSet::Fn(
						&run_time,
					)
					.await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"unregisterEmbeddingProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				crate::MainThreadWrite!(
					State.EmbeddingProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				super::Models::Embeddings::RefreshEmbeddingModelSet::Fn(
					&run_time,
				)
				.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"computeEmbeddings" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Model = KeyAt(&Parameters, 0);

				let Input =
					super::Values::ArrayOf::Fn(&ValueAt(&Parameters, 1));

				// Resolve the registered embedding provider handle for `Model`.
				let mut Handle:Option<String> = None;

				for Key in State.EmbeddingProviders.Keys() {
					let Matches = State
						.EmbeddingProviders
						.Get(&Key)
						.map(|Entry| {
							Entry.get("model").and_then(Value::as_str)
								== Some(Model.as_str())
								|| Entry.get("modelId").and_then(Value::as_str)
									== Some(Model.as_str())
						})
						.unwrap_or(false)
						|| Key == Model;

					if Matches {
						Handle = Some(Key);

						break;
					}
				}

				// Fall back to a registered AI embedding-vector provider
				// (`ExtHostAiEmbeddingVector$provideAiEmbeddingVector`) when
				// no `vscode.lm` embeddings provider matches the model.
				if Handle.is_none() {
					for Key in State.AIEmbeddingVectorProviders.Keys() {
						let Matches = State
							.AIEmbeddingVectorProviders
							.Get(&Key)
							.map(|Entry| {
								Entry.get("model").and_then(Value::as_str)
									== Some(Model.as_str())
							})
							.unwrap_or(false)
							|| Key == Model;

						if Matches {
							let Answer = ReverseRequest(
								&run_time,
								"ExtHostAiEmbeddingVector$provideAiEmbeddingVector",
								json!([HandleValue(&Key), Input.clone()]),
								15000,
							)
							.await
							.map_err(|Error| {
								format!("computeEmbeddings failed: {}", Error)
							})?;

							let Value::Array(Vectors) = Answer else {
								return Err(
									"computeEmbeddings failed: ext host \
									 returned a non-array reply"
										.to_string(),
								);
							};

							// The AI embedding-vector reverse route answers
							// plain `number[][]`, while the caller expects the
							// `vscode.Embedding[]` shape `{ values }[]`. Wrap
							// plain rows and pass wrapped rows through.
							let Wrapped:Vec<Value> = Vectors
								.into_iter()
								.map(|Vector| {
									match Vector {
										Value::Object(Object)
											if Object
												.contains_key("values") =>
										{
											Value::Object(Object)
										},

										Other => json!({ "values": Other }),
									}
								})
								.collect();

							crate::MainThreadWrite!(
								State.Embeddings,
								Insert(
									Model,
									json!({
										"count": Wrapped.len(),
										"computedAt": NowMillis(),
										"route": "aiEmbeddingVector",
									}),
								)
							);

							return Ok(Value::Array(Wrapped));
						}
					}
				}

				let Some(Handle) = Handle else {
					return Err(format!(
						"computeEmbeddings failed: No embeddings provider \
						 registered with id: {}",
						Model
					));
				};

				// Run the extension-owned provider through Cocoon:
				// `ExtHostEmbeddings.$provideEmbeddings(handle, input, token)`
				// answers the `number[][]` vectors the ext-host
				// `computeEmbeddings` API expects.
				let Answer = ReverseRequest(
					&run_time,
					"ExtHostEmbeddings$provideEmbeddings",
					json!([HandleValue(&Handle), Input]),
					15000,
				)
				.await
				.map_err(|Error| {
					format!("computeEmbeddings failed: {}", Error)
				})?;

				let Value::Array(Vectors) = Answer else {
					return Err("computeEmbeddings failed: ext host returned \
						 a non-array reply"
						.to_string());
				};

				crate::MainThreadWrite!(
					State.Embeddings,
					Insert(
						Model,
						json!({
							"count": Vectors.len(),
							"computedAt": NowMillis(),
						}),
					)
				);

				Ok(Value::Array(Vectors))
			})
		},

		"registerAiEmbeddingVectorProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				// Ext-host wire order:
				// `$registerAiEmbeddingVectorProvider(model, handle)`.
				let Model = KeyAt(&Parameters, 0);

				let Handle = KeyAt(&Parameters, 1);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.AIEmbeddingVectorProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"model": Model,
								"registeredAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"unregisterAiEmbeddingVectorProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				crate::MainThreadWrite!(
					State.AIEmbeddingVectorProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"registerAiRelatedInformationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.RelatedInformationProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"registeredAt": NowMillis(),
								"type": ValueAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"unregisterAiRelatedInformationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				crate::MainThreadWrite!(
					State.RelatedInformationProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"getAiRelatedInformation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Query = ValueAt(&Parameters, 0);

				let TypesRaw = ValueAt(&Parameters, 1);

				let Types:Vec<String> = TypesRaw
					.as_array()
					.map(|Items| Items.iter().map(KeyText).collect())
					.unwrap_or_default();

				crate::MainThreadWrite!(
					State.RelatedInformation,
					Append(
						"queries",
						json!({
							"query": Query,
							"types": TypesRaw,
						}),
					)
				);

				let Providers = State.RelatedInformationProviders.Keys();

				if Providers.is_empty() {
					return Err("getAiRelatedInformation failed: No related \
						 information providers registered"
						.to_string());
				}

				// Select the providers registered for the requested types
				// (vanilla `AiRelatedInformationService` filters by `type`).
				let mut Selected:Vec<String> = Vec::new();

				for Handle in Providers {
					let ProviderType = State
						.RelatedInformationProviders
						.Get(&Handle)
						.and_then(|Entry| Entry.get("type").cloned())
						.map(|Value_| KeyText(&Value_))
						.unwrap_or_default();

					let Matches = match State
						.RelatedInformationProviders
						.Get(&Handle)
						.and_then(|Entry| Entry.get("type").cloned())
					{
						Some(Value::Array(Items)) => {
							Items.iter().map(KeyText).any(|ItemType| {
								Types.iter().any(|Wanted| Wanted == &ItemType)
							})
						},

						_ => Types.iter().any(|Wanted| Wanted == &ProviderType),
					};

					if Matches {
						Selected.push(Handle);
					}
				}

				if Selected.is_empty() {
					return Err("getAiRelatedInformation failed: No related \
						 information providers registered for the given \
						 types"
						.to_string());
				}

				let mut Results:Vec<Value> = Vec::new();

				for Handle in Selected {
					// A failing provider is skipped, matching vanilla's
					// `Promise.allSettled` + per-provider try/catch.
					let Ok(Answer) = ReverseRequest(
						&run_time,
						"ExtHostAiRelatedInformation$provideAiRelatedInformation",
						json!([HandleValue(&Handle), Query]),
						10000,
					)
					.await
					else {
						continue;
					};

					let Some(Items) = Answer.as_array() else {
						continue;
					};

					for Item in Items {
						let ItemType =
							Item.get("type").map(KeyText).unwrap_or_default();

						if Types.iter().any(|Wanted| Wanted == &ItemType) {
							Results.push(Item.clone());
						}
					}
				}

				Ok(Value::Array(Results))
			})
		},

		"registerAiSettingsSearchProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.SettingsSearchProviders,
						Insert(
							Handle.clone(),
							json!({ "handle": Handle.clone(), "registeredAt": NowMillis() }),
						)
					);

					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://aiSettingsSearch/providerRegistered",
							json!({ "handle": Handle }),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"unregisterAiSettingsSearchProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.SettingsSearchProviders,
					Remove(&Handle)
				);

				crate::MainThreadWrite!(
					State.SettingsSearchResults,
					Remove(&Handle)
				);

				if !Handle.is_empty() {
					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://aiSettingsSearch/providerUnregistered",
							json!({ "handle": Handle }),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"handleSearchResult" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.SettingsSearchResults,
						Append(Handle.clone(), ValueAt(&Parameters, 1))
					);

					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit_to(
							"main",
							"sky://aiSettingsSearch/result",
							json!({
								"handle": Handle,
								"result": ValueAt(&Parameters, 1),
							}),
						) {
						crate::dev_log!(
							"ipc",
							"warn: [SkyEmit] targeted renderer emit failed: {:?}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadLanguageModels",
					),
				)
			})
		},

		"startAISettingsSearch" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let SearchID = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("searchID")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				// Cancellation: Sky reuses the existing
				// `startAISettingsSearch` effect with `{ cancel: true, searchID
				// }` so no new Track claim is needed. The marker is consulted
				// by `StartAISettingsSearch` before each provider call.
				let CancelRequested = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("cancel")
							.and_then(Value::as_bool)
							.unwrap_or(false)
					},

					_ => false,
				};

				if CancelRequested {
					super::SettingsSearch::Cancellation::CancelSettingsSearch::Fn(&SearchID);

					return Ok(json!({
						"cancelled": true,
						"searchID": SearchID,
					}));
				}

				let Query = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("query")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => KeyAt(&Parameters, 0),
				};

				if Query.is_empty() {
					return Err("startAISettingsSearch failed: missing query"
						.to_string());
				}

				if State.SettingsSearchProviders.Keys().is_empty() {
					return Err(
						"startAISettingsSearch failed: No settings search \
						 providers registered"
							.to_string(),
					);
				}

				let Option = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("option")
							.or_else(|| Object.get("options"))
							.cloned()
					},

					_ => Parameters.get(1).cloned(),
				}
				.filter(|Value_| !Value_.is_null())
				.unwrap_or_else(
					|| json!({ "embeddingsOnly": false, "limit": 5 }),
				);

				let Started = super::SettingsSearch::StartAISettingsSearch::Fn(
					&run_time,
					Query.clone(),
					Option,
					if SearchID.is_empty() {
						None
					} else {
						Some(SearchID.clone())
					},
				)
				.await;

				if let Err(Error) =
					run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://aiSettingsSearch/started",
						json!({
							"providers": Started.clone(),
							"query": Query.clone(),
							"searchID": SearchID.clone(),
						}),
					) {
					crate::dev_log!(
						"ipc",
						"warn: [SkyEmit] targeted renderer emit failed: {:?}",
						Error
					);
				}

				Ok(json!({
					"providers": Started,
					"query": Query,
					"searchID": SearchID,
				}))
			})
		},

		_ => None,
	}
}

use Common::LanguageModel::Trait as _;

use serde_json::{Value, json};

use tauri::{Emitter, Runtime};

use crate::Track::Effect::{
	CreateEffectForRequest::MainThread::Utilities::{
		HandleValue::Fn as HandleValue,
		KeyAt::Fn as KeyAt,
		KeyText::Fn as KeyText,
		NowMillis::Fn as NowMillis,
		ValueAt::Fn as ValueAt,
	},
	MappedEffectType::MappedEffect::Type as MappedEffect,
};

#[cfg(feature = "ReactorProviders")]
use crate::Environment::Language::ReactorProviders::Protocols::Language_Model_Request as ReverseRequest;

#[cfg(not(feature = "ReactorProviders"))]
use crate::Track::Effect::CreateEffectForRequest::MainThread::Utilities::ReverseRequest::Fn as ReverseRequest;
