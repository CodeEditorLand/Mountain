//! # LibraryMountain::IPC::ReactorCommands::Test::PlanUnavailableReturnsStructuredError: declared unavailable fallback returns a structured error

#[test]
fn Fn() {

	super::Support::Run(async {
		use Reactor::Capability::{
			Capability,
			Fallback,
			Plan,
			Requirement,
			Route,
		};

		use serde_json::json;

		use super::{
			super::{Dispatch, Plan as CommandPlan},
			Support,
		};

		let Dir = Support::Fn("plan-unavailable");

		let MissingPath =
			Dir.join("missing.bin").to_string_lossy().into_owned();

		let Arguments = vec![json!(MissingPath)];

		let ReadCapability = Capability::new("file.read");

		let Requirements:Vec<Requirement> = CommandPlan::Requirements::Fn()
			.into_iter()
			.map(|Declared| {
				if Declared.capability == ReadCapability {
					Requirement::new(Declared.capability, Fallback::Unavailable)
				} else {
					Declared
				}
			})
			.collect();

		let mut Available = CommandPlan::Available::Fn();

		assert!(Available.remove(ReadCapability));

		let Plan = Plan::assemble(&Requirements, &Available);

		assert_eq!(Plan.resolve(ReadCapability), Some(Route::Unavailable));

		let Outcome = Dispatch::TryWithPlan::Fn(
			Store::Foundation::Vocabulary::IPC::File_Read_File,

			&Arguments,

			&Plan,
		)
		.await;

		let Error = Outcome
			.expect("unavailable route must answer")
			.expect_err("unavailable route must be an error");

		assert!(Error.contains("file:readFile"), "{Error}");

		assert!(Error.contains("file.read"), "{Error}");

		assert!(Error.contains("unavailable"), "{Error}");

		// The structured error replaces handler execution; it is not the native
		// handler's missing-file error.
		assert!(!Error.contains("resource not found"), "{Error}");

		// Empty arguments must not produce a decode error either: the
		// capability gate runs before decoding.
		let Outcome = Dispatch::TryWithPlan::Fn(
			Store::Foundation::Vocabulary::IPC::File_Read_File,

			&[],

			&Plan,
		)
		.await;

		assert_eq!(Outcome, Some(Err(Error.clone())));

		let Coverage = Plan.coverage();

		assert_eq!(Coverage.total, CommandPlan::Requirements::Fn().len());

		assert_eq!(Coverage.missing, 1);

		assert_eq!(Coverage.fallback, 0);

		assert_eq!(Coverage.legacy, 0);

		assert_eq!(Coverage.degraded, 0);

		assert_eq!(Coverage.unavailable, 1);

		assert_eq!(Coverage.missing_capabilities, vec![ReadCapability]);

		// The fallback policy only applies while the capability is missing:
		// with the full available set the same requirements route native.
		let NativePlan =
			Plan::assemble(&Requirements, &CommandPlan::Available::Fn());

		assert_eq!(NativePlan.resolve(ReadCapability), Some(Route::Native));

		let Outcome = Dispatch::TryWithPlan::Fn(
			Store::Foundation::Vocabulary::IPC::File_Read_File,

			&Arguments,

			&NativePlan,
		)
		.await;

		let Error = Outcome
			.expect("native route handled")
			.expect_err("native handler reports missing file");

		assert!(Error.contains("resource not found"), "{Error}");

		// Unknown wires still fall through under an unavailable-declaring plan.
		assert_eq!(
			Dispatch::TryWithPlan::Fn("file:readBinary", &Arguments, &Plan)
				.await,

			None
		);

		let _ = std::fs::remove_dir_all(&Dir);
	});
}
