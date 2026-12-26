//! # LibraryMountain::IPC::ReactorDomainCommands::Remaining: typed decode for the remaining native command, keybinding, decoration, localPty, git, task and workspace wires
//!
//! ## Contract
//!
//! - `Decode(Wire, Arguments) -> Result<Option<Command::Enum>, String>` decodes
//!   the 59 descriptor rows that are not mapped by the original `Decode::Fn`
//!   match; every other wire returns `Ok(None)` unchanged.
//! - `commands:execute` and `commands:executeCommand` read the required string
//!   `command_id` at position 0 (a missing or non-string value reproduces the
//!   handler's own `"commands:execute requires string command_id as first
//!   argument"` error) and carry every post-id positional argument verbatim in
//!   `arguments`.
//! - `themes:set` reads the required string `themeId` at position 0 (missing or
//!   non-string -> `"themes:set requires themeId as first argument"`).
//! - `keybinding:add` reads the required string `commandId` at position 0
//!   (missing or non-string -> `"keybinding:add requires commandId"`), the
//!   required string `keybinding` at position 1 (missing or non-string ->
//!   `"keybinding:add requires keybinding"`) and the optional string `when` at
//!   position 2 (`None` when absent or not a string, matching `Texted`).
//! - `keybinding:remove` and `keybinding:lookup` read the required string
//!   `commandId` at position 0 (missing or non-string -> `"keybinding:remove
//!   requires commandId"` / `"keybinding:lookup requires commandId"`).
//! - `keybinding:getAll` takes no arguments and ignores extras.
//! - `keybinding:resolve` reads the required string key expression at position
//!   0 (missing or non-string -> `"keybinding:resolve requires a key
//!   expression"`) and the optional object context at position 1 (absent or
//!   non-object -> `{}`).
//! - `keybinding:evaluateWhen` reads the optional string clause at position 0
//!   (`None` when absent or not a string) and the optional object context at
//!   position 1 (`None` when absent or not an object, selecting the provider's
//!   live context in the handler).
//! - `debug:asDebugSourceUri` carries the normalized DAP source object at
//!   position 0 (`arguments[0].source` when it is an object, otherwise the
//!   whole first argument, `null` when absent) and the session id string from
//!   `arguments[0].sessionId` / `arguments[0].session` or the string at
//!   position 1 (`""` when neither is a string), exactly like the
//!   `SourceControl::Debug::route` arm.
//! - `localPty:attachToProcess`, `localPty:detachFromProcess` and
//!   `localPty:installAutoReply` carry the full positional argument vector
//!   verbatim because their handlers accept both the numeric/object and the
//!   object/positional shapes; the descriptors declare the leading optional
//!   JSON slots.
//! - `localPty:getCwd`, `localPty:getInitialCwd` and `localPty:clearBuffer`
//!   read the optional unsigned `terminal_id` at position 0 with the
//!   `ID_From_Args` default (`0` when absent or not representable as `u64`).
//! - `localPty:sendSignal` reads the optional unsigned `terminal_id` at
//!   position 0 (default `0`) and the `signal` at position 1: a string is
//!   carried verbatim, an unsigned number as its decimal text, and anything
//!   else (absent, `null`, negative or fractional number, other JSON kinds)
//!   becomes `""`, exactly like `Send_Signal`.
//! - `localPty:shutdownAll`, `localPty:setParentWindow`,
//!   `localPty:setNextCommandId`, `localPty:setUnicodeVersion`,
//!   `localPty:requestDetachInstance`, `localPty:acceptDetachInstanceReply` and
//!   `localPty:getWslPath` take no arguments and ignore extras.
//! - `localPty:refreshProperty` reads the optional unsigned `terminal_id` and
//!   `property_id` with the handler's `ArgU64` defaults (`0` when absent or not
//!   representable as `u64`).
//! - `localPty:getRevivedPtyNewId` reads the optional unsigned `old_id` at
//!   position 1 with the handler's `ArgU64` default (`0` when absent or not
//!   representable as `u64`); the ignored workspace id at position 0 stays a
//!   descriptor-only slot.
//! - `localPty:uninstallAllAutoReplies` takes no arguments and ignores extras.
//! - The wave-9 `localPty` relay rows decode with the terminal router's own
//!   coercers so the router receives the values it would have read from the
//!   original arguments:
//!   - `localPty:start` reads the optional unsigned `terminal_id` at position 0
//!     (`ArgU64` default `0`), as does `localPty:freePortKillProcess` for its
//!     `port`;
//!   - `localPty:setActive` reads `Option<i64>` from position 0 (`First |>
//!     Signed`; absent or non-integer -> `None`, which reports `{ id: null }`);
//!   - `localPty:setShellIntegrationActive` reads the signed `terminal_id` at
//!     position 0 (`Signed |> Default` -> `0`), and `localPty:setCwd` reads the
//!     signed `terminal_id` at position 0 (default `0`) plus the string `cwd`
//!     at position 1 (default `""`); the signed value is carried so the
//!     router's own `as u64` cast still happens there;
//!   - `localPty:setInteracted`, `localPty:shellExecutionStart` and
//!     `localPty:shellExecutionEnd` carry the raw first positional argument
//!     (`ArgVal(0)`; `Value::Null` when absent);
//!   - `localPty:updateProperty` reads the unsigned `terminal_id` and
//!     `property_id` at positions 0 and 1 (`ArgU64` default `0`) and the string
//!     `value` at position 2 (default `""`);
//!   - `localPty:reviveTerminalProcesses` carries the full positional argument
//!     vector verbatim because its handler accepts the snapshot array plus an
//!     optional locale and owns its shape validation.
//! - The wave-9 workspace rows decode with the workspace router's own coercers:
//!   - `workspaces:enterWorkspace` and `workspaces:deleteUntitledWorkspace`
//!     carry the raw first positional argument (`First |> Clone |> Default`;
//!     `Value::Null` when absent) because the router accepts a path string, a
//!     serialized URI object or `{ configPath }`;
//!   - `workspaces:addRecentlyOpened` carries the array elements of the first
//!     argument (`[]` when absent or not an array);
//!   - `workspaces:removeRecentlyOpened` carries the string at position 0
//!     (`ArgString` default `""`);
//!   - `workspaces:createUntitledWorkspace` and
//!     `workspaces:clearRecentlyOpened` take no arguments and ignore extras.
//! - `decorations:getMany` reads the string elements of the optional URI array
//!   at position 0 (absent, non-array and non-string elements are ignored like
//!   the handler); `decorations:set` reads the required string URI at position
//!   0 (missing or non-string -> `"decorations:set requires uri"`) and the
//!   optional decoration at position 1 (`Value::Null` when absent);
//!   `decorations:clear` reads the required string URI at position 0 (missing
//!   or non-string -> `"decorations:clear requires uri"`).
//! - `git:cancel`, `git:checkout`, `git:clone`, `git:exec`, `git:fetch`,
//!   `git:isAvailable`, `git:pull`, `git:push`, `git:revListCount` and
//!   `git:revParse` carry the full positional argument vector verbatim because
//!   each `SourceControl::Git::Handle::*` handler owns its positional/object
//!   shape and its own error strings (`git:fetch requires repoPath`, `git:exec
//!   requires non-empty Arguments`, ...); the descriptors declare the leading
//!   optional JSON slots and decoding never rejects an argument vector the
//!   router would accept.
//! - `tasks:executeTask`, `tasks:getTasks` and `tasks:getTaskExecution` carry
//!   the raw first positional argument (`Value::Null` when absent) exactly as
//!   `Track::Effect::CreateEffectForRequest::Task::RouteCommand` reads
//!   `Arguments.first().cloned().unwrap_or(Value::Null)`; trailing arguments
//!   are ignored by the router and are not carried.
//!
//! ## Limits
//!
//! - Only the 59 wires in this slice are mapped; any other wire returns
//!   `Ok(None)`.
//! - The decode rules above deliberately follow the existing handlers' coercers
//!   (`Texted`, `Numbered`, `ArgVal`, `Flagged`) rather than the stricter
//!   generic `Decode::Fn` validation, so the handler's own error strings and
//!   defaults are preserved exactly.

