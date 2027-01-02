//! # LibraryMountain::IPC::ReactorParity::Test::SummaryCounts: runtime parity summary agrees with the live tables and plans

#[test]
fn Fn() {
	let Catalog = Catalog::Current();

	let Summary: &Summary = Catalog.summary();

	let Available = Catalog::available();

	assert_eq!(Summary.total, Catalog.entries().len());

	assert_eq!(Summary.total, Catalog.plan().len());

	assert_eq!(Summary.total, Summary.parity.total);

	assert_eq!(Summary.total, Summary.compatible.total);

	assert_eq!(
		Summary.parity,
		Catalog.plan().report(&Available, &Policy::Parity())
	);

	assert_eq!(
		Summary.compatible,
		Catalog.plan().report(&Available, &Policy::Compatible())
	);

	assert_eq!(
		Summary.parity.exact
			+ Summary.parity.equivalent
			+ Summary.parity.degraded
			+ Summary.parity.unverified
			+ Summary.parity.gaps,
		Summary.total
	);

	assert_eq!(
		Summary.compatible.exact
			+ Summary.compatible.equivalent
			+ Summary.compatible.degraded
			+ Summary.compatible.unverified
			+ Summary.compatible.gaps,
		Summary.total
	);

	// Counts by source are provenance membership counts in flag order.
	assert_eq!(Summary.sources.len(), Source::Flags.len());

	for ((Label, Flag), Count) in
		Source::Flags.iter().zip(Summary.sources.iter())
	{
		assert_eq!(Count.source, *Label);

		assert_eq!(Count.flag, *Flag);

		let Expected = Catalog
			.entries()
			.iter()
			.filter(|Entry| Entry.sources.contains(*Flag))
			.count();

		assert_eq!(
			Count.count, Expected,
			"source count mismatch for {}",
			Label
		);

		assert_eq!(
			Summary.count(*Flag),
			Expected,
			"Summary::count mismatch for {}",
			Label
		);

		#[cfg(all(feature = "Surface_Generated", feature = "ReactorCommands"))]
		assert!(Expected > 0, "source {} contributed no endpoints", Label);
	}

	assert_eq!(Summary.count(Source::None()), 0);

	// Sorted gaps equal the structural gaps and the Compatible gap report.
	let mut Sorted = Summary.gaps.clone();

	Sorted.sort();

	assert_eq!(Summary.gaps, Sorted);

	Support::Assert_Sorted(&Summary.gaps);

	assert_eq!(Summary.gaps, Summary.compatible.gap_endpoints);

	let Structural: Vec<&'static str> = Catalog
		.entries()
		.iter()
		.filter(|Entry| Entry.is_gap())
		.map(|Entry| Entry.endpoint)
		.collect();

	assert_eq!(Summary.gaps, Structural);

	// Generated constants pin the table sizes feeding the summary.
	assert!(!crate::EffectClaims::All().is_empty());

	assert!(Summary.count(Source::EffectClaim) > 0);

	assert!(
		Summary.count(Source::EffectClaim) <= crate::EffectClaims::All().len()
	);

	#[cfg(feature = "Surface_Generated")]
	{
		use crate::Generated::RPC;

		assert_eq!(Summary.count(Source::RPCMethod), RPC::METHOD_COUNT);

		assert_eq!(Summary.count(Source::RPCDispatch), RPC::DISPATCH_COUNT);

		assert_eq!(Summary.count(Source::RPCHandler), RPC::COUNT);

		assert_eq!(Summary.count(Source::RPCGap), RPC::GAP_COUNT);
	}

	#[cfg(feature = "ReactorCommands")]
	assert_eq!(Summary.count(Source::Descriptor), Support::Descriptor_Count());

	// A fresh Build reproduces Current exactly; Current is a stable singleton.
	let Fresh = Catalog::Build();

	assert_eq!(Fresh.summary(), Summary);

	assert_eq!(Fresh.entries(), Catalog.entries());

	assert!(std::ptr::eq(Catalog::Current(), Catalog::Current()));

	// Catalog::available matches the ReactorCommands plan's availability set.
	#[cfg(feature = "ReactorCommands")]
	assert_eq!(
		Available,
		crate::IPC::CommandRuntime::Plan::Available::Fn::<
			crate::IPC::CommandRuntime::Slice::File,
		>()
	);

	#[cfg(not(feature = "ReactorCommands"))]
	assert!(Available.is_empty());
}

use Reactor::Routing::Policy::Policy;

use super::{
	super::{Catalog::Catalog, Source::Source, Summary::Summary},
	Support,
};
