//! # LibraryMountain::IPC::ReactorParity::Test::UnknownEndpoint: an unlisted method resolves to the UnlistedEndpoint gap

#[test]
fn Fn() {
	let Catalog = Catalog::Current();

	let Available = Catalog::available();

	let Unknown = "ReactorParity/ThisEndpointDoesNotExist";

	assert!(Catalog.find(Unknown).is_none());

	assert!(Catalog.sources_of(Unknown).is_none());

	assert!(Catalog.plan().find(Unknown).is_none());

	assert!(Cases::Fn().iter().all(|Case| Case.endpoint != Unknown));

	for Chosen_Policy in
		[Policy::Parity(), Policy::Compatible(), Policy::Diagnostic()]
	{
		let Decision =
			Catalog.plan().resolve(Unknown, &Available, &Chosen_Policy);

		assert!(Decision.is_gap());

		assert_eq!(Decision.route, None);

		assert_eq!(Decision.implementation, None);

		assert_eq!(Decision.fidelity, Fidelity::Incompatible);

		assert_eq!(Decision.reason, "UnlistedEndpoint");

		assert!(!Decision.is_parity());

		assert_eq!(Decision, Catalog.resolve(Unknown, &Chosen_Policy));
	}

	// Unlisted names never enter the report totals or gap lists.
	let Report = Catalog.plan().report(&Available, &Policy::Compatible());

	assert_eq!(Report.total, Catalog.entries().len());

	assert!(Report.gap_endpoints.iter().all(|Endpoint| *Endpoint != Unknown));
}

use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Policy::Policy;

use super::super::{Cases, Catalog::Catalog};
