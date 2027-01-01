//! # LibraryMountain::IPC::CommandRuntime::Runtime::Execute: run the existing native handler or its runtime-free equivalent
//!
//! ## Contract
//!
//! - `Fn(command, context)` is the single execute entry: it calls
//!   `Command::Trait::Execute`, implemented for `Command::File::Enum` and
//!   `Command::Domain::Enum` next to the private slice functions `File` and
//!   `Domain`. The per-command execute arms stay split only by slice inside
//!   this one owner.
//! - `File(decoded, context)` calls the existing file handlers with a
//!   reconstructed argument list so output and error semantics stay identical
//!   to the default dispatcher: `FileReadNative::Fn`, `FileStatNative::Fn`,
//!   `FileReaddirNative::Fn`, `FileExistsNative::Fn`, `FileRealpath::Fn`,
//!   `FileWriteNative::Fn`; with a runtime, `Delete`, `Rename`, `Move`,
//!   `Mkdir`, `Copy` and `CloneFile` call `FileDeleteNative::Fn`,
//!   `FileRenameNative::Fn`, `FileMkdirNative::Fn` and `FileCloneNative::Fn`,
//!   preserving their Cocoon notifications and will-file-operation
//!   participants; without a runtime they call the matching
//!   `Runtime::Detached` operation with the same result and error strings.
//!   Path-only commands pass one `Value::String(path)` argument; `WriteFile`
//!   passes the resource argument first (`{ external, fsPath }`, `{ fsPath }`
//!   or `Value::String(path)` for an empty decoded path) and the byte-number
//!   content array; the mutating handlers receive `{ fsPath: path }` (or
//!   `Value::String(path)` when empty) and the delete handler's optional
//!   `{ recursive }`.
//! - `Domain(decoded, context)` returns the same result shapes and error
//!   strings as the existing native handlers for every covered wire:
//!   acknowledgements go through `Store::Foundation::Discard::Ack::Fn`;
//!   `environment:get` reads the process environment detached or calls
//!   `Configuration::EnvironmentGet::Fn` with a runtime; runtime-dependent
//!   configuration, storage, workspace, search, `localPty`, `terminal`,
//!   `commands`, `debug`, `decorations`, `keybinding`, `scm`, `themes`,
//!   `workingCopy`, `git` and `localPty` relay rows call their existing
//!   handler or router verbatim with the carried runtime (and handle where the
//!   router signature needs one); handle-only `output:*`, `notification:*`,
//!   `progress:*` and `window:setTitle` rows call their existing handler with
//!   the carried application handle or mirror the inline arm; the runtime-free
//!   `process:*`, `window:*` and detached `localPty:*` rows replicate the
//!   inline arms or call the runtime-free `LocalPTY*` handlers directly;
//!   `debug:asDebugSourceUri` replicates the pure `SourceURI` helper;
//!   `workspaces:getRecentlyOpened` calls `Path::RecentlyOpened::Read::Fn`.
//! - Every acknowledgement goes through `Store::Foundation::Discard::Ack::Fn`,
//!   so its result is `Ok(Value::Null)` exactly like the native router rows.
//!
//! ## Limits
//!
//! - No filesystem or error logic lives here for the read-only and writeFile
//!   commands; the handlers own it. Detached mutating execution lives in
//!   `Runtime::Detached`. The managed binary handlers (`file:readBinary`,
//!   `file:writeBinary`) are not descriptor-backed.
//! - Detached mode never synthesizes a runtime or Tauri handle; the domain
//!   `Detached` rows are runtime-independent, so only the best-effort
//!   `sky://storage/changed` emit is skipped when no handle is threaded in.
//! - A runtime-dependent domain command executed directly with a context that
//!   does not carry the required handles returns a documented error naming the
//!   wire and the missing handle instead of panicking. `Dispatch::TryWithContext`
//!   never reaches this path: it returns `None` for a row whose `context` need
//!   the carried context does not satisfy.
//! - Provider-relay wires whose Echo arms await a provider callback or forward
//!   to Cocoon (`auth:*`, `scm:createSourceControl`, `debug:startDebugging`,
//!   `debug:stopDebugging`, `debug:getSessions`, `decorations:get`,
//!   `quickInput:*`) and `tasks:*`/`tasks.*` have no descriptor row and stay on
//!   the default dispatcher. The workspace lifecycle and recently-opened rows
//!   run their existing router verbatim, including its app-data and
//!   home-directory file writes; unit tests therefore never invoke their
//!   `Runtime::Execute` arms with a satisfying context.

/// Executes one typed command through its slice handler or runtime-free
/// equivalent.
///
/// # Errors
///
/// Returns the handler's own error string unchanged, or a documented
/// missing-context error when a runtime-dependent domain command is executed
/// with a context that lacks the runtime or application handle it needs.
pub async fn Fn<C:Command::Trait>(
	Decoded:C,

	Context:ExecutionContext::Struct,
) -> Result<Value, String> {

	Decoded.Execute(Context).await
}

#[cfg(feature = "ReactorCommands")]
impl Command::Trait for Command::File::Enum {

	fn Wire_Of(&self) -> &'static str { self.wire() }

	async fn Execute(
		self,

		Context:ExecutionContext::Struct,
	) -> Result<Value, String> {
		File(self, Context).await
	}
}

#[cfg(feature = "ReactorDomainCommands")]
impl Command::Trait for Command::Domain::Enum {

	fn Wire_Of(&self) -> &'static str { self.wire() }

	async fn Execute(
		self,

		Context:ExecutionContext::Struct,
	) -> Result<Value, String> {
		Domain(self, Context).await
	}
}

