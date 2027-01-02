//! # LibraryMountain::IPC::CommandRuntime::Test::FilePlanCoverageNamesMissingCapabilities: coverage report lists missing capabilities

#[test]
fn Fn() {
	use Reactor::Capability::Capability::Capability;
	use Reactor::Capability::Fallback::Fallback;
	use Reactor::Capability::Plan::Plan;
	use Reactor::Capability::Requirement::Requirement;
	use Reactor::Capability::Route::Route;

	use super::super::Plan as CommandPlan;

	let mut Available = CommandPlan::Available::Fn::<Slice::File>();

	assert!(Available.remove(Capability::new("file.write")));

	assert!(Available.remove(Capability::new("file.read")));

	assert!(Available.remove(Capability::new("file.stat")));

	// Default policies: every missing row declares Legacy.
	let LegacyPlan = Plan::assemble(
		&CommandPlan::Requirements::Fn::<Slice::File>(),
		&Available,
	);

	let Coverage = LegacyPlan.coverage();

	assert_eq!(Coverage.total.Value(), 12);

	assert_eq!(Coverage.available.Value(), 9);

	assert_eq!(Coverage.missing.Value(), 3);

	assert_eq!(Coverage.fallback.Value(), 3);

	assert_eq!(Coverage.legacy.Value(), 3);

	assert_eq!(Coverage.degraded.Value(), 0);

	assert_eq!(Coverage.unavailable.Value(), 0);

	assert_eq!(
		Coverage.missing_capabilities,
		vec![
			Capability::new("file.read"),
			Capability::new("file.stat"),
			Capability::new("file.write"),
		]
	);

	assert!(!Coverage.is_complete());

	for Missing in &Coverage.missing_capabilities {
		assert_eq!(LegacyPlan.resolve(*Missing), Some(Route::Legacy));
	}

	assert_eq!(
		LegacyPlan.resolve(Capability::new("file.exists")),
		Some(Route::Native)
	);

	assert_eq!(
		LegacyPlan.resolve(Capability::new("file.realpath")),
		Some(Route::Native)
	);

	assert_eq!(
		LegacyPlan.resolve(Capability::new("file.readdir")),
		Some(Route::Native)
	);

	// Overriding fallback policies changes the route counts without changing
	// which capabilities are missing.
	let Requirements: Vec<Requirement> = CommandPlan::Requirements::Fn::<
		Slice::File,
	>()
	.into_iter()
	.map(|Declared| {
		match Declared.capability.as_str() {
			"file.read" => {
				Requirement::new(Declared.capability, Fallback::Unavailable)
			},

			"file.stat" => {
				Requirement::new(Declared.capability, Fallback::Degraded)
			},

			_ => Declared,
		}
	})
	.collect();

	let MixedPlan = Plan::assemble(&Requirements, &Available);

	let Coverage = MixedPlan.coverage();

	assert_eq!(Coverage.total.Value(), 12);

	assert_eq!(Coverage.available.Value(), 9);

	assert_eq!(Coverage.missing.Value(), 3);

	assert_eq!(Coverage.fallback.Value(), 2);

	assert_eq!(Coverage.legacy.Value(), 1);

	assert_eq!(Coverage.degraded.Value(), 1);

	assert_eq!(Coverage.unavailable.Value(), 1);

	assert_eq!(
		Coverage.missing_capabilities,
		vec![
			Capability::new("file.read"),
			Capability::new("file.stat"),
			Capability::new("file.write"),
		]
	);

	assert_eq!(
		MixedPlan.resolve(Capability::new("file.read")),
		Some(Route::Unavailable)
	);

	assert_eq!(
		MixedPlan.resolve(Capability::new("file.stat")),
		Some(Route::Degraded)
	);

	assert_eq!(
		MixedPlan.resolve(Capability::new("file.write")),
		Some(Route::Legacy)
	);

	// The default current plan still reports complete coverage.
	let DefaultCoverage = CommandPlan::Current::Fn::<Slice::File>().coverage();

	assert_eq!(DefaultCoverage.missing.Value(), 0);

	assert!(DefaultCoverage.missing_capabilities.is_empty());

	assert!(DefaultCoverage.is_complete());
}

use crate::IPC::CommandRuntime::Slice;