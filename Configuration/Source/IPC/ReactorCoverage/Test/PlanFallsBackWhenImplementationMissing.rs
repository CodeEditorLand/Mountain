//! # LibraryMountain::IPC::ReactorCoverage::Test::PlanFallsBackWhenImplementationMissing: adaptive plan fallbacks
//!
//! ## Contract
//!
//! - `Plan::Available::Fn()` MUST list `alias` and `delegate`, omit `native`,
//!   `generic`, `native:dispatch` and `native:predicate`, and include the
//!   generated native ids only when their features are compiled.
//! - With `ReactorCommands` compiled, `file:stat` MUST classify `Native` in the
//!   full plan; removing `native:reactor-commands` MUST fall through to
//!   `Delegate`; removing `delegate` too MUST fall through to `Unavailable`.
//! - Without `alias`, an alias rule MUST resolve to `Unavailable` with
//!   `requested = Alias("file")`.
//! - A policy fallback `Delegate` MUST resolve to `Unavailable` when `delegate`
//!   is missing.
//! - `CoveragePlan::report` MUST count routes and list unavailable methods.
//!
//! ## Limits
//!
//! - Pure plan/report checks; no dispatch is executed.

use Reactor::Coverage::Confidence::Confidence;
use Reactor::Coverage::CoveragePlan::CoveragePlan;
use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Flags::Flags;
use Reactor::Coverage::Policy::Policy;

use crate::IPC::ReactorCoverage::{Plan, Rules, Shape};

#[test]
fn Fn() {
	let rules = Rules::Build::Fn();

	assert!(!rules.is_empty());

	let available = Plan::Available::Fn();

	assert!(available.contains(&"alias"));

	assert!(available.contains(&"delegate"));

	assert!(!available.contains(&"native"));

	assert!(!available.contains(&"generic"));

	assert!(!available.contains(&"native:dispatch"));

	assert!(!available.contains(&"native:predicate"));

	#[cfg(feature = "ReactorCommands")]
	assert!(available.contains(&"native:reactor-commands"));

	#[cfg(not(feature = "ReactorCommands"))]
	assert!(!available.contains(&"native:reactor-commands"));

	#[cfg(feature = "Surface_Generated")]
	assert!(available.contains(&"native:generated-rpc"));

	#[cfg(not(feature = "Surface_Generated"))]
	assert!(!available.contains(&"native:generated-rpc"));

	let full = Plan::Build::Fn();

	assert_eq!(full.policy().fallback(), Decision::Unavailable);

	// Full plan: descriptor-backed wire is Native when compiled.
	#[cfg(feature = "ReactorCommands")]
	{
		let file = full.classify("file:stat", Shape::Flags::Fn("file:stat"));

		assert_eq!(file.decision(), Decision::Native);

		assert_eq!(file.requested(), Decision::Native);

		assert!(!file.fell_back());

		assert_eq!(file.confidence(), Confidence::Certain);

		// Missing native implementation: fall through to Delegate.
		let without_native: Vec<&'static str> = available
			.iter()
			.copied()
			.filter(|id| *id != "native:reactor-commands")
			.collect();

		let plan = CoveragePlan::new(
			Policy::new(rules.clone(), Decision::Unavailable)
				.with_fallback_reason("no coverage rule matched"),
			&without_native,
		);

		let delegated =
			plan.classify("file:stat", Shape::Flags::Fn("file:stat"));

		assert_eq!(delegated.requested(), Decision::Native);

		assert_eq!(delegated.decision(), Decision::Delegate);

		assert!(delegated.fell_back());

		assert!(delegated.is_covered());

		// Missing native and delegate: fall through to Unavailable.
		let without_delegate: Vec<&'static str> = without_native
			.iter()
			.copied()
			.filter(|id| *id != "delegate")
			.collect();

		let plan = CoveragePlan::new(
			Policy::new(rules.clone(), Decision::Unavailable),
			&without_delegate,
		);

		let unavailable =
			plan.classify("file:stat", Shape::Flags::Fn("file:stat"));

		assert_eq!(unavailable.requested(), Decision::Native);

		assert_eq!(unavailable.decision(), Decision::Unavailable);

		assert!(unavailable.fell_back());

		assert!(unavailable.is_unavailable());
	}

	// Missing alias implementation: alias rule exhausts to Unavailable.
	let no_alias = CoveragePlan::new(
		Policy::new(rules.clone(), Decision::Unavailable),
		&[],
	);

	let alias = no_alias.classify(
		"localFilesystem:stat",
		Shape::Flags::Fn("localFilesystem:stat"),
	);

	assert_eq!(alias.requested(), Decision::Alias("file"));

	assert_eq!(alias.decision(), Decision::Unavailable);

	assert!(alias.fell_back());

	// Missing delegate policy fallback: Unavailable, never a panic.
	let fallback_missing =
		CoveragePlan::new(Policy::new(Vec::new(), Decision::Delegate), &[]);

	let unknown =
		fallback_missing.classify("totallyUnknown:method", Flags::REQUEST);

	assert_eq!(unknown.requested(), Decision::Delegate);

	assert_eq!(unknown.decision(), Decision::Unavailable);

	assert!(unknown.fell_back());

	let fallback_present = CoveragePlan::new(
		Policy::new(Vec::new(), Decision::Delegate),
		&["delegate"],
	);

	let unknown =
		fallback_present.classify("totallyUnknown:method", Flags::REQUEST);

	assert_eq!(unknown.decision(), Decision::Delegate);

	assert!(!unknown.fell_back());

	// Report: per-route totals and missing method names.
	let samples = [
		("localFilesystem:stat", Shape::Flags::Fn("localFilesystem:stat")),
		("language:provideHover", Shape::Flags::Fn("language:provideHover")),
		("telemetry:log", Shape::Flags::Fn("telemetry:log")),
		("totallyUnknown:method", Shape::Flags::Fn("totallyUnknown:method")),
	];

	let report = full.report(&samples);

	assert_eq!(report.total().Value(), 4);

	assert_eq!(report.covered().Value(), 3);

	assert_eq!(report.gap_count().Value(), 1);

	assert_eq!(report.count(Decision::Alias("file")).Value(), 1);

	assert_eq!(report.count(Decision::Delegate).Value(), 1);

	assert_eq!(report.count(Decision::DiscardAck).Value(), 1);

	assert_eq!(report.count(Decision::Unavailable).Value(), 1);

	assert_eq!(report.missing(), &["totallyUnknown:method".to_string()]);

	assert!(!report.is_complete());

	let counts = report.counts();

	assert_eq!(counts.alias.Value(), 1);

	assert_eq!(counts.delegate.Value(), 1);

	assert_eq!(counts.discard_ack.Value(), 1);

	assert_eq!(counts.unavailable.Value(), 1);

	assert_eq!(counts.total().Value(), 4);

	assert_eq!(counts.covered().Value(), 3);

	assert_eq!(counts.missing(), 1);

	assert!(
		Plan::Current::Fn()
			.classify("totallyUnknown:method", Flags::REQUEST)
			.is_unavailable()
	);
}