#[cfg(feature = "ReactorCommands")]
pub(in crate::IPC::CommandRuntime) async fn File(
	Decoded:Command::File::Enum,

	Context:ExecutionContext::Struct,
) -> Result<Value, String> {

	match Decoded {
		Command::File::ReadFile { path } => {
			FileReadNative::Fn(vec![Value::String(path)]).await
		},

		Command::File::Stat { path } => {
			FileStatNative::Fn(vec![Value::String(path)]).await
		},

		Command::File::ReadDir { path } => {
			FileReaddirNative::Fn(vec![Value::String(path)]).await
		},

		Command::File::Exists { path } => {
			FileExistsNative::Fn(vec![Value::String(path)]).await
		},

		Command::File::Realpath { path } => {
			FileRealpath::Fn(vec![Value::String(path)]).await
		},

		Command::File::WriteFile { path, content, external } => {
			let Resource = match (path.is_empty(), external) {
				(true, None) => Value::String(path),

				(_, Some(External)) => {
					json!({ "external": External, "fsPath": path })
				},

				(false, None) => json!({ "fsPath": path }),
			};

			FileWriteNative::Fn(vec![
				Resource,

				Value::Array(content.into_iter().map(Value::from).collect()),
			])
			.await
		},

		Command::File::Delete { path, recursive } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileDeleteNative::Fn(
						RunTime,

						vec![Resource(&path), json!({ "recursive":recursive })],
					)
					.await
				},

				None => Detached::Delete(path, recursive).await,
			}
		},

		Command::File::Rename { source, target } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileRenameNative::Fn(
						RunTime,

						vec![Resource(&source), Resource(&target)],
					)
					.await
				},

				None => Detached::Rename(source, target).await,
			}
		},

		Command::File::Move { source, target } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileRenameNative::Fn(
						RunTime,

						vec![Resource(&source), Resource(&target)],
					)
					.await
				},

				None => Detached::Rename(source, target).await,
			}
		},

		Command::File::Mkdir { path } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileMkdirNative::Fn(RunTime, vec![Resource(&path)]).await
				},

				None => Detached::Mkdir(path).await,
			}
		},

		Command::File::Copy { source, target } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileCloneNative::Fn(
						RunTime,

						vec![Resource(&source), Resource(&target)],
					)
					.await
				},

				None => Detached::Clone(source, target).await,
			}
		},

		Command::File::CloneFile { source, target } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					FileCloneNative::Fn(
						RunTime,

						vec![Resource(&source), Resource(&target)],
					)
					.await
				},

				None => Detached::Clone(source, target).await,
			}
		},
	}
}

/// Reconstructs a decoded path argument so the native handler's
/// `PathExtraction` returns it verbatim instead of normalising it again.
#[cfg(feature = "ReactorCommands")]
fn Resource(Path:&str) -> Value {

	if Path.is_empty() {
		Value::String(String::new())
	} else {
		json!({ "fsPath":Path })
	}
}