/// Decodes one of the remaining native wires into a typed `Command`.
///
/// # Errors
///
/// Returns the existing handler's own error string when a required string
/// argument is missing or not a string.
pub fn Decode(
	Wire:&str,

	Arguments:&[Value],
) -> Result<Option<Command::Enum>, String> {
	let Decoded = match Wire {
		Ipc::Commands_Execute => {
			Some(Command::Enum::CommandsExecute {
				command_id:RequiredText(
					Arguments,
					0,
					"commands:execute requires string command_id as first argument",
				)?,

				arguments:Rest(Arguments),
			})
		},

		Ipc::Commands_Execute_Command => {
			Some(Command::Enum::CommandsExecuteCommand {
				command_id:RequiredText(
					Arguments,
					0,
					"commands:execute requires string command_id as first argument",
				)?,

				arguments:Rest(Arguments),
			})
		},

		Ipc::Debug_As_Debug_Source_URI => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			let Source = Payload
				.get("source")
				.filter(|Inner| Inner.is_object())
				.cloned()
				.unwrap_or(Payload);

			let SessionID = Arguments
				.first()
				.and_then(|First| {
					First.get("sessionId").or_else(|| First.get("session"))
				})
				.and_then(Value::as_str)
				.map(str::to_string)
				.or_else(|| {
					Arguments.get(1).and_then(Value::as_str).map(str::to_string)
				})
				.unwrap_or_default();

			Some(Command::Enum::DebugAsDebugSourceUri {
				source:Source,

				session_id:SessionID,
			})
		},

		Ipc::Decorations_Clear => {
			Some(Command::Enum::DecorationsClear {
				uri:RequiredText(
					Arguments,
					0,
					"decorations:clear requires uri",
				)?,
			})
		},

		Ipc::Decorations_Get_Many => {
			Some(Command::Enum::DecorationsGetMany { uris:Uris(Arguments) })
		},

		Ipc::Decorations_Set => {
			Some(Command::Enum::DecorationsSet {
				uri:RequiredText(Arguments, 0, "decorations:set requires uri")?,

				decoration:Arguments.get(1).cloned().unwrap_or(Value::Null),
			})
		},

		Ipc::Git_Cancel => {
			Some(Command::Enum::GitCancel { arguments:Arguments.to_vec() })
		},

		Ipc::Git_Checkout => {
			Some(Command::Enum::GitCheckout { arguments:Arguments.to_vec() })
		},

		Ipc::Git_Clone => {
			Some(Command::Enum::GitClone { arguments:Arguments.to_vec() })
		},

		Ipc::Git_Exec => {
			Some(Command::Enum::GitExec { arguments:Arguments.to_vec() })
		},

		Ipc::Git_Fetch => {
			Some(Command::Enum::GitFetch { arguments:Arguments.to_vec() })
		},

		Ipc::Git_Is_Available => {
			Some(Command::Enum::GitIsAvailable { arguments:Arguments.to_vec() })
		},

		Ipc::Git_Pull => {
			Some(Command::Enum::GitPull { arguments:Arguments.to_vec() })
		},

		Ipc::Git_Push => {
			Some(Command::Enum::GitPush { arguments:Arguments.to_vec() })
		},

		Ipc::Git_Rev_List_Count => {
			Some(Command::Enum::GitRevListCount {
				arguments:Arguments.to_vec(),
			})
		},

		Ipc::Git_Rev_Parse => {
			Some(Command::Enum::GitRevParse { arguments:Arguments.to_vec() })
		},

		Ipc::Keybinding_Add => {
			Some(Command::Enum::KeybindingAdd {
				command_id:RequiredText(
					Arguments,
					0,
					"keybinding:add requires commandId",
				)?,

				keybinding:RequiredText(
					Arguments,
					1,
					"keybinding:add requires keybinding",
				)?,

				when:Arguments
					.get(2)
					.and_then(Value::as_str)
					.map(str::to_owned),
			})
		},

		Ipc::Keybinding_Evaluate_When => {
			Some(Command::Enum::KeybindingEvaluateWhen {
				clause:Arguments
					.first()
					.and_then(Value::as_str)
					.map(str::to_owned),

				context:Arguments
					.get(1)
					.filter(|Value| Value.is_object())
					.cloned(),
			})
		},

		Ipc::Keybinding_Get_All => Some(Command::Enum::KeybindingGetAll),

		Ipc::Keybinding_Lookup => {
			Some(Command::Enum::KeybindingLookup {
				command_id:RequiredText(
					Arguments,
					0,
					"keybinding:lookup requires commandId",
				)?,
			})
		},

		Ipc::Keybinding_Remove => {
			Some(Command::Enum::KeybindingRemove {
				command_id:RequiredText(
					Arguments,
					0,
					"keybinding:remove requires commandId",
				)?,
			})
		},

		Ipc::Keybinding_Resolve => {
			Some(Command::Enum::KeybindingResolve {
				key_expression:RequiredText(
					Arguments,
					0,
					"keybinding:resolve requires a key expression",
				)?,

				context:match Arguments.get(1) {
					Some(Value) if Value.is_object() => Value.clone(),

					_ => json!({}),
				},
			})
		},

		Ipc::Local_PTY_Attach_To_Process => {
			Some(Command::Enum::LocalPtyAttachToProcess {
				arguments:Arguments.to_vec(),
			})
		},

		Ipc::Local_PTY_Accept_Detach_Instance_Reply => {
			Some(Command::Enum::LocalPtyAcceptDetachInstanceReply)
		},

		Ipc::Local_PTY_Clear_Buffer => {
			Some(Command::Enum::LocalPtyClearBuffer {
				terminal_id:U64At(Arguments, 0),
			})
		},

		Ipc::Local_PTY_Detach_From_Process => {
			Some(Command::Enum::LocalPtyDetachFromProcess {
				arguments:Arguments.to_vec(),
			})
		},

		Ipc::Local_PTY_Free_Port_Kill_Process => {
			Some(Command::Enum::LocalPtyFreePortKillProcess {
				port:U64At(Arguments, 0),
			})
		},

		Ipc::Local_PTY_Get_Cwd => {
			Some(Command::Enum::LocalPtyGetCwd {
				terminal_id:U64At(Arguments, 0),
			})
		},

		Ipc::Local_PTY_Get_Initial_Cwd => {
			Some(Command::Enum::LocalPtyGetInitialCwd {
				terminal_id:U64At(Arguments, 0),
			})
		},

		Ipc::Local_PTY_Get_Revived_PTY_New_ID => {
			Some(Command::Enum::LocalPtyGetRevivedPtyNewId {
				old_id:U64At(Arguments, 1),
			})
		},

		Ipc::Local_PTY_Get_WSL_Path => Some(Command::Enum::LocalPtyGetWslPath),

		Ipc::Local_PTY_Install_Auto_Reply => {
			Some(Command::Enum::LocalPtyInstallAutoReply {
				arguments:Arguments.to_vec(),
			})
		},

		Ipc::Local_PTY_Refresh_Property => {
			Some(Command::Enum::LocalPtyRefreshProperty {
				terminal_id:U64At(Arguments, 0),

				property_id:U64At(Arguments, 1),
			})
		},

		Ipc::Local_PTY_Request_Detach_Instance => {
			Some(Command::Enum::LocalPtyRequestDetachInstance)
		},

		Ipc::Local_PTY_Revive_Terminal_Processes => {
			Some(Command::Enum::LocalPtyReviveTerminalProcesses {
				arguments:Arguments.to_vec(),
			})
		},

		Ipc::Local_PTY_Send_Signal => {
			Some(Command::Enum::LocalPtySendSignal {
				terminal_id:U64At(Arguments, 0),

				signal:SignalAt(Arguments, 1),
			})
		},

		Ipc::Local_PTY_Set_Active => {
			Some(Command::Enum::LocalPtySetActive {
				terminal_id:SignedAt(Arguments, 0),
			})
		},

		Ipc::Local_PTY_Set_Cwd => {
			Some(Command::Enum::LocalPtySetCwd {
				terminal_id:SignedOrZero(Arguments, 0),

				cwd:TextAt(Arguments, 1),
			})
		},

		Ipc::Local_PTY_Set_Interacted => {
			Some(Command::Enum::LocalPtySetInteracted {
				payload:FirstOrNull(Arguments),
			})
		},

		Ipc::Local_PTY_Set_Next_Command_ID => {
			Some(Command::Enum::LocalPtySetNextCommandId)
		},

		Ipc::Local_PTY_Set_Parent_Window => {
			Some(Command::Enum::LocalPtySetParentWindow)
		},

		Ipc::Local_PTY_Set_Shell_Integration_Active => {
			Some(Command::Enum::LocalPtySetShellIntegrationActive {
				terminal_id:SignedOrZero(Arguments, 0),
			})
		},

		Ipc::Local_PTY_Set_Unicode_Version => {
			Some(Command::Enum::LocalPtySetUnicodeVersion)
		},

		Ipc::Local_PTY_Shell_Execution_End => {
			Some(Command::Enum::LocalPtyShellExecutionEnd {
				payload:FirstOrNull(Arguments),
			})
		},

		Ipc::Local_PTY_Shell_Execution_Start => {
			Some(Command::Enum::LocalPtyShellExecutionStart {
				payload:FirstOrNull(Arguments),
			})
		},

		Ipc::Local_PTY_Shutdown_All => Some(Command::Enum::LocalPtyShutdownAll),

		Ipc::Local_PTY_Start => {
			Some(Command::Enum::LocalPtyStart {
				terminal_id:U64At(Arguments, 0),
			})
		},

		Ipc::Local_PTY_Uninstall_All_Auto_Replies => {
			Some(Command::Enum::LocalPtyUninstallAllAutoReplies)
		},

		Ipc::Local_PTY_Update_Property => {
			Some(Command::Enum::LocalPtyUpdateProperty {
				terminal_id:U64At(Arguments, 0),

				property_id:U64At(Arguments, 1),

				value:TextAt(Arguments, 2),
			})
		},

		Ipc::Tasks_Execute_Task => {
			Some(Command::Enum::TasksExecuteTask {
				task:Arguments.first().cloned().unwrap_or(Value::Null),
			})
		},

		Ipc::Tasks_Get_Task_Execution => {
			Some(Command::Enum::TasksGetTaskExecution {
				request:Arguments.first().cloned().unwrap_or(Value::Null),
			})
		},

		Ipc::Tasks_Get_Tasks => {
			Some(Command::Enum::TasksGetTasks {
				filter:Arguments.first().cloned().unwrap_or(Value::Null),
			})
		},

		Ipc::Themes_Set => {
			Some(Command::Enum::ThemesSet {
				theme_id:RequiredText(
					Arguments,
					0,
					"themes:set requires themeId as first argument",
				)?,
			})
		},

		Ipc::Workspaces_Add_Recently_Opened => {
			Some(Command::Enum::WorkspacesAddRecentlyOpened {
				entries:EntriesAt(Arguments),
			})
		},

		Ipc::Workspaces_Clear_Recently_Opened => {
			Some(Command::Enum::WorkspacesClearRecentlyOpened)
		},

		Ipc::Workspaces_Create_Untitled_Workspace => {
			Some(Command::Enum::WorkspacesCreateUntitledWorkspace)
		},

		Ipc::Workspaces_Delete_Untitled_Workspace => {
			Some(Command::Enum::WorkspacesDeleteUntitledWorkspace {
				target:FirstOrNull(Arguments),
			})
		},

		Ipc::Workspaces_Enter_Workspace => {
			Some(Command::Enum::WorkspacesEnterWorkspace {
				target:FirstOrNull(Arguments),
			})
		},

		Ipc::Workspaces_Remove_Recently_Opened => {
			Some(Command::Enum::WorkspacesRemoveRecentlyOpened {
				uri:TextAt(Arguments, 0),
			})
		},

		_ => None,
	};

	Ok(Decoded)
}

