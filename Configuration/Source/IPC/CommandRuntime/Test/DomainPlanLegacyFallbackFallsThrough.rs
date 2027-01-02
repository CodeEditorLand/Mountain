//! # LibraryMountain::IPC::CommandRuntime::Test::DomainPlanLegacyFallbackFallsThrough: removing a capability selects the legacy path

#[test]
fn Fn() {
	super::Support::Run(async {
		use Reactor::Capability::Capability::Capability;
		use Reactor::Capability::Plan::Plan;
		use Reactor::Capability::Route::Route;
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
				Wire::Environment::Get::Const => vec![json!("PATH")],

				Wire::Configuration::Update::Const
				| Wire::Configuration::Update_Value::Const
				| Wire::Storage::Set::Const => vec![json!("key"), json!(1)],

				Wire::Storage::Get::Const
				| Wire::Storage::Delete::Const
				| Wire::Configuration::Get::Const
				| Wire::Configuration::Get_Value::Const
				| Wire::Configuration::Lookup::Const
				| Wire::Configuration::Inspect::Const
				| Wire::Storage::Get_Items::Const
				| Wire::Storage::Update_Items::Const
				| Wire::Storage::Is_Used::Const
				| Wire::Search::Cancel::Const => vec![json!("key")],

				Wire::Search::Find_Files::Const
				| Wire::Search::File_Search::Const
				| Wire::Search::Search_File::Const => vec![json!("**/*")],

				Wire::Search::Find_In_Files::Const
				| Wire::Search::Text_Search::Const
				| Wire::Search::Search_Text::Const => vec![json!("needle")],

				Wire::Workspaces::Add_Folder::Const
				| Wire::Workspaces::Add_Work_Space_Folders::Const => {
					vec![json!("file:///tmp/land-folder"), json!("land")]
				},

				Wire::Workspaces::Remove_Folder::Const
				| Wire::Workspaces::Remove_Work_Space_Folders::Const => {
					vec![json!("file:///tmp/land-folder")]
				},

				Wire::Terminal::Send_Text::Const
				| Wire::Local_PTY::Input::Const
				| Wire::Local_PTY::Process_Binary::Const
				| Wire::Local_PTY::Write::Const => vec![json!(1), json!("text")],

				Wire::Terminal::Dispose::Const
				| Wire::Local_PTY::Dispose::Const
				| Wire::Local_PTY::Shutdown::Const => vec![json!(1)],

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
				Wire::Storage::Close::Const,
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
				Wire::Storage::Close::Const,
				&[],
				FullPlan
			)
			.await,
			Some(Ok(Value::Null))
		);

		// The default entry point still uses the assembled current plan.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::Storage::Close::Const,
				&[]
			)
			.await,
			Some(Ok(Value::Null))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;