#[cfg(feature = "ReactorDomainCommands")]
pub(in crate::IPC::CommandRuntime) async fn Domain(
	Decoded:Command::Domain::Enum,

	Context:ExecutionContext::Struct,
) -> Result<Value, String> {

	let CommandWire = Decoded.wire();

	match Decoded {
		Command::Domain::CommandsExecute { command_id, arguments } => {
			let RunTime = RequireRuntime(&Context, Wire::Commands_Execute)?;

			let mut CallArguments = Vec::with_capacity(arguments.len() + 1);

			CallArguments.push(Value::String(command_id));

			CallArguments.extend(arguments);

			CommandsExecute(RunTime, CallArguments).await
		},

		Command::Domain::CommandsExecuteCommand { command_id, arguments } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Commands_Execute_Command)?;

			let mut CallArguments = Vec::with_capacity(arguments.len() + 1);

			CallArguments.push(Value::String(command_id));

			CallArguments.extend(arguments);

			CommandsExecute(RunTime, CallArguments).await
		},

		Command::Domain::CommandsGetAll => {

			CommandsGetAll(RequireRuntime(&Context, Wire::Commands_Get_All)?).await
		},

		Command::Domain::CommandsGetCommands => {

			CommandsGetAll(RequireRuntime(&Context, Wire::Commands_Get_Commands)?).await
		},

		Command::Domain::ConfigurationGet { key } => {

			ConfigurationGet(RequireRuntime(&Context, Wire::Configuration_Get)?, vec![key]).await
		},

		Command::Domain::ConfigurationGetValue { key } => {

			ConfigurationGet(RequireRuntime(&Context, Wire::Configuration_Get_Value)?, vec![key]).await
		},

		Command::Domain::ConfigurationInspect { key, overrides } => {


			match ConfigurationRoute(
				RequireRuntime(&Context, Wire::Configuration_Inspect)?,

				RequireHandle(&Context, Wire::Configuration_Inspect)?,

				Wire::Configuration_Inspect,

				vec![key, overrides],
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: configuration router did not handle the wire",

						Wire::Configuration_Inspect
					))
				},
			}
		},

		Command::Domain::ConfigurationLookup { key } => {

			ConfigurationGet(RequireRuntime(&Context, Wire::Configuration_Lookup)?, vec![key]).await
		},

		Command::Domain::ConfigurationOnDidChange => {
			Ack("Configuration:EventAck")
		},

		Command::Domain::ConfigurationUpdate { key, value } => {

			ConfigurationUpdate(RequireRuntime(&Context, Wire::Configuration_Update)?, vec![Value::String(key), value]).await
		},

		Command::Domain::ConfigurationUpdateValue { key, value } => {

			ConfigurationUpdate(RequireRuntime(&Context, Wire::Configuration_Update_Value)?, vec![Value::String(key), value]).await
		},

		Command::Domain::DebugAddBreakpoints { breakpoints } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Debug_Add_Breakpoints)?;

			let Breakpoints =
				breakpoints.as_array().cloned().unwrap_or_default();

			if Breakpoints.is_empty() {
				Ack("Debug:AddBreakpoints:Empty")
			} else {
				RunTime
					.Environment
					.AddBreakpoints(Breakpoints)
					.await
					.map(|_| json!(null))
					.map_err(|Error| {
						format!("debug:addBreakpoints: {:?}", Error)
					})
			}
		},

		Command::Domain::DebugAsDebugSourceURI { source, session_id } => {
			Ok(DebugSourceURI(&source, &session_id))
		},

		Command::Domain::DebugGetBreakpoints => {

			RequireRuntime(&Context, Wire::Debug_Get_Breakpoints)?
				.Environment
				.GetBreakpoints()
				.await
				.map(|Breakpoints| json!(Breakpoints))
				.map_err(|Error| {
					format!("{}: {:?}", Wire::Debug_Get_Breakpoints, Error)
				})
		},

		Command::Domain::DebugRemoveBreakpoints { breakpoints } => {
			let RunTime =
				RequireRuntime(&Context, Wire::Debug_Remove_Breakpoints)?;

			let Breakpoints =
				breakpoints.as_array().cloned().unwrap_or_default();

			if Breakpoints.is_empty() {
				Ack("Debug:RemoveBreakpoints:Empty")
			} else {
				RunTime
					.Environment
					.RemoveBreakpoints(Breakpoints)
					.await
					.map(|_| json!(null))
					.map_err(|Error| {
						format!("debug:removeBreakpoints: {:?}", Error)
					})
			}
		},

		Command::Domain::DecorationsClear { uri } => {

			DecorationsClear(RequireRuntime(&Context, Wire::Decorations_Clear)?, vec![Value::String(uri)]).await
		},

		Command::Domain::DecorationsGetMany { uris } => {

			DecorationsGetMany(
				RequireRuntime(&Context, Wire::Decorations_Get_Many)?,

				vec![Value::Array(
					uris.into_iter().map(Value::String).collect(),
				)],
			)
			.await
		},

		Command::Domain::DecorationsSet { uri, decoration } => {

			DecorationsSet(RequireRuntime(&Context, Wire::Decorations_Set)?, vec![Value::String(uri), decoration]).await
		},

		Command::Domain::EnvironmentGet { key } => {
			match Context.RunTime().cloned() {
				Some(RunTime) => {
					crate::IPC::WindServiceHandlers::Editor::Configuration::EnvironmentGet::Fn(
						RunTime,

						vec![Value::String(key)],
					)
					.await
				},

				None => {

					Ok(json!(Hosted::Environment::Read::String(&key)
						.ok_or_else(|| {
							format!(
								"Failed to get environment variable: {}",

								std::env::VarError::NotPresent
							)
						})?))
				},
			}
		},

		Command::Domain::GitCancel { arguments } => {
			GitCommand(&Context, Wire::Git_Cancel, arguments).await
		},

		Command::Domain::GitCheckout { arguments } => {
			GitCommand(&Context, Wire::Git_Checkout, arguments).await
		},

		Command::Domain::GitClone { arguments } => {
			GitCommand(&Context, Wire::Git_Clone, arguments).await
		},

		Command::Domain::GitExec { arguments } => {
			GitCommand(&Context, Wire::Git_Exec, arguments).await
		},

		Command::Domain::GitFetch { arguments } => {
			GitCommand(&Context, Wire::Git_Fetch, arguments).await
		},

		Command::Domain::GitIsAvailable { arguments } => {
			GitCommand(&Context, Wire::Git_Is_Available, arguments).await
		},

		Command::Domain::GitPull { arguments } => {
			GitCommand(&Context, Wire::Git_Pull, arguments).await
		},

		Command::Domain::GitPush { arguments } => {
			GitCommand(&Context, Wire::Git_Push, arguments).await
		},

		Command::Domain::GitRevListCount { arguments } => {
			GitCommand(&Context, Wire::Git_Rev_List_Count, arguments).await
		},

		Command::Domain::GitRevParse { arguments } => {
			GitCommand(&Context, Wire::Git_Rev_Parse, arguments).await
		},

		Command::Domain::KeybindingAdd { command_id, keybinding, when } => {
			let RunTime = RequireRuntime(&Context, Wire::Keybinding_Add)?;

			let mut CallArguments =
				vec![Value::String(command_id), Value::String(keybinding)];

			if let Some(When) = when {
				CallArguments.push(Value::String(When));
			}

			KeybindingAdd(RunTime, CallArguments).await
		},

		Command::Domain::KeybindingEvaluateWhen { clause, context } => {

			let Clause = clause.map(Value::String).unwrap_or(Value::Null);

			let ContextValue = context.unwrap_or(Value::Null);

			KeybindingEvaluateWhen(RequireRuntime(&Context, Wire::Keybinding_Evaluate_When)?, vec![Clause, ContextValue]).await
		},

		Command::Domain::KeybindingGetAll => {

			KeybindingGetAll(RequireRuntime(&Context, Wire::Keybinding_Get_All)?).await
		},

		Command::Domain::KeybindingLookup { command_id } => {

			KeybindingLookup(RequireRuntime(&Context, Wire::Keybinding_Lookup)?, vec![Value::String(command_id)]).await
		},

		Command::Domain::KeybindingRemove { command_id } => {

			KeybindingRemove(RequireRuntime(&Context, Wire::Keybinding_Remove)?, vec![Value::String(command_id)]).await
		},

		Command::Domain::KeybindingResolve { key_expression, context } => {

			KeybindingResolve(
				RequireRuntime(&Context, Wire::Keybinding_Resolve)?,

				vec![Value::String(key_expression), context],
			)
			.await
		},

		Command::Domain::LocalPTYAcknowledgeDataEvent
		| Command::Domain::LocalPTYOrphanQuestionReply
		| Command::Domain::LocalPTYReduceConnectionGraceTime
		| Command::Domain::LocalPTYUpdateIcon
		| Command::Domain::LocalPTYUpdateTitle => Ack("Terminal:TerminalRouter"),

		Command::Domain::LocalPTYAcceptDetachInstanceReply
		| Command::Domain::LocalPTYGetWslPath
		| Command::Domain::LocalPTYRequestDetachInstance
		| Command::Domain::LocalPTYSetNextCommandID
		| Command::Domain::LocalPTYSetParentWindow
		| Command::Domain::LocalPTYSetUnicodeVersion => PTYAcknowledge(),

		Command::Domain::LocalPTYAttachToProcess { arguments } => {

			AttachToProcess(RequireRuntime(&Context, Wire::Local_PTY_Attach_To_Process)?, arguments).await
		},

		Command::Domain::LocalPTYClearBuffer { terminal_id } => {
			let Arguments = [json!(terminal_id)];

			#[cfg(not(feature = "ReactorTerminal"))]
			{
				PTYClearBuffer(&Arguments)
			}

			#[cfg(feature = "ReactorTerminal")]
			{
				PTYClearBuffer(&Arguments).await
			}
		},

		Command::Domain::LocalPTYCreateProcess { arguments } => {

			LocalPTYCreateProcess(RequireRuntime(&Context, Wire::Local_PTY_Create_Process)?, arguments).await
		},

		Command::Domain::LocalPTYDetachFromProcess { arguments } => {

			DetachFromProcess(RequireRuntime(&Context, Wire::Local_PTY_Detach_From_Process)?, arguments).await
		},

		Command::Domain::LocalPTYDispose { terminal_id }

		| Command::Domain::LocalPTYShutdown { terminal_id }

		| Command::Domain::TerminalDispose { terminal_id } => {

			TerminalDispose(RequireRuntime(&Context, CommandWire)?, vec![json!(terminal_id)]).await
		},

		Command::Domain::LocalPTYFreePortKillProcess { port } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Free_Port_Kill_Process,

				vec![json!(port)],
			)
			.await
		},

		Command::Domain::LocalPTYReviveTerminalProcesses { arguments } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Revive_Terminal_Processes,

				arguments,
			)
			.await
		},

		Command::Domain::LocalPTYSetActive { terminal_id } => {
			let Arguments = match terminal_id {
				Some(ID) => vec![json!(ID)],

				None => Vec::new(),
			};

			TerminalCommand(&Context, Wire::Local_PTY_Set_Active, Arguments).await
		},

		Command::Domain::LocalPTYSetCWD { terminal_id, cwd } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Set_CWD,

				vec![json!(terminal_id), Value::String(cwd)],
			)
			.await
		},

		Command::Domain::LocalPTYSetInteracted { payload } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Set_Interacted,

				vec![payload],
			)
			.await
		},

		Command::Domain::LocalPTYSetShellIntegrationActive { terminal_id } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Set_Shell_Integration_Active,

				vec![json!(terminal_id)],
			)
			.await
		},

		Command::Domain::LocalPTYShellExecutionEnd { payload } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Shell_Execution_End,

				vec![payload],
			)
			.await
		},

		Command::Domain::LocalPTYShellExecutionStart { payload } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Shell_Execution_Start,

				vec![payload],
			)
			.await
		},

		Command::Domain::LocalPTYStart { terminal_id } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Start,

				vec![json!(terminal_id)],
			)
			.await
		},

		Command::Domain::LocalPTYUpdateProperty { terminal_id, property_id, value } => {
			TerminalCommand(
				&Context,

				Wire::Local_PTY_Update_Property,

				vec![
					json!(terminal_id),

					json!(property_id),

					Value::String(value),
				],
			)
			.await
		},

		Command::Domain::LocalPTYGetBackendOS => {
			Ok(json!(if Hosted::Platform::Is_MacOS::Const {
				1
			} else if Hosted::Platform::Is_Windows::Const {
				3
			} else {
				2
			}))
		},

		Command::Domain::LocalPTYGetCWD { terminal_id } => {

			PTYGetCWD(RequireRuntime(&Context, Wire::Local_PTY_Get_CWD)?, &[json!(terminal_id)])
		},

		Command::Domain::LocalPTYGetDefaultSystemShell => {
			LocalPTYGetDefaultShell().await
		},

		Command::Domain::LocalPTYGetEnvironment => LocalPTYGetEnvironment().await,

		Command::Domain::LocalPTYGetInitialCWD { terminal_id } => {

			PTYGetInitialCWD(RequireRuntime(&Context, Wire::Local_PTY_Get_Initial_CWD)?, &[json!(terminal_id)])
		},

		Command::Domain::LocalPTYGetLatency
		| Command::Domain::LocalPTYGetPerformanceMarks => Ok(json!([])),

		Command::Domain::LocalPTYGetProfiles => LocalPTYGetProfiles().await,

		Command::Domain::LocalPTYGetRevivedPTYNewID { old_id } => {


			match TerminalRoute(
				RequireRuntime(
				&Context,

				Wire::Local_PTY_Get_Revived_PTY_New_ID,
			)?,

				RequireHandle(
				&Context,

				Wire::Local_PTY_Get_Revived_PTY_New_ID,
			)?,

				Wire::Local_PTY_Get_Revived_PTY_New_ID,

				vec![Value::Null, json!(old_id)],
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: terminal router did not handle the wire",

						Wire::Local_PTY_Get_Revived_PTY_New_ID
					))
				},
			}
		},

		Command::Domain::LocalPTYGetTerminalLayoutInfo => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Local_PTY_Get_Terminal_Layout_Info,
			)?;

			let Store:Arc<dyn Common::Storage::Provider::StorageProviderTrait> =
				RunTime.Environment.Require();

			match Store
				.GetStorageValue(true, Wire::Terminal_Layout_Info)
				.await
			{
				Ok(Some(Stored)) => Ok(Stored),

				Ok(None) => Ack("Terminal:TerminalRouter"),

				Err(Error) => {
					crate::dev_log!(
						"terminal",

						"warn: [getTerminalLayoutInfo] storage read failed: {}",

						Error
					);

					Ack("Terminal:TerminalRouter")
				},
			}
		},

		Command::Domain::LocalPTYInput { terminal_id, text }

		| Command::Domain::LocalPTYProcessBinary { terminal_id, text }

		| Command::Domain::LocalPTYWrite { terminal_id, text }

		| Command::Domain::TerminalSendText { terminal_id, text } => {

			TerminalSendText(
				RequireRuntime(&Context, CommandWire)?,

				vec![json!(terminal_id), Value::String(text)],
			)
			.await
		},

		Command::Domain::LocalPTYInstallAutoReply { arguments } => {


			match TerminalRoute(
				RequireRuntime(&Context, Wire::Local_PTY_Install_Auto_Reply)?,

				RequireHandle(&Context, Wire::Local_PTY_Install_Auto_Reply)?,

				Wire::Local_PTY_Install_Auto_Reply,

				arguments,
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: terminal router did not handle the wire",

						Wire::Local_PTY_Install_Auto_Reply
					))
				},
			}
		},

		Command::Domain::LocalPTYListProcesses => {
			let RunTime = RequireRuntime(&Context, Wire::Local_PTY_List_Processes)?;

			let Terminals =
				RunTime.Environment.ApplicationState.Feature.Terminals.GetAll();

			let mut Entries:Vec<_> = Terminals.values().collect();

			Entries.sort_by_key(|T| T.Identifier);

			let Processes:Vec<Value> = Entries
				.into_iter()
				.map(|T| {
					json!({
						"color": Value::Null,
						"cwd": T.GetWorkingDirectory(),
						"environmentVariableCollections": Value::Null,
						"fixedDimensions": Value::Null,
						"hasChildProcesses": false,
						"hideFromUser": false,
						"icon": Value::Null,
						"id": T.Identifier,
						"isFeatureTerminal": false,
						"isOrphan": false,
						"pid": T.OSProcessIdentifier.unwrap_or(0),
						"shellLaunchConfig": {
							"args": T.ShellArguments,
							"executable": T.ShellPath,
						},
						"title": if T.Title.is_empty() { T.Name.clone() } else { T.Title.clone() },
						"titleSource": 0,
						"type": Value::Null,
						"workspaceId": "",
						"workspaceName": "",
					})
				})
				.collect();

			Ok(json!(Processes))
		},

		Command::Domain::LocalPTYRefreshProperty { terminal_id, property_id } => {


			match TerminalRoute(
				RequireRuntime(&Context, Wire::Local_PTY_Refresh_Property)?,

				RequireHandle(&Context, Wire::Local_PTY_Refresh_Property)?,

				Wire::Local_PTY_Refresh_Property,

				vec![json!(terminal_id), json!(property_id)],
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: terminal router did not handle the wire",

						Wire::Local_PTY_Refresh_Property
					))
				},
			}
		},

		Command::Domain::LocalPTYSendSignal { terminal_id, signal } => {

			PTYSendSignal(
				RequireRuntime(&Context, Wire::Local_PTY_Send_Signal)?,

				&[json!(terminal_id), Value::String(signal)],
			)
		},

		Command::Domain::LocalPTYResize { arguments } => {

			LocalPTYResize(RequireRuntime(&Context, Wire::Local_PTY_Resize)?, arguments).await
		},

		Command::Domain::LocalPTYSerializeTerminalState => {

			SerializeTerminalState(
				RequireRuntime(
					&Context,

					Wire::Local_PTY_Serialize_Terminal_State,
				)?,

				Vec::new(),
			)
			.await
		},

		Command::Domain::LocalPTYShutdownAll => {

			PTYShutdownAll(RequireRuntime(&Context, Wire::Local_PTY_Shutdown_All)?).await
		},

		Command::Domain::LocalPTYSetTerminalLayoutInfo { payload } => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Local_PTY_Set_Terminal_Layout_Info,
			)?;

			let Store:Arc<dyn Common::Storage::Provider::StorageProviderTrait> =
				RunTime.Environment.Require();

			let _ = Store
				.UpdateStorageValue(
					true,

					Wire::Terminal_Layout_Info.to_string(),

					Some(payload),
				)
				.await;

			Ack("Terminal:TerminalRouter")
		},

		Command::Domain::LocalPTYSpawn { options }

		| Command::Domain::TerminalCreate { options } => {

			TerminalCreate(RequireRuntime(&Context, CommandWire)?, vec![options]).await
		},

		Command::Domain::LocalPTYUninstallAllAutoReplies => {


			match TerminalRoute(
				RequireRuntime(
				&Context,

				Wire::Local_PTY_Uninstall_All_Auto_Replies,
			)?,

				RequireHandle(
				&Context,

				Wire::Local_PTY_Uninstall_All_Auto_Replies,
			)?,

				Wire::Local_PTY_Uninstall_All_Auto_Replies,

				Vec::new(),
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: terminal router did not handle the wire",

						Wire::Local_PTY_Uninstall_All_Auto_Replies
					))
				},
			}
		},

		Command::Domain::NotificationEndProgress { id } => {

			NotificationEndProgress(RequireHandle(&Context, Wire::Notification_End_Progress)?, vec![Value::String(id)]).await
		},

		Command::Domain::NotificationShow { message, severity, actions } => {

			NotificationShow(
				RequireHandle(&Context, Wire::Notification_Show)?,

				vec![
					Value::String(message),

					Value::String(severity),

					actions,
				],
			)
			.await
		},

		Command::Domain::NotificationShowProgress { title, cancellable } => {

			NotificationShowProgress(
				RequireHandle(&Context, Wire::Notification_Show_Progress)?,

				vec![Value::String(title), json!(cancellable)],
			)
			.await
		},

		Command::Domain::NotificationUpdateProgress { id, increment, message } => {

			NotificationUpdateProgress(
				RequireHandle(&Context, Wire::Notification_Update_Progress)?,

				vec![
					Value::String(id),

					json!(increment),

					Value::String(message),
				],
			)
			.await
		},

		Command::Domain::OutputAppendLine { channel, text } => {

			OutputAppendLine(
				RequireHandle(&Context, Wire::Output_Append_Line)?,

				vec![Value::String(channel), Value::String(text)],
			)
			.await
		},

		Command::Domain::OutputClear { channel } => {

			OutputClear(RequireHandle(&Context, Wire::Output_Clear)?, vec![Value::String(channel)]).await
		},

		Command::Domain::OutputCreate { channel } => {

			OutputCreate(RequireHandle(&Context, Wire::Output_Create)?, vec![Value::String(channel)]).await
		},

		Command::Domain::OutputDispose { channel } => {

			OutputDispose(RequireHandle(&Context, Wire::Output_Dispose)?, vec![Value::String(channel)]).await
		},

		Command::Domain::OutputReplace { channel, text } => {

			OutputReplace(
				RequireHandle(&Context, Wire::Output_Replace)?,

				vec![Value::String(channel), Value::String(text)],
			)
			.await
		},

		Command::Domain::OutputShow { channel } => {

			OutputShow(RequireHandle(&Context, Wire::Output_Show)?, vec![Value::String(channel)]).await
		},

		Command::Domain::ProgressBegin { location, title, cancellable } => {

			ProgressBegin(
				RequireHandle(&Context, Wire::Progress_Begin)?,

				vec![
					Value::String(location),

					Value::String(title),

					json!(cancellable),
				],
			)
			.await
		},

		Command::Domain::ProgressEnd { id } => {

			ProgressEnd(RequireHandle(&Context, Wire::Progress_End)?, vec![Value::String(id)]).await
		},

		Command::Domain::SCMGetSourceControls => {
			Ok(json!([]))
		},

		Command::Domain::SCMSetActiveProvider { handle } => {

			crate::dev_log!("scm", "scm:setActiveProvider handle={}", (handle as u32));

			Ack("SCM:ActiveProviderSet")
		},

		Command::Domain::SearchCancel { search_id } => {

			match SearchRoute(RequireRuntime(&Context, Wire::Search_Cancel)?, Wire::Search_Cancel, vec![search_id]).await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: search router did not handle the wire",

						Wire::Search_Cancel
					))
				},
			}
		},

		Command::Domain::SearchClearCache => {
			crate::Environment::Workspace::WorkspaceProvider::Cache::ClearFindFilesCache::Fn();

			Ack("Search:CacheCleared")
		},

		Command::Domain::SearchFileSearch { arguments } => {

			SearchFindFiles(RequireRuntime(&Context, Wire::Search_File_Search)?, arguments).await
		},

		Command::Domain::SearchFindFiles { arguments } => {

			SearchFindFiles(RequireRuntime(&Context, Wire::Search_Find_Files)?, arguments).await
		},

		Command::Domain::SearchFindInFiles { arguments } => {

			SearchFindInFiles(RequireRuntime(&Context, Wire::Search_Find_In_Files)?, arguments).await
		},

		Command::Domain::SearchOnDidChangeResult => Ack("Search:EventAck"),

		Command::Domain::SearchSearchFile { arguments } => {

			SearchFindFiles(RequireRuntime(&Context, Wire::Search_Search_File)?, arguments).await
		},

		Command::Domain::SearchSearchText { arguments } => {

			SearchFindInFiles(RequireRuntime(&Context, Wire::Search_Search_Text)?, arguments).await
		},

		Command::Domain::SearchTextSearch { arguments } => {

			SearchFindInFiles(RequireRuntime(&Context, Wire::Search_Text_Search)?, arguments).await
		},

		Command::Domain::StorageClose => Ack("Storage:Closed"),

		Command::Domain::StorageDelete { key } => {

			StorageDelete(RequireRuntime(&Context, Wire::Storage_Delete)?, vec![Value::String(key)]).await
		},

		Command::Domain::StorageGet { key } => {

			StorageGet(RequireRuntime(&Context, Wire::Storage_Get)?, vec![Value::String(key)]).await
		},

		Command::Domain::StorageGetItems { request } => {

			StorageGetItems(RequireRuntime(&Context, Wire::Storage_Get_Items)?, vec![request]).await
		},

		Command::Domain::StorageIsUsed { request } => {

			StorageIsUsed(RequireRuntime(&Context, Wire::Storage_Is_Used)?, vec![request]).await
		},

		Command::Domain::StorageKeys => {

			StorageKeys(RequireRuntime(&Context, Wire::Storage_Keys)?).await
		},

		Command::Domain::StorageLogStorage { payload }

		| Command::Domain::StorageOnDidChangeItems { payload } => {
			if let Some(Handle) = Context.ApplicationHandle() {
				let _ = Handle.emit("sky://storage/changed", &payload);
			}

			Ack("Storage:EventAck")
		},

		Command::Domain::StorageOptimize => {


			match StorageRoute(
				RequireRuntime(&Context, Wire::Storage_Optimize)?,

				RequireHandle(&Context, Wire::Storage_Optimize)?,

				Wire::Storage_Optimize,

				Vec::new(),
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: storage router did not handle the wire",

						Wire::Storage_Optimize
					))
				},
			}
		},

		Command::Domain::StorageSet { key, value } => {

			StorageSet(RequireRuntime(&Context, Wire::Storage_Set)?, vec![Value::String(key), value]).await
		},

		Command::Domain::StorageUpdateItems { request } => {

			StorageUpdateItems(RequireRuntime(&Context, Wire::Storage_Update_Items)?, vec![request]).await
		},

		Command::Domain::ProcessGetArch => {
			Ok(json!(match std::env::consts::ARCH {
				"x86_64" => "x64",
				"aarch64" => "arm64",
				"x86" => "ia32",
				_ => "x64",
			}))
		},

		Command::Domain::ProcessGetCPUInfo => {
			// Return a single-entry array matching Node.js `os.cpus()` shape.
			Ok(json!([{
				"model": format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
				"speed": 0u32,
				"times": { "idle": 0u64, "irq": 0u64, "nice": 0u64, "sys": 0u64, "user": 0u64 },
			}]))
		},

		Command::Domain::ProcessGetExecPath => {
			Ok(json!(
				std::env::current_exe()
					.unwrap_or_default()
					.to_string_lossy()
					.into_owned()
			))
		},

		Command::Domain::ProcessGetMemoryInfo => {
			// Electron's `process.getProcessMemoryInfo()` shape, in KILOBYTES
			// (VS Code's About/diagnostics panel multiplies accordingly). Real
			// resident-set numbers via sysinfo; peak and private/shared splits
			// aren't exposed by sysinfo, so resident is reported for all three
			// resident-derived fields.
			let ResidentKB = sysinfo::get_current_pid()
				.ok()
				.and_then(|PID| {
					let mut System = sysinfo::System::new().ok()?;

					System.refresh_processes(
						sysinfo::ProcessesToUpdate::Some(&[PID]),

						true,
					);

					System
						.process(PID)
						.map(|Process| Process.memory() / 1024)
				})
				.unwrap_or(0);

			Ok(json!({
				"peakWorkingSetSize": ResidentKB,
				"privateBytes": ResidentKB,
				"sharedBytes": 0u64,
				"workingSetSize": ResidentKB,
			}))
		},

		Command::Domain::ProcessGetPID => Ok(json!(std::process::id())),

		Command::Domain::ProcessGetPlatform => {
			Ok(json!(match std::env::consts::OS {
				"windows" => "win32",
				"macos" => "darwin",
				_ => "linux",
			}))
		},

		Command::Domain::TerminalHide { terminal_id } => {

			TerminalHide(RequireRuntime(&Context, Wire::Terminal_Hide)?, vec![json!(terminal_id)]).await
		},

		Command::Domain::TerminalShow { terminal_id, preserve_focus } => {

			TerminalShow(
				RequireRuntime(&Context, Wire::Terminal_Show)?,

				vec![json!(terminal_id), json!(preserve_focus)],
			)
			.await
		},

		Command::Domain::ThemesGetActive => {

			ThemesGetActive(RequireRuntime(&Context, Wire::Themes_Get_Active)?).await
		},

		Command::Domain::ThemesList => {

			ThemesList(RequireRuntime(&Context, Wire::Themes_List)?).await
		},

		Command::Domain::ThemesSet { theme_id } => {

			ThemesSet(RequireRuntime(&Context, Wire::Themes_Set)?, vec![Value::String(theme_id)]).await
		},

		Command::Domain::WindowGetActiveWindowCount => Ok(json!(1)),

		Command::Domain::WindowSetTitle { title } => {
			let Handle = RequireHandle(&Context, Wire::Window_Set_Title)?;

			if !title.is_empty() {
				if let Some(Window) = Handle.get_webview_window("main") {
					let _ = Window.set_title(&title);
				}
			}

			Ack("Window:TitleSet")
		},

		Command::Domain::WorkbenchGetConfiguration => {

			WorkbenchConfiguration(RequireRuntime(&Context, Wire::Workbench_Get_Configuration)?, Vec::new()).await
		},

		Command::Domain::WorkingCopyGetAllDirty => {

			WorkingCopyGetAllDirty(RequireRuntime(&Context, Wire::Working_Copy_Get_All_Dirty)?).await
		},

		Command::Domain::WorkingCopyGetDirtyCount => {

			WorkingCopyGetDirtyCount(RequireRuntime(&Context, Wire::Working_Copy_Get_Dirty_Count)?).await
		},

		Command::Domain::WorkingCopyIsDirty { uri } => {

			WorkingCopyIsDirty(RequireRuntime(&Context, Wire::Working_Copy_Is_Dirty)?, vec![Value::String(uri)]).await
		},

		Command::Domain::WorkingCopySetDirty { uri, dirty } => {

			WorkingCopySetDirty(
				RequireRuntime(&Context, Wire::Working_Copy_Set_Dirty)?,

				vec![Value::String(uri), json!(dirty)],
			)
			.await
		},

		Command::Domain::WorkspacesAddFolder { uri, name } => {

			WorkSpacesAddFolder(RequireRuntime(&Context, Wire::Workspaces_Add_Folder)?, vec![Value::String(uri), name]).await
		},

		Command::Domain::WorkspacesAddRecentlyOpened { entries } => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Add_Recently_Opened,

				vec![Value::Array(entries)],
			)
			.await
		},

		Command::Domain::WorkspacesClearRecentlyOpened => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Clear_Recently_Opened,

				Vec::new(),
			)
			.await
		},

		Command::Domain::WorkspacesCreateUntitledWorkspace => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Create_Untitled_Workspace,

				Vec::new(),
			)
			.await
		},

		Command::Domain::WorkspacesDeleteUntitledWorkspace { target } => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Delete_Untitled_Workspace,

				vec![target],
			)
			.await
		},

		Command::Domain::WorkspacesEnterWorkspace { target } => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Enter_Workspace,

				vec![target],
			)
			.await
		},

		Command::Domain::WorkspacesAddWorkSpaceFolders { uri, name } => {

			WorkSpacesAddFolder(RequireRuntime(&Context, Wire::Workspaces_Add_Work_Space_Folders)?, vec![Value::String(uri), name]).await
		},

		Command::Domain::WorkspacesGetDirtyWorkspaces => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Workspaces_Get_Dirty_Workspaces,
			)?;


			match WorkspacesRoute(
				RequireHandle(&Context, Wire::Workspaces_Get_Dirty_Workspaces)?,

				RunTime,

				Wire::Workspaces_Get_Dirty_Workspaces,

				Vec::new(),
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: workspaces router did not handle the wire",

						Wire::Workspaces_Get_Dirty_Workspaces
					))
				},
			}
		},

		Command::Domain::WorkspacesGetFolders => {

			WorkSpacesGetFolders(RequireRuntime(&Context, Wire::Workspaces_Get_Folders)?).await
		},

		Command::Domain::WorkspacesGetName => {

			WorkSpacesGetName(RequireRuntime(&Context, Wire::Workspaces_Get_Name)?).await
		},

		Command::Domain::WorkspacesGetRecentlyOpened => {
			crate::IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn()
		},

		Command::Domain::WorkspacesGetWorkSpaceName => {

			LabelGetWorkSpace(RequireRuntime(&Context, Wire::Workspaces_Get_Work_Space_Name)?).await
		},

		Command::Domain::WorkspacesGetWorkspace => {

			WorkSpacesGetFolders(RequireRuntime(&Context, Wire::Workspaces_Get_Workspace)?).await
		},

		Command::Domain::WorkspacesGetWorkspaceFolders => {

			WorkSpacesGetFolders(RequireRuntime(&Context, Wire::Workspaces_Get_Workspace_Folders)?).await
		},

		Command::Domain::WorkspacesGetWorkspaceIdentifier => {
			let RunTime = RequireRuntime(
				&Context,

				Wire::Workspaces_Get_Workspace_Identifier,
			)?;


			match WorkspacesRoute(
				RequireHandle(
				&Context,

				Wire::Workspaces_Get_Workspace_Identifier,
			)?,

				RunTime,

				Wire::Workspaces_Get_Workspace_Identifier,

				Vec::new(),
			)
			.await
			{
				Some(Outcome) => Outcome,

				None => {
					Err(format!(
						"{}: workspaces router did not handle the wire",

						Wire::Workspaces_Get_Workspace_Identifier
					))
				},
			}
		},

		Command::Domain::WorkspacesRemoveFolder { uri } => {

			WorkSpacesRemoveFolder(RequireRuntime(&Context, Wire::Workspaces_Remove_Folder)?, vec![Value::String(uri)]).await
		},

		Command::Domain::WorkspacesRemoveRecentlyOpened { uri } => {
			WorkspacesCommand(
				&Context,

				Wire::Workspaces_Remove_Recently_Opened,

				vec![Value::String(uri)],
			)
			.await
		},

		Command::Domain::WorkspacesRemoveWorkSpaceFolders { uri } => {

			WorkSpacesRemoveFolder(RequireRuntime(
				&Context,

				Wire::Workspaces_Remove_Work_Space_Folders,
			)?, vec![Value::String(uri)]).await
		},
	}
}