/// The required string at `Index`, or `Error` when absent or not a string.
fn RequiredText(
	Arguments:&[Value],

	Index:usize,

	Error:&str,
) -> Result<String, String> {
	Arguments
		.get(Index)
		.and_then(Value::as_str)
		.map(str::to_owned)
		.ok_or_else(|| Error.to_string())
}

/// Every positional argument after the leading command id, verbatim.
fn Rest(Arguments:&[Value]) -> Vec<Value> {
	Arguments.iter().skip(1).cloned().collect()
}

/// The unsigned integer at `Index`, or `0` when absent or not a `u64`.
fn U64At(Arguments:&[Value], Index:usize) -> u64 {
	Arguments.get(Index).and_then(Value::as_u64).unwrap_or(0)
}

/// The signed integer at `Index`, or `None` when absent or not an `i64`.
fn SignedAt(Arguments:&[Value], Index:usize) -> Option<i64> {
	Arguments.get(Index).and_then(Value::as_i64)
}

/// The signed integer at `Index`, or `0` when absent or not an `i64`,
/// matching `Signed |> Default`.
fn SignedOrZero(Arguments:&[Value], Index:usize) -> i64 {
	SignedAt(Arguments, Index).unwrap_or_default()
}

/// The string at `Index`, or the empty string when absent or not a string,
/// matching `Texted |> Default`.
fn TextAt(Arguments:&[Value], Index:usize) -> String {
	Arguments.get(Index).and_then(Value::as_str).unwrap_or_default().to_owned()
}

