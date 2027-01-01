//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDispatchRuntimeContextRequired: runtime-dependent rows stay on the legacy dispatcher when detached

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};
		use Store::Foundation::Vocabulary::IPC as Wire;

		use super::super::{
			Decode,
			Dispatch,
			ExecutionContext,
			Plan as CommandPlan,
			Runtime,
		};
		use crate::IPC::CommandDescriptor::{
			All::Domain as All,
			Context as Need,
		};

		let Detached = ExecutionContext::Struct::Detached();

		// Detached satisfies only rows that declare no runtime need.
		assert!(Detached.Satisfies(Need::CommandDescriptorContext::Detached));

		assert!(!Detached.Satisfies(Need::CommandDescriptorContext::Runtime));

		assert!(
			!Detached
				.Satisfies(Need::CommandDescriptorContext::ApplicationHandle)
		);

		assert!(
			!Detached
				.Satisfies(Need::CommandDescriptorContext::RuntimeAndHandle)
		);

		assert!(Detached.RunTime().is_none());

		assert!(Detached.ApplicationHandle().is_none());

		let FullPlan = CommandPlan::Current::Fn::<Slice::Domain>();

		// Valid leading arguments for every runtime-dependent row.
		let Arguments = |WireName: &str| -> Vec<Value> {
			match WireName {
				Wire::Configuration_Get
				| Wire::Configuration_Get_Value
				| Wire::Configuration_Lookup
				| Wire::Configuration_Inspect
				| Wire::Storage_Get
				| Wire::Storage_Delete
				| Wire::Storage_Get_Items
				| Wire::Storage_Update_Items
				| Wire::Storage_Is_Used
				| Wire::Search_Cancel => vec![json!("key")],

				Wire::Configuration_Update
				| Wire::Configuration_Update_Value
				| Wire::Storage_Set => vec![json!("key"), json!(1)],

				Wire::Search_Find_Files
				| Wire::Search_File_Search
				| Wire::Search_Search_File => vec![json!("**/*.rs")],

				Wire::Search_Find_In_Files
				| Wire::Search_Text_Search
				| Wire::Search_Search_Text => vec![json!("needle")],

				Wire::Workspaces_Add_Folder
				| Wire::Workspaces_Add_Work_Space_Folders => {
					vec![json!("file:///tmp/land"), json!("land")]
				},

				Wire::Workspaces_Remove_Folder
				| Wire::Workspaces_Remove_Work_Space_Folders => {
					vec![json!("file:///tmp/land")]
				},

				Wire::Terminal_Send_Text
				| Wire::Local_PTY_Input
				| Wire::Local_PTY_Process_Binary
				| Wire::Local_PTY_Write => vec![json!(1), json!("text")],

				Wire::Terminal_Dispose
				| Wire::Local_PTY_Dispose
				| Wire::Local_PTY_Shutdown => vec![json!(1)],

				Wire::Working_Copy_Is_Dirty | Wire::Working_Copy_Set_Dirty => {
					vec![json!("file:///tmp/land/a.rs")]
				},

				Wire::Commands_Execute | Wire::Commands_Execute_Command => {
					vec![json!("workbench.action.reloadWindow")]
				},

				Wire::Themes_Set => vec![json!("Default Dark Modern")],

				Wire::Keybinding_Add => {
					vec![json!("land.test"), json!("ctrl+k")]
				},

				Wire::Keybinding_Remove | Wire::Keybinding_Lookup => {
					vec![json!("land.test")]
				},

				Wire::Keybinding_Resolve => vec![json!("ctrl+k")],

				Wire::Decorations_Clear => vec![json!("file:///tmp/land/a.rs")],

				Wire::Decorations_Get_Many => {
					vec![json!(["file:///tmp/land/a.rs"])]
				},

				Wire::Decorations_Set => {
					vec![json!("file:///tmp/land/a.rs"), json!({ "badge":"x" })]
				},

				Wire::Local_PTY_Attach_To_Process
				| Wire::Local_PTY_Detach_From_Process => vec![json!(1)],

				Wire::Local_PTY_Get_Revived_PTY_New_ID => {
					vec![json!("workspace"), json!(1)]
				},

				Wire::Local_PTY_Install_Auto_Reply => {
					vec![json!({ "match":"x", "answer":"y" })]
				},

				Wire::Local_PTY_Refresh_Property => vec![json!(1), json!(0)],

				_ => Vec::new(),
			}
		};

		let mut RuntimeRows = 0usize;

		let mut HandleRows = 0usize;

		let mut ApplicationHandleRows = 0usize;

		for Descriptor in All::Fn() {
			if Descriptor.context == Need::CommandDescriptorContext::Detached {
				continue;
			}

			match Descriptor.context {
				Need::CommandDescriptorContext::ApplicationHandle => {
					ApplicationHandleRows += 1
				},

				Need::CommandDescriptorContext::RuntimeAndHandle => {
					RuntimeRows += 1;

					HandleRows += 1;
				},

				Need::CommandDescriptorContext::Runtime => RuntimeRows += 1,

				Need::CommandDescriptorContext::Detached => {},
			}

			let WireName = Descriptor.wire;

			let Valid = Arguments(WireName);

			// The detached fast path returns `None` (fall through to the
			// existing dispatcher) even for valid arguments, so a
			// runtime-dependent row can never run without its runtime.
			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(WireName, &Valid).await,
				None,
				"{WireName} must fall through from Dispatch::Try"
			);

			assert_eq!(
				Dispatch::TryWithPlan::Fn::<Slice::Domain>(
					WireName, &Valid, FullPlan
				)
				.await,
				None,
				"{WireName} must fall through from Dispatch::TryWithPlan"
			);

			assert_eq!(
				Dispatch::TryWithContext::Fn::<Slice::Domain>(
					WireName, &Valid, FullPlan, &Detached
				)
				.await,
				None,
				"{WireName} must fall through from detached TryWithContext"
			);

			// The context gate runs before decode: even empty or malformed
			// arguments return `None` instead of a decode error while the
			// context cannot satisfy the row.
			assert_eq!(
				Dispatch::TryWithContext::Fn::<Slice::Domain>(
					WireName,
					&[],
					FullPlan,
					&Detached
				)
				.await,
				None,
				"{WireName} must gate on context before decoding"
			);

			// Calling the executor directly with a detached context is
			// answered with the documented missing-context error naming the
			// wire, never a panic.
			let Command =
				match Decode::Fn::Fn::<Slice::Domain>(WireName, &Valid)
					.expect("valid arguments decode")
				{
					Some(Command) => Command,

					None => {
						super::super::Decode::Remaining::Decode(
							WireName, &Valid,
						)
						.expect("valid remaining arguments decode")
						.expect(
							"remaining runtime row is in the descriptor table",
						)
					},
				};

			assert_eq!(
				Runtime::Execute::Fn(Command, Detached.clone()).await,
				(match Descriptor.context {
					Need::CommandDescriptorContext::ApplicationHandle => {
						Err(format!(
							"{}: requires an application handle context",
							WireName
						))
					},

					Need::CommandDescriptorContext::Runtime
					| Need::CommandDescriptorContext::RuntimeAndHandle => {
						Err(format!(
							"{}: requires an application runtime context",
							WireName
						))
					},

					Need::CommandDescriptorContext::Detached => unreachable!(),
				}),
				"{WireName} executed detached reports the missing handle"
			);
		}

		// 111 rows need the runtime: 77 need only the runtime (the original 46
		// plus 13 native commands/debug/SCM/theme/working-copy rows, the two
		// execute rows, themes:set, six keybinding rows, two localPty handlers
		// and three cache-only decoration rows, plus the four wave-8 literal
		// localPty rows getCwd/getInitialCwd/sendSignal/shutdownAll) and 34
		// call a router function whose signature also needs an application
		// handle (configuration:inspect, storage:optimize,
		// workspaces:getWorkspaceIdentifier, workspaces:getDirtyWorkspaces,
		// localPty:getRevivedPtyNewId, localPty:installAutoReply,
		// localPty:refreshProperty, localPty:uninstallAllAutoReplies and the
		// ten git:* rows that call Git::Router::route, plus the ten wave-9
		// localPty relay rows that call TerminalRouter::route and the six
		// workspace lifecycle/recently-opened rows that call
		// WorkSpacesRouter::route).
		// 13 rows need only an application handle (six output, four
		// notification, two progress and window:setTitle). The other 34 rows
		// are detached: the original eight runtime-free rows, 18 process,
		// window and localPty rows, and eight wave-8 runtime-free rows
		// (debug:asDebugSourceUri, localPty:acceptDetachInstanceReply,
		// :clearBuffer, :getWslPath, :requestDetachInstance,
		// :setNextCommandId, :setParentWindow and :setUnicodeVersion).
		assert_eq!(RuntimeRows, 111);

		assert_eq!(HandleRows, 34);

		assert_eq!(ApplicationHandleRows, 13);

		assert_eq!(All::Fn().len(), RuntimeRows + ApplicationHandleRows + 34);

		// Contexts carrying a runtime and an application handle are built by
		// `ExecutionContext::Struct::Create(runtime, application_handle)` in
		// production. Tests cannot construct a Tauri `AppHandle`, so native
		// handler parity for these rows is verified by construction in
		// `Runtime::Execute` (each arm calls the existing handler or router
		// with the reconstructed positional arguments) and by the descriptor
		// and decode coverage tests; the detached behaviour above is the
		// runtime-free contract.
	});
}

use crate::IPC::CommandRuntime::Slice;