/// A typed intentional null acknowledgement with the given static reason.
#[cfg(feature = "ReactorDomainCommands")]
fn Ack(Reason:&'static str) -> Result<Value, String> {

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(Reason),
	)
}

/// Replicates `SourceControl::Debug::SourceURI::Fn` verbatim: resolves a DAP
/// `Source` and session id to a `debug:sourceReference` URI, a `file:` URI or
/// `null` (the `debug:asDebugSourceUri` route arm is pure and ignores its
/// runtime and handle, so the row is detached).
#[cfg(feature = "ReactorDomainCommands")]
fn DebugSourceURI(Source:&Value, SessionID:&str) -> Value {

	let SourceReference =
		Source.get("sourceReference").and_then(Value::as_u64).unwrap_or(0);

	if SourceReference > 0 {
		return json!(format!(
			"debug:sourceReference?sourceReference={}{}",

			SourceReference,

			(match SessionID.is_empty() {
				true => String::new(),

				false => format!("&session={}", SessionID),
			})
		));
	}

	let Some(Path) = Source
		.get("path")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())

	else {
		return Value::Null;
	};

	if Path.contains("://") {
		return json!(Path);
	}

	match url::Url::from_file_path(Path) {
		Ok(URL) => json!(URL.as_str()),

		Err(_) => {
			json!(Hosted::URL::File::Fn(&Hosted::Path::Slash::Fn(Path)))
		},
	}
}