/// The first positional argument, or `Value::Null` when absent, matching
/// `ArgVal(0)` and `First |> Clone |> Default`.
fn FirstOrNull(Arguments:&[Value]) -> Value {
	Arguments.first().cloned().unwrap_or(Value::Null)
}

/// The elements of the array at position 0, or an empty vector when absent or
/// not an array, matching `First |> Listed |> Default`.
fn EntriesAt(Arguments:&[Value]) -> Vec<Value> {
	Arguments.first().and_then(Value::as_array).cloned().unwrap_or_default()
}

/// The signal text at `Index`: a string verbatim, an unsigned number as its
/// decimal text, anything else empty, matching `Send_Signal`.
fn SignalAt(Arguments:&[Value], Index:usize) -> String {
	match Arguments.get(Index) {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Number(Number)) => {
			Number.as_u64().map(|Each| Each.to_string()).unwrap_or_default()
		},

		_ => String::new(),
	}
}

/// The string elements of the URI array at position 0; anything else is empty.
fn Uris(Arguments:&[Value]) -> Vec<String> {
	Arguments
		.first()
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(str::to_owned))
				.collect()
		})
		.unwrap_or_default()
}

use serde_json::{Value, json};
use Store::Foundation::Vocabulary::IPC as Ipc;

use super::Command;
