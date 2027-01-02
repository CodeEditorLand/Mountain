//! # LibraryMountain::IPC::CommandRuntime::Test::FilePlanLegacyFallbackFallsThrough: removing a capability automatically selects the legacy path

#[test]
fn Fn() {
	super::Support::Run(async {
		use Reactor::Capability::Capability::Capability;
		use Reactor::Capability::Plan::Plan;
		use Reactor::Capability::Route::Route;

		use serde_json::{Value, json};

		use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative::Fn as FileReadNative;

		use super::super::{Dispatch, Plan as CommandPlan};

use crate::IPC::CommandDescriptor::All::File as All;

		use super::Support;

		let Dir = Support::Fn("plan-legacy");

		let File = Dir.join("payload.txt");

		std::fs::write(&File, "capability-fallback-payload").unwrap();

		let Arguments = vec![json!(File.to_string_lossy().into_owned())];

		let FullPlan = CommandPlan::Current::Fn::<Slice::File>();

		// With every capability present the fast path is native and matches the
		// existing handler byte for byte.
		let Native = Dispatch::TryWithPlan::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
			&Arguments,
			FullPlan,
		)
		.await
		.expect("native route handled");

		let Legacy = FileReadNative(Arguments.clone())
			.await
			.expect("legacy handler succeeded");

		assert_eq!(Native.unwrap(), Legacy);

		// Remove each capability in turn: its wire falls through to legacy
		// while the other five wires stay native.
		for Descriptor in All::Fn() {
			let mut Available = CommandPlan::Available::Fn::<Slice::File>();

			assert!(Available.remove(Descriptor.capability));

			let Plan = Plan::assemble(
				&CommandPlan::Requirements::Fn::<Slice::File>(),
				&Available,
			);

			assert_eq!(
				Plan.resolve(Descriptor.capability),
				Some(Route::Legacy)
			);

			let Coverage = Plan.coverage();

			assert_eq!(
				Coverage.available.Value(),
				(All::Fn().len() - 1) as u64
			);

			assert_eq!(Coverage.missing.Value(), 1);

			assert_eq!(Coverage.fallback.Value(), 1);

			assert_eq!(Coverage.legacy.Value(), 1);

			assert_eq!(Coverage.degraded.Value(), 0);

			assert_eq!(Coverage.unavailable.Value(), 0);

			assert_eq!(
				Coverage.missing_capabilities,
				vec![Descriptor.capability]
			);

			// Legacy fallback returns `None` before decoding, even for empty
			// arguments, so the native handler cannot run and the existing
			// dispatcher receives the wire unchanged.
			assert_eq!(
				Dispatch::TryWithPlan::Fn::<Slice::File>(
					Descriptor.wire,
					&[],
					&Plan
				)
				.await,
				None,
				"{} must fall through to the legacy dispatcher",
				Descriptor.wire
			);

			assert_eq!(
				Dispatch::TryWithPlan::Fn::<Slice::File>(
					Descriptor.wire,
					&Arguments,
					&Plan
				)
				.await,
				None,
				"{} must fall through with valid arguments",
				Descriptor.wire
			);

			for Other in All::Fn() {
				let Expected = if Other.capability == Descriptor.capability {
					Some(Route::Legacy)
				} else {
					Some(Route::Native)
				};

				assert_eq!(Plan.resolve(Other.capability), Expected);
			}
		}

		// The adjusted readFile plan falls through while the full plan still
		// answers with the same result the legacy handler returns.
		let mut WithoutRead = CommandPlan::Available::Fn::<Slice::File>();

		assert!(WithoutRead.remove(Capability::new("file.read")));

		assert_eq!(
			Dispatch::TryWithPlan::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
				&Arguments,
				&Plan::assemble(
					&CommandPlan::Requirements::Fn::<Slice::File>(),
					&WithoutRead
				),
			)
			.await,
			None
		);

		let StillNative: Option<Result<Value, String>> =
			Dispatch::TryWithPlan::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
				&Arguments,
				FullPlan,
			)
			.await;

		assert_eq!(StillNative.unwrap().unwrap(), Legacy);

		// The default entry point still uses the assembled current plan.
		assert_eq!(
			Dispatch::Try::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Read_File::Const,
				&Arguments,
			)
			.await
			.unwrap()
			.unwrap(),
			Legacy
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}

use crate::IPC::CommandRuntime::Slice;