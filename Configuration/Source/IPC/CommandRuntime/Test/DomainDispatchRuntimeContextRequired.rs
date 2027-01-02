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
				Wire::IPC::Configuration::Get::Const
				| Wire::IPC::Configuration::Get_Value::Const
				| Wire::IPC::Configuration::Lookup::Const
				| Wire::IPC::Configuration::Inspect::Const
				| Wire::IPC::Storage::Get::Const
				| Wire::IPC::Storage::Delete::Const
				| Wire::IPC::Storage::Get_Items::Const
				| Wire::IPC::Storage::Update_Items::Const
				| Wire::IPC::Storage::Is_Used::Const
				| Wire::IPC::Search::Cancel::Const => vec![json!("key")],

				Wire::IPC::Configuration::Update::Const
				| Wire::IPC::Configuration::Update_Value::Const
				| Wire::IPC::Storage::Set::Const => vec![json!("key"), json!(1)],

				Wire::IPC::Search::Find_Files::Const
				| Wire::IPC::Search::File_Search::Const
				| Wire::IPC::Search::Search_File::Const => vec![json!("**/*.rs")],

				Wire::IPC::Search::Find_In_Files::Const
				| Wire::IPC::Search::Text_Search::Const
				| Wire::IPC::Search::Search_Text::Const => vec![json!("needle")],

				Wire::IPC::Workspaces::Add_Folder::Const
				| Wire::IPC::Workspaces::Add_Work_Space_Folders::Const => {
					vec![json!("file:///tmp/land"), json!("land")]
				},

				Wire::IPC::Workspaces::Remove_Folder::Const
				| Wire::IPC::Workspaces::Remove_Work_Space_Folders::Const => {
					vec![json!("file:///tmp/land")]
				},

				Wire::IPC::Terminal::Send_Text::Const
				| Wire::IPC::Local_PTY::Input::Const
				| Wire::IPC::Local_PTY::Process_Binary::Const
				| Wire::IPC::Local_PTY::Write::Const => vec![json!(1), json!("text")],

				Wire::IPC::Terminal::Dispose::Const
				| Wire::IPC::Local_PTY::Dispose::Const
				| Wire::IPC::Local_PTY::Shutdown::Const => vec![json!(1)],

				Wire::IPC::Working_Copy::Is_Dirty::Const | Wire::IPC::Working_Copy::Set_Dirty::Const => {
					vec![json!("file:///tmp/land/a.rs")]
				},

				Wire::IPC::Commands::Execute::Const | Wire::IPC::Commands::Execute_Command::Const => {
					vec![json!("workbench.action.reloadWindow")]
				},

				Wire::IPC::Themes::Set::Const => vec![json!("Default Dark Modern")],

				Wire::IPC::Keybinding::Add::Const => {
					vec![json!("land.test"), json!("ctrl+k")]
				},

				Wire::IPC::Keybinding::Remove::Const | Wire::IPC::Keybinding::Lookup::Const => {
					vec![json!("land.test")]
				},

				Wire::IPC::Keybinding::Resolve::Const => vec![json!("ctrl+k")],

				Wire::IPC::Decorations::Clear::Const => vec![json!("file:///tmp/land/a.rs")],

				Wire::IPC::Decorations::Get_Many::Const => {
					vec![json!(["file:///tmp/land/a.rs"])]
				},

				Wire::IPC::Decorations::Set::Const => {
					vec![json!("file:///tmp/land/a.rs"), json!({ "badge":"x" })]
				},

				Wire::IPC::Local_PTY::Attach_To_Process::Const
				| Wire::IPC::Local_PTY::Detach_From_Process::Const => vec![json!(1)],

				Wire::IPC::Local_PTY::Get_Revived_PTY_New_ID::Const => {
					vec![json!("workspace"), json!(1)]
				},

				Wire::IPC::Local_PTY::Install_Auto_Reply::Const => {
					vec![json!({ "match":"x", "answer":"y" })]
				},

				Wire::IPC::Local_PTY::Refresh_Property::Const => vec![json!(1), json!(0)],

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