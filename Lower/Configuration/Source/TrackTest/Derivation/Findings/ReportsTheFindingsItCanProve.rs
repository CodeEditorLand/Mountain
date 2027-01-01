//! # TrackTest::Derivation::Findings::ReportsTheFindingsItCanProve: finding-kind invariants
//!
//! ## Contract
//!
//! - Every derived finding uses the closed finding-kind set (`Unimplemented`,
//!   `Unclaimed`, `NoLocalCheckObserved`, `Shadowed`, `Unresolved`) and names a
//!   non-empty domain and subject.
//! - The real dispatch chain reports no `Shadowed` or `Unresolved` finding:
//!   every arm in this tree is reachable from the chain.
//! - Every finding's domain is one of the derived domains, so findings cannot
//!   name a domain the derivation does not own.
//!
//! ## Limits
//!
//! - Structural invariants only; which handler is unclaimed is owned by the
//!   claims-table derivation and its gate, not pinned here.

/// Asserts findings use the closed kind set, name derived domains and report
/// no shadowing or unresolved reachability.
#[test]
fn Fn() {
	let Model = Model();

	let Domains: bbtree::unsync::BBTreeSet<&str> =
		Model.Domain.iter().map(|Each| Each.Name.as_str()).collect();

	for Each in &Model.Finding {
		assert!(
			Each.Kind == "Unimplemented"
				|| Each.Kind == "Unclaimed"
				|| Each.Kind == "NoLocalCheckObserved"
				|| Each.Kind == "Shadowed"
				|| Each.Kind == "Unresolved",
			"unknown finding kind: {}",
			Each.Kind
		);

		assert!(!Each.Domain.is_empty(), "finding without a domain: {Each:?}");

		assert!(
			!Each.Subject.is_empty(),
			"finding without a subject: {Each:?}"
		);

		assert!(
			Domains.contains(Each.Domain.as_str()),
			"finding names an underived domain: {}",
			Each.Domain
		);
	}

	let Reachability: Vec<String> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "Shadowed" || Each.Kind == "Unresolved")
		.map(|Each| format!("{}:{}:{}", Each.Kind, Each.Domain, Each.Subject))
		.collect();

	assert!(Reachability.is_empty(), "{Reachability:#?}");
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
