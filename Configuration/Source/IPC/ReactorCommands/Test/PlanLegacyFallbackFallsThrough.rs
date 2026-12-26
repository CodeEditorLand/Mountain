//! # LibraryMountain::IPC::ReactorCommands::Test::PlanLegacyFallbackFallsThrough: removing a capability automatically selects the legacy path

#[test]
fn Fn() {

	super::Support::Run(async {
		use Reactor::Capability::{Capability, Plan, Route};

		use serde_json::{Value, json};

		use crate::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileReadNative::Fn as FileReadNative;

		use super::super::{Descriptor::All, Dispatch, Plan as CommandPlan};

		use super::Support;

		let Dir = Support::Fn("plan-legacy");

		let File = Dir.join("payload.txt");

		let Payload = "capability-fallback-payload";

		std::fs::write(&File, Payload).unwrap();

		let PathText = File.to_string_lossy().into_owned();

		let Arguments = vec![json!(PathText)];

		let FullPlan = CommandPlan::Current::Fn();

		// With every capability present the fast path is native and matches the
		// existing handler byte for byte.
		let Native = Dispatch::TryWithPlan::Fn(
			Store::Foundation::Vocabulary::IPC::File_Read_File,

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
			let mut Available = CommandPlan::Available::Fn();

			assert!(Available.remove(Descriptor.capability));

			let Plan =
				Plan::assemble(&CommandPlan::Requirements::Fn(), &Available);

			assert_eq!(
				Plan.resolve(Descriptor.capability),

				Some(Route::Legacy)
			);

			let Coverage = Plan.coverage();

			assert_eq!(Coverage.available, All::Fn().len() - 1);

			assert_eq!(Coverage.missing, 1);

			assert_eq!(Coverage.fallback, 1);

			assert_eq!(Coverage.legacy, 1);

			assert_eq!(Coverage.degraded, 0);

			assert_eq!(Coverage.unavailable, 0);

			assert_eq!(
				Coverage.missing_capabilities,

				vec![Descriptor.capability]
			);

			// Legacy fallback returns `None` before decoding, even for empty
			// arguments, so the native handler cannot run and the existing
			// dispatcher receives the wire unchanged.
			assert_eq!(
				Dispatch::TryWithPlan::Fn(Descriptor.wire, &[], &Plan).await,

				None,

				"{} must fall through to the legacy dispatcher",

				Descriptor.wire
			);

			assert_eq!(
				Dispatch::TryWithPlan::Fn(Descriptor.wire, &Arguments, &Plan)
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
		let mut WithoutRead = CommandPlan::Available::Fn();

		assert!(WithoutRead.remove(Capability::new("file.read")));

		let Adjusted =
			Plan::assemble(&CommandPlan::Requirements::Fn(), &WithoutRead);

		assert_eq!(
			Dispatch::TryWithPlan::Fn(
				Store::Foundation::Vocabulary::IPC::File_Read_File,

				&Arguments,

				&Adjusted,
			)
			.await,

			None
		);

		let StillNative:Option<Result<Value, String>> =
			Dispatch::TryWithPlan::Fn(
				Store::Foundation::Vocabulary::IPC::File_Read_File,

				&Arguments,

				FullPlan,
			)
			.await;

		assert_eq!(StillNative.unwrap().unwrap(), Legacy);

		// The default entry point still uses the assembled current plan.
		assert_eq!(
			Dispatch::Try::Fn(
				Store::Foundation::Vocabulary::IPC::File_Read_File,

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
