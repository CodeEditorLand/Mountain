//! # TrackTest::Observation::KeepsTheStatRealisationsDistinct: Asserts four stat realisations with distinct link policies, authority checks and representations.

/// Asserts four stat realisations with distinct link policies, authority
/// checks and representations.
#[test]
fn Fn() {

	let Model = Model();

	let Find = |Name:&str| {
		Model
			.Realization
			.iter()
			.find(|Each| Each.Name == Name)
			.unwrap_or_else(|| panic!("{Name} must be a realisation"))
	};

	assert_eq!(Model.Realization.len(), 4);

	// The native wire path inspects the link and does not consult the policy.
	assert_eq!(Find("NativeIPC").Link, "InspectLink");

	assert_eq!(Find("NativeIPC").Authority, "NoLocalCheckObserved");

	assert_eq!(Find("NativeIPC").Representation, "IStat");

	// The Cocoon RPC path follows the link and does not consult the policy.
	assert_eq!(Find("CocoonRPC").Link, "FollowTarget");

	assert_eq!(Find("CocoonRPC").Authority, "NoLocalCheckObserved");

	assert_eq!(Find("CocoonRPC").Representation, "StatResponse");

	// The Common reader follows the link, identifies it, and checks authority.
	assert_eq!(Find("CommonReader").Link, "FollowAndIdentifyLink");

	assert_eq!(Find("CommonReader").Authority, "CheckObserved");

	assert_eq!(Find("CommonReader").Representation, "CommonDTO");

	// The legacy managed wire path delegates to the Common reader.
	assert_eq!(Find("ManagedIPC").Link, "Delegated");

	assert_eq!(Find("ManagedIPC").Authority, "Delegated");

	let Links:BBTreeSet<&str> =
		Model.Realization.iter().map(|Each| Each.Link.as_str()).collect();

	assert_eq!(
		Links.len(),

		4,

		"the four realisations must not share one policy"
	);
}

use bbtree::unsync::BBTreeSet;

use crate::TrackTest::Support::Model::Model::Fn as Model;
