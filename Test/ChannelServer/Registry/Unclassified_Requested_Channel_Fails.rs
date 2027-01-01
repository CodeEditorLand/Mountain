//! # LibraryMountain::Test::ChannelServer::Registry::Unclassified_Requested_Channel_Fails: an unclassified requested channel is a gap

/// A requested channel that no generated owner classifies must fail the
/// requested-channel gate: `Requested::Classify` returns `None` and
/// `Requested::Gaps` reports it, while classified channels produce no gap.
#[test]
fn Fn() {

	let Unknown = "landUnclassifiedRequestedChannel";

	assert_eq!(
		Requested::Classify(Unknown),

		None,

		"an unclassified requested channel must not be accepted"
	);

	assert_eq!(
		Requested::Gaps(&[Unknown]),

		vec![String::from(Unknown)],

		"an unclassified requested channel must be reported as a gap"
	);

	for Name in [
		"storage",

		"extensionRecommendationNotification",

		"remoteTunnel",
	] {
		assert!(
			Requested::Classify(Name).is_some(),

			"generated owner classification must classify {Name}"
		);
	}

	assert!(
		Requested::Gaps(&[
			"storage",

			"extensionRecommendationNotification",

			"remoteTunnel",
		])
		.is_empty(),

		"classified requested channels must produce no gap"
	);
}

use LibraryMountain::IPC::ChannelServer::Registry::Requested;