/// Routes one `localPty:*` command through the existing terminal router
/// verbatim.
///
/// Every wave-9 `localPty` descriptor row is a wire `TerminalRouter::route`
/// claims, so the router's `None` outcome is unreachable here; it still maps
/// to a documented error naming the wire.
#[cfg(feature = "ReactorDomainCommands")]
async fn TerminalCommand(
	Context:&ExecutionContext::Struct,

	Wire:&str,

	arguments:Vec<Value>,
) -> Result<Value, String> {

	let RunTime = RequireRuntime(Context, Wire)?;

	let Handle = RequireHandle(Context, Wire)?;

	match TerminalRoute(RunTime, Handle, Wire, arguments).await {
		Some(Outcome) => Outcome,

		None => {
			Err(format!("{}: terminal router did not handle the wire", Wire))
		},
	}
}

/// Routes one `workspaces:*` command through the existing workspace router
/// verbatim.
///
/// Every wave-9 workspace descriptor row is a wire
/// `WorkSpacesRouter::route` claims, so the router's `None` outcome is
/// unreachable here; it still maps to a documented error naming the wire.
#[cfg(feature = "ReactorDomainCommands")]
async fn WorkspacesCommand(
	Context:&ExecutionContext::Struct,

	Wire:&str,

	arguments:Vec<Value>,
) -> Result<Value, String> {

	let RunTime = RequireRuntime(Context, Wire)?;

	let Handle = RequireHandle(Context, Wire)?;

	match WorkspacesRoute(Handle, RunTime, Wire, arguments).await {
		Some(Outcome) => Outcome,

		None => {
			Err(format!("{}: workspaces router did not handle the wire", Wire))
		},
	}
}

