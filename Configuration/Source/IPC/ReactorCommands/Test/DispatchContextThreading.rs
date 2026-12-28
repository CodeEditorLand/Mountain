//! # LibraryMountain::IPC::ReactorCommands::Test::DispatchContextThreading: TryWithContext matches Try and keeps legacy fallback

#[test]
fn Fn() {

	super::Support::Run(async {
		use Reactor::Capability::{Capability, Plan, Route};

		use serde_json::{Value, json};

		use super::{
			super::{
				Dispatch,
				ExecutionContext::Struct as ExecutionContext,
				Plan as CommandPlan,
			},
			Support,
		};

		let Detached = ExecutionContext::Detached();

		assert!(Detached.RunTime().is_none());

		assert!(Detached.ApplicationHandle().is_none());

		let Dir = Support::Fn("context-threading");

		let Target = Dir.join("made-by-context");

		let Arguments = vec![json!(Target.to_string_lossy().into_owned())];

		// Detached TryWithContext dispatches the same way as context-free Try.
		let ViaContext = Dispatch::TryWithContext::Fn(
			Store::Foundation::Vocabulary::IPC::File_Mkdir,

			&Arguments,

			CommandPlan::Current::Fn(),

			&Detached,
		)
		.await;

		assert_eq!(ViaContext, Some(Ok(Value::Null)));

		assert!(Target.is_dir());

		// Removing the capability still falls through to legacy (`None`) for a
		// mutating wire, before any decode or filesystem work.
		let DeleteWire = Store::Foundation::Vocabulary::IPC::File_Delete;

		let DeleteCapability = Capability::new("file.delete");

		let mut Available = CommandPlan::Available::Fn();

		assert!(Available.remove(DeleteCapability));

		let WithoutDelete =
			Plan::assemble(&CommandPlan::Requirements::Fn(), &Available);

		assert_eq!(
			WithoutDelete.resolve(DeleteCapability),

			Some(Route::Legacy)
		);

		let Victim = Dir.join("must-not-be-deleted.txt");

		std::fs::write(&Victim, b"keep").unwrap();

		assert_eq!(
			Dispatch::TryWithContext::Fn(
				DeleteWire,

				&vec![json!(Victim.to_string_lossy())],

				&WithoutDelete,

				&Detached
			)
			.await,

			None
		);

		assert!(Victim.exists());

		// The default context-free Try returns None for unknown wires under the
		// same plan.
		assert_eq!(
			Dispatch::TryWithContext::Fn(
				"logger:log",

				&Arguments,

				&WithoutDelete,

				&Detached
			)
			.await,

			None
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}
