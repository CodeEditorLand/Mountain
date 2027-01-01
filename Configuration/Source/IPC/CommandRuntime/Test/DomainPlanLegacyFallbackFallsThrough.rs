//! # LibraryMountain::IPC::CommandRuntime::Test::DomainPlanLegacyFallbackFallsThrough: removing a capability selects the legacy path

#[test]
fn Fn() {
	super::Support::Run(async {
		use Reactor::Capability::{Capability, Plan, Route};
		use serde_json::{Value, json};
		use Store::Foundation::Vocabulary::IPC as Wire;

		use super::super::{Dispatch, Plan as CommandPlan};
		use crate::IPC::CommandDescriptor::{All::Domain as All, Context};

		let FullPlan = CommandPlan::Current::Fn::<Slice::Domain>();

		// Valid leading arguments for every runtime-dependent row; the
		// detached entry does not need them to succeed because the context
		// gate returns `None` before decoding.
		let Arguments = |WireName: &str| -> Vec<Value> {
			match WireName {
				Wire::Environment_Get => vec![json!("PATH")],

				Wire::Configuration_Update
				| Wire::Configuration_Update_Value
				| Wire::Storage_Set => vec![json!("key"), json!(1)],

				Wire::Storage_Get
				| Wire::Storage_Delete
				| Wire::Configuration_Get
				| Wire::Configuration_Get_Value
				| Wire::Configuration_Lookup
				| Wire::Configuration_Inspect
				| Wire::Storage_Get_Items
				| Wire::Storage_Update_Items
				| Wire::Storage_Is_Used
				| Wire::Search_Cancel => vec![json!("key")],

				Wire::Search_Find_Files
				| Wire::Search_File_Search
				| Wire::Search_Search_File => vec![json!("**/*")],

				Wire::Search_Find_In_Files
				| Wire::Search_Text_Search
				| Wire::Search_Search_Text => vec![json!("needle")],

				Wire::Workspaces_Add_Folder
				| Wire::Workspaces_Add_Work_Space_Folders => {
					vec![json!("file:///tmp/land-folder"), json!("land")]
				},

				Wire::Workspaces_Remove_Folder
				| Wire::Workspaces_Remove_Work_Space_Folders => {
					vec![json!("file:///tmp/land-folder")]
				},

				Wire::Terminal_Send_Text
				| Wire::Local_PTY_Input
				| Wire::Local_PTY_Process_Binary
				| Wire::Local_PTY_Write => vec![json!(1), json!("text")],

				Wire::Terminal_Dispose
				| Wire::Local_PTY_Dispose
				| Wire::Local_PTY_Shutdown => vec![json!(1)],

				_ => Vec::new(),
			}
		};

		let Count = All::Fn().len();

		assert_eq!(Count, 158);

		for Descriptor in All::Fn() {
			let mut Available = CommandPlan::Available::Fn::<Slice::Domain>();

			assert!(Available.remove(Descriptor.capability));

			let Plan = Plan::assemble(
				&CommandPlan::Requirements::Fn::<Slice::Domain>(),
				&Available,
			);

			assert_eq!(
				Plan.resolve(Descriptor.capability),
				Some(Route::Legacy)
			);

			let Coverage = Plan.coverage();

			assert_eq!(Coverage.total.Value(), Count as u64);

			assert_eq!(Coverage.available.Value(), (Count - 1) as u64);

			assert_eq!(Coverage.missing.Value(), 1);

			assert_eq!(Coverage.fallback.Value(), 1);

			assert_eq!(Coverage.legacy.Value(), 1);

			assert_eq!(Coverage.degraded.Value(), 0);

			assert_eq!(Coverage.unavailable.Value(), 0);

			assert_eq!(
				Coverage.missing_capabilities,
				vec![Descriptor.capability]
			);

			let WireName = Descriptor.wire;

			// Legacy fallback returns `None` before decoding, even for empty
			// arguments, so the native handler cannot run and the existing
			// dispatcher receives the wire unchanged.
			assert_eq!(
				Dispatch::TryWithPlan::Fn::<Slice::Domain>(
					WireName,
					&[],
					&Plan
				)
				.await,
				None,
				"{WireName} must fall through to the legacy dispatcher"
			);

			assert_eq!(
				Dispatch::TryWithPlan::Fn::<Slice::Domain>(
					WireName,
					&Arguments(WireName),
					&Plan
				)
				.await,
				None,
				"{WireName} must fall through with valid arguments"
			);

			for Other in All::Fn() {
				let Expected = if Other.capability == Descriptor.capability {
					Some(Route::Legacy)
				} else {
					Some(Route::Native)
				};

				assert_eq!(
					Plan.resolve(Other.capability),
					Expected,
					"{} route under plan missing {}",
					Other.wire,
					Descriptor.capability.as_str()
				);
			}

			// The full plan still routes this wire natively. Detached rows
			// answer under the detached context; rows whose descriptor needs a
			// runtime or an application handle return `None` from the detached
			// entry so the caller keeps the legacy dispatcher, and their native
			// path is reached only through `Dispatch::TryWithContext` with an
			// `ExecutionContext::Struct::Create` context.
			let Detached = Dispatch::TryWithPlan::Fn::<Slice::Domain>(
				WireName,
				&Arguments(WireName),
				FullPlan,
			)
			.await;

			match Descriptor.context {
				Context::CommandDescriptorContext::Detached => {
					assert!(
						Detached.is_some(),
						"{WireName} must be handled by the full detached plan"
					);
				},

				Context::CommandDescriptorContext::Runtime
				| Context::CommandDescriptorContext::RuntimeAndHandle => {
					assert_eq!(
						Detached, None,
						"{WireName} needs a runtime context and must return None when detached"
					);
				},

				Context::CommandDescriptorContext::ApplicationHandle => {
					assert_eq!(
						Detached, None,
						"{WireName} needs an application handle context and must return None when detached"
					);
				},
			}
		}

		let mut WithoutStorageClose =
			CommandPlan::Available::Fn::<Slice::Domain>();

		assert!(WithoutStorageClose.remove(Capability::new("storage.close")));

		assert_eq!(
			Dispatch::TryWithPlan::Fn::<Slice::Domain>(
				Wire::Storage_Close,
				&[],
				&Plan::assemble(
					&CommandPlan::Requirements::Fn::<Slice::Domain>(),
					&WithoutStorageClose,
				)
			)
			.await,
			None
		);

		assert_eq!(
			Dispatch::TryWithPlan::Fn::<Slice::Domain>(
				Wire::Storage_Close,
				&[],
				FullPlan
			)
			.await,
			Some(Ok(Value::Null))
		);

		// The default entry point still uses the assembled current plan.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::Domain>(Wire::Storage_Close, &[]).await,
			Some(Ok(Value::Null))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;
