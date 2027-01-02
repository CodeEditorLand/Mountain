//! # LibraryMountain::IPC::CommandRuntime::Test::FilePlanDegradedFallbackIsStructured: unregistered degraded fallback answers structurally

#[test]
fn Fn() {
	super::Support::Run(async {
		use Reactor::Capability::Capability::Capability;
		use Reactor::Capability::Fallback::Fallback;
		use Reactor::Capability::Plan::Plan;
		use Reactor::Capability::Requirement::Requirement;
		use Reactor::Capability::Route::Route;
		use serde_json::json;

		use super::super::{Dispatch, Plan as CommandPlan};

		let StatCapability = Capability::new("file.stat");

		let Requirements: Vec<Requirement> = CommandPlan::Requirements::Fn::<
			Slice::File,
		>()
		.into_iter()
		.map(|Declared| {
			if Declared.capability == StatCapability {
				Requirement::new(Declared.capability, Fallback::Degraded)
			} else {
				Declared
			}
		})
		.collect();

		let mut Available = CommandPlan::Available::Fn::<Slice::File>();

		assert!(Available.remove(StatCapability));

		let Plan = Plan::assemble(&Requirements, &Available);

		assert_eq!(Plan.resolve(StatCapability), Some(Route::Degraded));

		let Coverage = Plan.coverage();

		assert_eq!(Coverage.missing.Value(), 1);

		assert_eq!(Coverage.fallback.Value(), 1);

		assert_eq!(Coverage.legacy.Value(), 0);

		assert_eq!(Coverage.degraded.Value(), 1);

		assert_eq!(Coverage.unavailable.Value(), 0);

		assert_eq!(Coverage.missing_capabilities, vec![StatCapability]);

		let Outcome = Dispatch::TryWithPlan::Fn::<Slice::File>(
			Store::Foundation::Vocabulary::IPC::File::Stat::Const,
			&[json!("/nonexistent/plan-degraded")],
			&Plan,
		)
		.await;

		let Error = Outcome
			.expect("degraded route must answer")
			.expect_err("no degraded handler is registered in this slice");

		assert!(Error.contains("file:stat"), "{Error}");

		assert!(Error.contains("file.stat"), "{Error}");

		assert!(Error.contains("degraded"), "{Error}");

		// A wire whose capability is still native dispatches normally.
		let TempPath = std::env::temp_dir().to_string_lossy().into_owned();

		assert_eq!(
			Dispatch::TryWithPlan::Fn::<Slice::File>(
				Store::Foundation::Vocabulary::IPC::File::Exists::Const,
				&[json!(TempPath)],
				&Plan,
			)
			.await,
			Some(Ok(json!(true)))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;