/// Routes one `git:*` command through the existing Git router verbatim.
#[cfg(feature = "ReactorDomainCommands")]
async fn GitCommand(
	Context:&ExecutionContext::Struct,

	Wire:&str,

	arguments:Vec<Value>,
) -> Result<Value, String> {

	let RunTime = RequireRuntime(Context, Wire)?;

	let Handle = RequireHandle(Context, Wire)?;

	Store::Foundation::Discard::Routed::Fn(
		GitRoute(Handle, RunTime, Wire, arguments).await,

		Wire,
	)
}

/// The carried runtime, or a documented missing-context error naming `Wire`.
#[cfg(feature = "ReactorDomainCommands")]
fn RequireRuntime(
	Context:&ExecutionContext::Struct,

	Wire:&str,
) -> Result<Arc<ApplicationRunTime>, String> {

	Context.RunTime().cloned().ok_or_else(|| {
		format!("{}: requires an application runtime context", Wire)
	})
}

/// The carried application handle, or a documented missing-context error
/// naming `Wire`.
#[cfg(feature = "ReactorDomainCommands")]
fn RequireHandle(
	Context:&ExecutionContext::Struct,

	Wire:&str,
) -> Result<AppHandle<Wry>, String> {

	Context.ApplicationHandle().cloned().ok_or_else(|| {
		format!("{}: requires an application handle context", Wire)
	})
}

