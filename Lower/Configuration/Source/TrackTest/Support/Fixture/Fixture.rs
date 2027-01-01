//! # TrackTest::Support::Fixture::Fixture: one domain, for a reachability fixture.

/// One domain, for a reachability fixture.
pub(crate) fn Fn(
	Name: &str,

	Order: u32,

	Declining: bool,

	Claim: &str,

	Operation: &str,
) -> Domain::ModelDomain {
	Domain::ModelDomain {
		Declining,

		Enumeration: true,

		Extraction: true,

		Name: Name.to_string(),

		Operation: vec![Operation.to_string()],

		Order,

		Predicate: Predicate::Exact(Claim.to_string()),

		Unclaimed: Vec::new(),

		Unimplemented: Vec::new(),
	}
}

use crate::Track::{
	Model::Domain,
	Predicate::Enum::TrackPredicateType as Predicate,
};
