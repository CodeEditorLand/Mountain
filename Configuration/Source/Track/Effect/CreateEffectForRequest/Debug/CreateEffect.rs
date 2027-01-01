//! # CreateEffectForRequest::Debug::CreateEffect: debugger effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for each debugger method claimed by `Matches::Fn`, or
//!   returns `None` for a method this module does not handle.
//! - `debug.dap-response` MUST require a non-empty `sessionId` and emit
//!   `sky://debug/dap-message` to the renderer; the emit result is ignored.
//! - Refuses a method outside the list with `None` (mechanism: `match`).
//! - Native renderer ownership: while `DebugProvider::IsStockDebugOwner()`
//!   (`NativeExtensionHostRPC::IsActive()`) is true, the OwnerGate refuses
//!   `debug.dap-response` and every method whose generated
//!   `MainThreadOwnership::Row(MethodName)` has `MountainForward=false` with a
//!   structured error instead of constructing a parallel effect; the refusal
//!   set is derived from the generated upstream ownership table, not a hand
//!   list. Non-native shells keep every effect.
//!
//! ## Limits
//!
//! - Does not spawn or own debug adapter sessions; the debug provider owns
//!   session execution state.
//! - Does not report `debug.dap-response` emit failures.

/// Builds the debug effect for `MethodName`, or returns `None` for a method
/// this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `debug.dap-response` has no `sessionId`, or
/// when the debug provider's start, register or stop call fails.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	// OwnerGate: while stock `MainThreadDebugService` owns the native renderer
	// debug path, any Debug-domain effect whose wire resolves to a generated
	// stock-owned MainThread row (`MountainForward=false`) is refused before an
	// effect is constructed. The ownership row comes from the upstream-derived
	// generated `MainThreadOwnership` table, not a hand-maintained method list,
	// so added/renamed MainThread debug methods are covered automatically.
	// `debug.dap-response` is the legacy inline-adapter DAP effect and is also
	// refused on that path (inline adapters are stock-owned there). Non-native
	// shells keep the full fallback.
	if MethodName == "debug.dap-response"
		|| crate::MainThreadOwnership::Row(MethodName).is_some_and(|Row| {
			!crate::MainThreadOwnership::Mountain_Forward(Row)
		})

	{
		if let Err(Why) =
			crate::Environment::Runtime::DebugProvider::AdmitDebugFallback(MethodName)

		{
			return Some(Err(format!(
				"{}: owned by the stock renderer MainThreadDebugService (generated MainThread ownership: MountainForward=false); {}",

				MethodName, Why
			)));
		}
	}

	match MethodName {
		// Cocoon's `Debug/Namespace.ts:63` sends `debug.dap-response` as a
		// fire-and-forget notification carrying a DAP response message
		// emitted by an inline-implementation adapter (one that runs
		// inside the extension host, not as a spawned process). Forward
		// to the renderer via `sky://debug/dap-message` so the workbench's
		// RawDebugSession sequencer can correlate it against the pending
		// request by `request_seq`. Payload: `{ sessionID, message }`.
		"debug.dap-response" => {
			effect!(run_time, {
				let session_id = M!(Parameters |> Key("sessionId") |> Texted |> Or("") |> Genic);

				if session_id.is_empty() {
					return Err("debug.dap-response: missing 'sessionId' \
					            field"
						.to_string());
				}

				let message = M!(Parameters |> Key("message") |> Clone |> Null);

				// swallow-policy: justified: fire-and-forget renderer emit;
				// transport closed is an expected failure
				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,

					"sky://debug/dap-message",

					json!({
						"sessionId": session_id,
						"sidecarId": "cocoon-main",
						"message": message,
					}),
				);

				if message.get("event").and_then(Value::as_str)

					== Some("output")

				{
					let OutputBody = message.get("body");

					let Category = OutputBody
						.and_then(|Body| Body.get("category"))
						.and_then(Value::as_str)
						.unwrap_or("console");

					let Output = OutputBody
						.and_then(|Body| Body.get("output"))
						.and_then(Value::as_str)
						.unwrap_or("");

					// swallow-policy: justified: fire-and-forget renderer emit;
					// transport closed is an expected failure
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,

						"sky://debug/consoleAppend",

						json!({
							"sessionId": session_id,
							"category": Category,
							"output": Output,
						}),
					);
				}

				crate::Environment::DebugProvider::Helpers::ObserveDAPMessage::Fn(
					&run_time.Environment,

					&session_id,

					&message,
				)
				.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		"Debug.Start" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::ContractDebug> =
					run_time.Environment.Require();

				let folder_uri_str = StrAt(&Parameters, 0);

				let folder_uri = if folder_uri_str.is_empty() {
					None
				} else {
					Url::parse(folder_uri_str).ok()
				};

				let configuration = Parameters
					.get(1)
					.cloned()
					.unwrap_or_else(|| json!({ "type": "node" }));

				M!(provider
					.StartDebugging(folder_uri, configuration)
					.await
					.map(|session_id| json!(session_id))
					|> Text)
			})
		},

		"Debug.RegisterConfigurationProvider" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::ContractDebug> =
					run_time.Environment.Require();

				let debug_type = StringAtOr(&Parameters, 0, "node");

				let provider_handle = I64AtOr(&Parameters, 1, 1) as u32;

				let sidecar_id = StringAtOr(&Parameters, 2, "cocoon-main");

				M!(provider
					.RegisterDebugConfigurationProvider(
						debug_type,

						provider_handle,

						sidecar_id,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"Debug.Stop" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::ContractDebug> =
					run_time.Environment.Require();

				let SessionID = StringAt(&Parameters, 0);

				M!(provider
					.StopDebugging(SessionID)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$registerDebugConfigurationProvider(type,
		// triggerKind, hasProvideMethod, hasResolveMethod, hasResolve2Method,
		// handle, extensionId): register under the extension-host handle.
		"registerDebugConfigurationProvider" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::ContractDebug> =
					run_time.Environment.Require();

				let debug_type = StringAtOr(&Parameters, 0, "node");

				let provider_handle = I64AtOr(&Parameters, 5, 0) as u32;

				let has_provide =
					Parameters.get(2).and_then(Value::as_bool).unwrap_or(false);

				let has_resolve =
					Parameters.get(3).and_then(Value::as_bool).unwrap_or(false);

				let has_resolve2 =
					Parameters.get(4).and_then(Value::as_bool).unwrap_or(false);

				match provider
					.RegisterDebugConfigurationProvider(
						debug_type.clone(),

						provider_handle,

						"cocoon-main".to_string(),
					)
					.await
				{
					Ok(_) => {
						#[cfg(not(feature = "ReactorDebug"))]
						let CapabilityResult = run_time
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.SetDebugConfigurationProviderCapabilities(
								&debug_type,

								has_provide,

								has_resolve,

								has_resolve2,
							);

						#[cfg(feature = "ReactorDebug")]
						let CapabilityResult = run_time
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.SetDebugConfigurationProviderCapabilities(
								&debug_type,

								has_provide,

								has_resolve,

								has_resolve2,
							)
							.await;

						M!(CapabilityResult |> Best_Effort(|Error| dev_log!(
							"debug",

							"warn: [registerDebugConfigurationProvider] \
							 capability record failed for '{}': {}",
							debug_type,

							Error
						)));

						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Debug",
							),
						)
					},

					Err(Error) => {
						Err(format!(
							"registerDebugConfigurationProvider failed: {:?}",

							Error
						))
					},
				}
			})
		},

		// MainThreadDebugServiceShape.$registerDebugAdapterDescriptorFactory(
		// type, handle).
		"registerDebugAdapterDescriptorFactory" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::ContractDebug> =
					run_time.Environment.Require();

				let debug_type = StringAtOr(&Parameters, 0, "node");

				let factory_handle = I64AtOr(&Parameters, 1, 0) as u32;

				M!(provider
					.RegisterDebugAdapterDescriptorFactory(
						debug_type,

						factory_handle,

						"cocoon-main".to_string(),
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$startDebugging(folder, nameOrConfig,
		// options): start through the debug provider and report whether a
		// session was created.
		"startDebugging" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::ContractDebug> =
					run_time.Environment.Require();

				let FolderText = match Parameters.get(0) {
					Some(Value::String(Text)) => Text.clone(),

					Some(Value::Object(Object)) => {
						Object
							.get("external")
							.or_else(|| Object.get("value"))
							.or_else(|| Object.get("path"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				let folder_uri = match FolderText.is_empty() {
					true => None,

					false => Url::parse(&FolderText).ok(),
				};

				let configuration = match Parameters.get(1) {
					Some(Value::String(Name)) => json!({ "name": Name }),

					Some(Value::Object(_)) => {
						Parameters.get(1).cloned().unwrap_or_else(|| json!({}))
					},

					_ => json!({}),
				};

				match provider.StartDebugging(folder_uri, configuration).await {
					Ok(_) => Ok(json!(true)),

					Err(Error) => {
						dev_log!(
							"debug",

							"warn: [startDebugging] failed: {:?}",

							Error
						);

						Ok(json!(false))
					},
				}
			})
		},

		// MainThreadDebugServiceShape.$stopDebugging(sessionId).
		"stopDebugging" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::ContractDebug> =
					run_time.Environment.Require();

				let session_id = StringAt(&Parameters, 0);

				if session_id.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Debug",
						),
					);
				}

				M!(provider
					.StopDebugging(session_id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$customDebugAdapterRequest(id, command,
		// args): forward the DAP command to the running session.
		"customDebugAdapterRequest" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::ContractDebug> =
					run_time.Environment.Require();

				let session_id = StringAt(&Parameters, 0);

				let command = StringAt(&Parameters, 1);

				let arguments =
					Parameters.get(2).cloned().unwrap_or(Value::Null);

				M!(provider
					.SendCommand(session_id, command, arguments)
					.await
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$getDebugProtocolBreakpoint(id,
		// breakpointId): return the stored breakpoint payload registered by
		// `registerBreakpoints`, or null when the id is unknown.
		"getDebugProtocolBreakpoint" => {
			effect!(run_time, {
				let BreakpointID = StringAt(&Parameters, 1);

				if BreakpointID.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Debug",
						),
					);
				}

				#[cfg(not(feature = "ReactorDebug"))]
				let Stored = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.Breakpoints
					.read(&BreakpointID, |_, Entry| Entry.raw.clone());

				#[cfg(feature = "ReactorDebug")]
				let Stored = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.Sessions
					.Read(|Snapshot| {
						Snapshot
							.Breakpoints
							.get(&BreakpointID)
							.map(|Entry| Entry.raw.clone())
					});

				Ok(Stored.unwrap_or(Value::Null))
			})
		},

		// MainThreadDebugServiceShape.$appendDebugConsole(value): forward the
		// line to the renderer's debug console.
		"appendDebugConsole" => {
			effect!(run_time, {
				let value = StringAt(&Parameters, 0);

				let SessionID = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.GetActiveDebugSessionID()
					.unwrap_or_default();

				#[cfg(not(feature = "ReactorDebug"))]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AppendDebugConsole(&SessionID, "console", &value);

				#[cfg(feature = "ReactorDebug")]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AppendDebugConsole(&SessionID, "console", &value)
					.await;

				// swallow-policy: justified: fire-and-forget renderer emit;
				// transport closed is an expected failure
				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,

					"sky://debug/consoleAppend",

					json!({
						"sessionId": "",
						"category": "console",
						"output": value,
					}),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$acceptDAMessage(handle, message):
		// fan the adapter message to the renderer's DAP sequencer.
		"acceptDAMessage" => {
			effect!(run_time, {
				let Handle = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let message = Parameters.get(1).cloned().unwrap_or(Value::Null);

				let SessionID = AdapterSessionID::Fn(&run_time, &Handle);

				let SidecarID = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.GetDebugSession(&SessionID)
					.map(|Entry| Entry.Body.SideCarIdentifier)
					.unwrap_or_else(|| "cocoon-main".to_string());

				crate::Environment::DebugProvider::Helpers::ObserveDAPMessage::Fn(
					&run_time.Environment,

					&SessionID,

					&message,
				)
				.await;

				// swallow-policy: justified: fire-and-forget renderer emit;
				// transport closed is an expected failure
				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,

					"sky://debug/dap-message",

					json!({
						"sessionId": SessionID,
						"sidecarId": SidecarID,
						"message": message,
					}),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$registerBreakpoints(dtos): flatten the
		// source/sourceMulti DTOs into BreakpointEntry records in
		// `Feature.Debug.Breakpoints`, then forward the breakpoints to Sky's
		// debug view model as records carrying id, type, uri, 0-based
		// line/character, 1-based lineNumber/column and (for function/data)
		// the identifying fields.
		"registerBreakpoints" => {
			effect!(run_time, {
				let DTOs = Parameters
					.get(0)
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Entries:Vec<
					crate::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::DebugBreakpointEntryRowType,
				> = Vec::new();

				let mut SkyBreakpoints:Vec<Value> = Vec::new();

				for DTO in DTOs {
					let Kind = DTO
						.get("type")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					if let Some(Lines) =
						DTO.get("lines").and_then(Value::as_array)

					{
						let URIValue =
							DTO.get("uri").cloned().unwrap_or(Value::Null);

						let URIText_ = URIText::Fn(&URIValue);

						for Line in Lines {
							let ID = Line
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							if ID.is_empty() {
								continue;
							}

							let LineNumber = Line
								.get("line")
								.and_then(Value::as_u64)
								.unwrap_or(0);

							let Character = Line
								.get("character")
								.and_then(Value::as_u64)
								.unwrap_or(0);

							let Enabled = Line
								.get("enabled")
								.and_then(Value::as_bool)
								.unwrap_or(true);

							Entries.push(
								crate::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::DebugBreakpointEntryRowType {
									id:ID.clone(),
									kind:"source".to_string(),
									uri:URIText_.clone(),
									line:LineNumber + 1,
									column:Some(Character + 1),
									enabled:Enabled,
									raw:Line.clone(),
								},
							);

							SkyBreakpoints.push(json!({
								"character": Character,
								"column": Character + 1,
								"condition": Line.get("condition").cloned().unwrap_or(Value::Null),
								"enabled": Enabled,
								"hitCondition": Line.get("hitCondition").cloned().unwrap_or(Value::Null),
								"id": ID,
								"kind": "source",
								"line": LineNumber,
								"lineNumber": LineNumber + 1,
								"location": {
									"range": {
										"end": { "character": Character, "line": LineNumber },
										"start": { "character": Character, "line": LineNumber },
									},
									"uri": URIText_.clone(),
								},
								"logMessage": Line.get("logMessage").cloned().unwrap_or(Value::Null),
								"mode": Line.get("mode").cloned().unwrap_or(Value::Null),
								"type": "source",
								"uri": URIText_,
							}));
						}
					} else if let Some(ID) =
						DTO.get("id").and_then(Value::as_str)

					{
						if ID.is_empty() {
							continue;
						}

						let Enabled = DTO
							.get("enabled")
							.and_then(Value::as_bool)
							.unwrap_or(true);

						let SkyType = if Kind.eq_ignore_ascii_case("data")

							|| DTO.get("dataId").is_some()

							|| DTO.get("src").is_some()

						{
							"data".to_string()
						} else if Kind.eq_ignore_ascii_case("function")

							|| DTO.get("functionName").is_some()

							|| DTO.get("name").is_some()

						{
							"function".to_string()
						} else {
							Kind.clone()
						};

						Entries.push(
							crate::ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::DebugBreakpointEntryRowType {
								id:ID.to_string(),
								kind:Kind.clone(),
								uri:String::new(),
								line:0,
								column:None,
								enabled:Enabled,
								raw:DTO.clone(),
							},
						);

						let mut SkyBreakpoint = json!({
							"condition": DTO.get("condition").cloned().unwrap_or(Value::Null),
							"enabled": Enabled,
							"hitCondition": DTO.get("hitCondition").cloned().unwrap_or(Value::Null),
							"id": ID,
							"kind": Kind.clone(),
							"logMessage": DTO.get("logMessage").cloned().unwrap_or(Value::Null),
							"mode": DTO.get("mode").cloned().unwrap_or(Value::Null),
							"type": SkyType.clone(),
						});

						if SkyType == "function" {
							SkyBreakpoint["functionName"] = DTO
								.get("functionName")
								.or_else(|| DTO.get("name"))
								.cloned()
								.unwrap_or(Value::Null);
						} else if SkyType == "data" {
							SkyBreakpoint["label"] = DTO
								.get("label")
								.or_else(|| DTO.get("description"))
								.cloned()
								.unwrap_or(Value::Null);

							SkyBreakpoint["dataId"] = DTO
								.get("dataId")
								.or_else(|| {
									DTO.get("src")
										.and_then(|Src| Src.get("dataId"))
								})
								.cloned()
								.unwrap_or(Value::Null);

							for Key in
								["canPersist", "accessType", "accessTypes"]
							{
								if let Some(Field) = DTO.get(Key) {
									SkyBreakpoint[Key] = Field.clone();
								}
							}
						}

						SkyBreakpoints.push(SkyBreakpoint);
					}
				}

				#[cfg(not(feature = "ReactorDebug"))]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AddBreakpoints(Entries);

				#[cfg(feature = "ReactorDebug")]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AddBreakpoints(Entries)
					.await;

				if !SkyBreakpoints.is_empty() {
					// swallow-policy: justified: fire-and-forget renderer emit;
					// transport closed is an expected failure
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,

						"sky://debug/addBreakpoints",

						Value::Array(SkyBreakpoints),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$unregisterBreakpoints(ids, fids, dids):
		// drop only the referenced breakpoints and tell Sky which records
		// were removed, each with id + type + uri + line/column (source) or
		// function/data identifying fields.
		"unregisterBreakpoints" => {
			effect!(run_time, {
				let mut IDs:Vec<String> = Vec::new();

				for Index in 0..3 {
					if let Some(Array) =
						Parameters.get(Index).and_then(Value::as_array)

					{
						for Item in Array {
							IDs.push(KeyText::Fn(Item));
						}
					}
				}

				IDs.retain(|ID| !ID.is_empty());

				let mut Removed:Vec<Value> = Vec::new();

				for ID in &IDs {
					#[cfg(not(feature = "ReactorDebug"))]
					let Entry = run_time
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.Breakpoints
						.read(ID, |_, Entry| Entry.clone());

					#[cfg(feature = "ReactorDebug")]
					let Entry = run_time
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.Sessions
						.Read(|Snapshot| Snapshot.Breakpoints.get(ID).cloned());

					if let Some(Entry) = Entry {
						let Kind =
							if Entry.kind.eq_ignore_ascii_case("function") {
								"function"
							} else if Entry.kind.eq_ignore_ascii_case("data") {
								"data"
							} else {
								"source"
							};

						if Kind == "source" && Entry.uri.is_empty() {
							continue;
						}

						let mut Record = json!({
							"enabled": Entry.enabled,
							"id": Entry.id,
							"kind": Kind,
							"type": Kind,
						});

						for Key in
							["condition", "hitCondition", "logMessage", "mode"]
						{
							if let Some(Field) = Entry.raw.get(Key) {
								if !Field.is_null() {
									Record[Key] = Field.clone();
								}
							}
						}

						if Kind == "source" {
							let ZeroLine = Entry.line.saturating_sub(1);

							let Column = Entry.column.unwrap_or(1);

							let ZeroCharacter = Column.saturating_sub(1);

							Record["character"] = json!(ZeroCharacter);

							Record["column"] = json!(Column);

							Record["line"] = json!(ZeroLine);

							Record["lineNumber"] = json!(Entry.line);

							Record["location"] = json!({
								"range": {
									"end": { "character": ZeroCharacter, "line": ZeroLine },
									"start": { "character": ZeroCharacter, "line": ZeroLine },
								},
								"uri": Entry.uri.clone(),
							});

							Record["uri"] = json!(Entry.uri);
						} else if Kind == "function" {
							Record["functionName"] = Entry
								.raw
								.get("functionName")
								.or_else(|| Entry.raw.get("name"))
								.cloned()
								.unwrap_or(Value::Null);
						} else {
							Record["label"] = Entry
								.raw
								.get("label")
								.or_else(|| Entry.raw.get("description"))
								.cloned()
								.unwrap_or(Value::Null);

							Record["dataId"] = Entry
								.raw
								.get("dataId")
								.or_else(|| {
									Entry
										.raw
										.get("src")
										.and_then(|Src| Src.get("dataId"))
								})
								.cloned()
								.unwrap_or(Value::Null);

							for Key in
								["canPersist", "accessType", "accessTypes"]
							{
								if let Some(Field) = Entry.raw.get(Key) {
									Record[Key] = Field.clone();
								}
							}
						}

						Removed.push(Record);
					}
				}

				#[cfg(not(feature = "ReactorDebug"))]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.RemoveBreakpoints(&IDs);

				#[cfg(feature = "ReactorDebug")]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.RemoveBreakpoints(&IDs)
					.await;

				if !Removed.is_empty() {
					// swallow-policy: justified: fire-and-forget renderer emit;
					// transport closed is an expected failure
					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,

						"sky://debug/removeBreakpoints",

						Value::Array(Removed),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$acceptDAError(handle, name, message,
		// stack): surface the adapter error in the debug console.
		"acceptDAError" => {
			effect!(run_time, {
				let Handle = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let SessionID = AdapterSessionID::Fn(&run_time, &Handle);

				let Name = StringAt(&Parameters, 1);

				let Message = StringAt(&Parameters, 2);

				let Stack = StringAt(&Parameters, 3);

				let Output = if Stack.is_empty() {
					format!("{}: {}", Name, Message)
				} else {
					format!("{}: {}\n{}", Name, Message, Stack)
				};

				#[cfg(not(feature = "ReactorDebug"))]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AppendDebugConsole(&SessionID, "stderr", &Output);

				#[cfg(feature = "ReactorDebug")]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AppendDebugConsole(&SessionID, "stderr", &Output)
					.await;

				// swallow-policy: justified: fire-and-forget renderer emit;
				// transport closed is an expected failure
				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,

					"sky://debug/consoleAppend",

					json!({
						"category": "stderr",
						"output": Output,
						"sessionId": SessionID,
					}),
				);

				dev_log!(
					"debug",

					"warn: [acceptDAError] session={} {}: {}",

					SessionID,

					Name,

					Message
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$acceptDAExit(handle, code, signal):
		// report the adapter exit in the debug console.
		"acceptDAExit" => {
			effect!(run_time, {
				let Handle = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let SessionID = AdapterSessionID::Fn(&run_time, &Handle);

				let Code = Parameters
					.get(1)
					.and_then(Value::as_i64)
					.map(|Code| Code.to_string())
					.unwrap_or_else(|| "unknown".to_string());

				let Signal = StringAt(&Parameters, 2);

				let Output = if Signal.is_empty() {
					format!("Debug adapter exited with code {}", Code)
				} else {
					format!(
						"Debug adapter exited with code {} (signal {})",

						Code, Signal
					)
				};

				{
					let Debug =
						&run_time.Environment.ApplicationState.Feature.Debug;

					#[cfg(not(feature = "ReactorDebug"))]
					Debug.AppendDebugConsole(&SessionID, "console", &Output);

					#[cfg(feature = "ReactorDebug")]
					Debug
						.AppendDebugConsole(&SessionID, "console", &Output)
						.await;

					let FocusedSession =
						Debug.GetActiveStackItem().and_then(|Item| {
							Item.get("sessionId")
								.and_then(Value::as_str)
								.map(str::to_string)
						});

					if FocusedSession.as_deref() == Some(SessionID.as_str()) {
						#[cfg(not(feature = "ReactorDebug"))]
						Debug.SetActiveStackItem(None);

						#[cfg(feature = "ReactorDebug")]
						Debug.SetActiveStackItem(None).await;
					}
				}

				// swallow-policy: justified: fire-and-forget renderer emit;
				// transport closed is an expected failure
				let _ = crate::IPC::SkyEmit::LogSkyEmit(
					&run_time.Environment.ApplicationHandle,

					"sky://debug/consoleAppend",

					json!({
						"category": "console",
						"output": Output,
						"sessionId": SessionID,
					}),
				);

				// An inline adapter exit ends the session through the same
				// teardown path the spawned/connected adapter readers use.
				let IPCProvider:Arc<dyn Common::IPC::Provider::IPCProviderTrait> =
					run_time.Environment.Require();

				crate::Environment::DebugProvider::Helpers::HandleAdapterExit::Fn(
					&run_time.Environment.ApplicationState,

					&run_time.Environment.ApplicationHandle,

					IPCProvider,

					&SessionID,
				)
				.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$setDebugSessionName(id, name).
		"setDebugSessionName" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = StringAt(&Parameters, 0);

				let Name = StringAt(&Parameters, 1);

				if !SessionID.is_empty() {
					// Forward the rename to the ext host so
					// `DebugSession.onDidChangeName` and
					// `debug.activeDebugSession.name` stay current. Compiled
					// `mainThreadDebugService.js` sends
					// `$acceptDebugSessionNameChanged(sessionDTO, name)`; the
					// ext host resolves the session by the DTO's `id`/`type`.
					let Some(Session) = run_time
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.GetDebugSession(&SessionID)

					else {
						return Err(format!(
							"Unknown debug session '{}'; cannot rename it",

							SessionID
						));
					};

					crate::MainThreadWrite!(
						State.DebugSessions,

						Merge(
							SessionID.clone(),

							json!({
								"name": Name,
								"renamedAt": NowMillis::Fn(),
								"sessionId": SessionID,
							}),
						)
					);

					let Sidecar = Session.Body.SideCarIdentifier.clone();

					let DTO = json!({
						"id": SessionID,
						"name": Name,
						"type": Session.Body.DebugType,
					});

					let IPCProvider:Arc<dyn Common::IPC::Provider::IPCProviderTrait> =
						run_time.Environment.Require();

					M!(IPCProvider
					.SendNotificationToSideCar(
						Sidecar,

						format!(
							"{}$acceptDebugSessionNameChanged",

							Common::IPC::DTO::Target::Enum::ExtHostDebugService
								.GetTargetPrefix()
						),

						json!([DTO, Name]),
					)
					.await |> Best_Effort(|Error| crate::dev_log!(
						"ipc",

						"warn: [SkyEmit] Cocoon notification failed: {:?}",

						Error
					)));
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$sessionCached(id).
		"sessionCached" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = StringAt(&Parameters, 0);

				if !SessionID.is_empty() {
					crate::MainThreadWrite!(
						State.DebugSessions,

						Merge(
							SessionID.clone(),

							json!({
								"cached": true,
								"cachedAt": NowMillis::Fn(),
								"sessionId": SessionID,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$registerDebugTypes(types).
		"registerDebugTypes" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Types =
					Parameters.get(0).cloned().unwrap_or_else(|| json!([]));

				crate::MainThreadWrite!(
					State.DebugTypes,

					Insert("types".to_string(), Types)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$registerDebugVisualizer(extensionId, id)
		// / $unregisterDebugVisualizer(extensionId, id).
		"registerDebugVisualizer" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = StringAt(&Parameters, 0);

				let ID = StringAt(&Parameters, 1);

				if !ExtensionID.is_empty() && !ID.is_empty() {
					crate::MainThreadWrite!(
						State.DebugVisualizers,

						Insert(
							format!("{}/{}", ExtensionID, ID),

							json!({
								"extensionId": ExtensionID,
								"id": ID,
								"registeredAt": NowMillis::Fn(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		"unregisterDebugVisualizer" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = StringAt(&Parameters, 0);

				let ID = StringAt(&Parameters, 1);

				crate::MainThreadWrite!(
					State.DebugVisualizers,

					Remove(&format!("{}/{}", ExtensionID, ID))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// MainThreadDebugServiceShape.$registerDebugVisualizerTree(key,
		// editable) / $unregisterDebugVisualizerTree(key).
		"registerDebugVisualizerTree" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Key = StringAt(&Parameters, 0);

				if !Key.is_empty() {
					crate::MainThreadWrite!(
						State.DebugVisualizerTrees,

						Insert(
							Key.clone(),

							json!({
								"editItem": Parameters
									.get(1)
									.and_then(Value::as_bool)
									.unwrap_or(false),
								"key": Key,
								"registeredAt": NowMillis::Fn(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		"unregisterDebugVisualizerTree" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.DebugVisualizerTrees,

					Remove(&StringAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		// Remaining MainThreadDebugServiceShape registrations have no
		// Mountain-side registry to update; acknowledge so the extension
		// host does not treat them as unimplemented.
		"unregisterDebugAdapterDescriptorFactory" => {
			effect!(run_time, {
				let Handle = KeyText::Fn(
					&Parameters.get(0).cloned().unwrap_or(Value::Null),
				)
				.parse::<u32>()
				.unwrap_or(0);

				#[cfg(not(feature = "ReactorDebug"))]
				let _ = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.UnregisterDebugAdapterDescriptorFactoryByHandle(Handle);

				#[cfg(feature = "ReactorDebug")]
				let _ = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.UnregisterDebugAdapterDescriptorFactoryByHandle(Handle)
					.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		"unregisterDebugConfigurationProvider" => {
			effect!(run_time, {
				let Handle = KeyText::Fn(
					&Parameters.get(0).cloned().unwrap_or(Value::Null),
				)
				.parse::<u32>()
				.unwrap_or(0);

				#[cfg(not(feature = "ReactorDebug"))]
				let _ = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.UnregisterDebugConfigurationProviderByHandle(Handle);

				#[cfg(feature = "ReactorDebug")]
				let _ = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.UnregisterDebugConfigurationProviderByHandle(Handle)
					.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Debug",
					),
				)
			})
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::{
	Debug,
	Debug::ContractDebug as _,
	Environment::Requires::EnvironmentRequires as _,
	IPC::Provider::IPCProviderTrait as _,
};

use serde_json::{Value, json};

use tauri::{Emitter, Runtime};

use url::Url;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			Number::I64AtOr::Fn as I64AtOr,
			Text::{
				StrAt::Fn as StrAt,
				StringAt::Fn as StringAt,
				StringAtOr::Fn as StringAtOr,
			},
		},
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};

use super::Utilities::{AdapterSessionID, KeyText, NowMillis, URIText};