use std::sync::Arc;

use Common::{
	Debug::ContractDebug as _,
	Environment::Requires::EnvironmentRequires as _,
	Storage::Provider::StorageProviderTrait as _,
};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Manager, Wry};

use Store::Foundation::Vocabulary::IPC as Wire;

use crate::{
	IPC::WindServiceHandlers::{
		Dispatch::Commands::{
			Execute::Fn as CommandsExecute,
			GetAll::Fn as CommandsGetAll,
		},
		Editor::{
			Configuration::{
				Get::Fn as ConfigurationGet,
				Router::route::Fn as ConfigurationRoute,
				Update::Fn as ConfigurationUpdate,
				Workbench::Fn as WorkbenchConfiguration,
			},
			Output::{
				OutputAppendLine::Fn as OutputAppendLine,
				OutputClear::Fn as OutputClear,
				OutputCreate::Fn as OutputCreate,
				OutputDispose::Fn as OutputDispose,
				OutputReplace::Fn as OutputReplace,
				OutputShow::Fn as OutputShow,
			},
			Search::{
				FindFiles::Fn as SearchFindFiles,
				FindInFiles::Fn::Fn as SearchFindInFiles,
				SearchRouter::route as SearchRoute,
			},
			Storage::{
				Router::route as StorageRoute,
				StorageDelete::Fn as StorageDelete,
				StorageGet::Fn as StorageGet,
				StorageGetItems::Fn as StorageGetItems,
				StorageIsUsed::Fn::Fn as StorageIsUsed,
				StorageKeys::Fn as StorageKeys,
				StorageSet::Fn as StorageSet,
				StorageUpdateItems::Fn as StorageUpdateItems,
			},
			UI::{
				Decorations::{
					DecorationsClear::Fn as DecorationsClear,
					DecorationsGetMany::Fn as DecorationsGetMany,
					DecorationsSet::Fn as DecorationsSet,
				},
				Keybinding::{
					KeybindingAdd::Fn as KeybindingAdd,
					KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
					KeybindingGetAll::Fn as KeybindingGetAll,
					KeybindingLookup::Fn as KeybindingLookup,
					KeybindingRemove::Fn as KeybindingRemove,
					KeybindingResolve::Fn::Fn as KeybindingResolve,
				},
				Notification::{
					NotificationEndProgress::Fn as NotificationEndProgress,
					NotificationShow::Fn as NotificationShow,
					NotificationShowProgress::Fn as NotificationShowProgress,
					NotificationUpdateProgress::Fn as NotificationUpdateProgress,
				},
				Progress::{
					ProgressBegin::Fn as ProgressBegin,
					ProgressEnd::Fn as ProgressEnd,
				},
				Themes::{
					ThemesGetActive::Fn as ThemesGetActive,
					ThemesList::Fn as ThemesList,
					ThemesSet::Fn as ThemesSet,
				},
				WorkingCopy::{
					WorkingCopyGetAllDirty::Fn as WorkingCopyGetAllDirty,
					WorkingCopyGetDirtyCount::Fn as WorkingCopyGetDirtyCount,
					WorkingCopyIsDirty::Fn as WorkingCopyIsDirty,
					WorkingCopySetDirty::Fn as WorkingCopySetDirty,
				},
				Workspaces::{
					WorkSpacesAddFolder::Fn as WorkSpacesAddFolder,
					WorkSpacesGetFolders::Fn as WorkSpacesGetFolders,
					WorkSpacesGetName::Fn as WorkSpacesGetName,
					WorkSpacesRemoveFolder::Fn as WorkSpacesRemoveFolder,
				},
			},
			Workspaces::WorkSpacesRouter::route as WorkspacesRoute,
		},
		Native::{
			FileSystem::Native::File::{
				FileCloneNative,
				FileDeleteNative,
				FileExistsNative,
				FileMkdirNative,
				FileReadNative,
				FileReaddirNative,
				FileRealpath,
				FileRenameNative,
				FileStatNative,
				FileWriteNative,
			},
			Terminal::{
				LocalPTY::{
					AttachToProcess::Fn as AttachToProcess,
					DetachFromProcess::Fn as DetachFromProcess,
					LocalPTYCreateProcess::Fn as LocalPTYCreateProcess,
					LocalPTYGetDefaultShell::Fn as LocalPTYGetDefaultShell,
					LocalPTYGetEnvironment::Fn as LocalPTYGetEnvironment,
					LocalPTYGetProfiles::Fn as LocalPTYGetProfiles,
					LocalPTYResize::Fn as LocalPTYResize,
				},
				Session::{
					PTYMisc::{
						Acknowledge::Fn as PTYAcknowledge,
						Clear_Buffer::Fn as PTYClearBuffer,
						Get_CWD::Fn as PTYGetCWD,
						Get_Initial_CWD::Fn as PTYGetInitialCWD,
						Send_Signal::Fn as PTYSendSignal,
						Shutdown_All::Fn as PTYShutdownAll,
					},
					SerializeTerminalState::Fn as SerializeTerminalState,
					TerminalCreate::Fn as TerminalCreate,
					TerminalDispose::Fn as TerminalDispose,
					TerminalHide::Fn as TerminalHide,
					TerminalSendText::Fn as TerminalSendText,
					TerminalShow::Fn as TerminalShow,
				},
				TerminalRouter::route as TerminalRoute,
			},
		},
		SourceControl::Git::Router::route as GitRoute,
		Workspace::Navigation::Label::LabelGetWorkSpace::Fn as LabelGetWorkSpace,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};

use super::{
	super::{Command, ExecutionContext},
	Detached,
};
