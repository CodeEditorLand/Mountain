//! # LibraryMountain::IPC::ReactorParity::Test::DiscardRule: DiscardAck is only for fire-and-forget shapes and is never parity

#[test]
fn Fn() {
	let Available = Catalog::available();

	let Compatible = Policy::Compatible();

	let Strict = Policy::Parity();

	let Plan = Plan::new(vec![
		Endpoint::new(
			"ReactorParity::Test/request",
			"ReactorParity::Test",
			Contract::Request(),
			vec![Candidate::new(
				Route::DiscardAck,
				"test:discard",
				Fidelity::Exact,
			)],
		)
		.requiring(Fidelity::Unverified),
		Endpoint::new(
			"ReactorParity::Test/notification",
			"ReactorParity::Test",
			Contract::Notification(),
			vec![Candidate::new(
				Route::DiscardAck,
				"test:discard",
				Fidelity::Unverified,
			)],
		)
		.requiring(Fidelity::Unverified),
		Endpoint::new(
			"ReactorParity::Test/event",
			"ReactorParity::Test",
			Contract::Event(),
			vec![Candidate::new(
				Route::DiscardAck,
				"test:discard",
				Fidelity::Unverified,
			)],
		)
		.requiring(Fidelity::Unverified),
	]);

	// A request with only DiscardAck is a gap even when the policy allows
	// discards and the candidate claims Exact fidelity.
	let Request_Decision =
		Plan.resolve("ReactorParity::Test/request", &Available, &Compatible);

	assert!(Request_Decision.is_gap());

	assert_eq!(Request_Decision.route, None);

	assert_eq!(Request_Decision.implementation, None);

	assert_eq!(Request_Decision.reason, "DiscardNotAllowedForShape");

	assert_eq!(
		Plan.resolve("ReactorParity::Test/request", &Available, &Strict),
		Request_Decision
	);

	// A notification with only DiscardAck under Compatible chooses the discard,
	// but an Unverified discard does not count as parity.
	let Notification_Decision = Plan.resolve(
		"ReactorParity::Test/notification",
		&Available,
		&Compatible,
	);

	assert_eq!(Notification_Decision.route, Some(Route::DiscardAck));

	assert_eq!(Notification_Decision.implementation, Some("test:discard"));

	assert_eq!(Notification_Decision.fidelity, Fidelity::Unverified);

	assert!(!Notification_Decision.is_gap());

	assert!(!Notification_Decision.is_parity());

	// Strict parity refuses the Unverified discard.
	let Strict_Notification =
		Plan.resolve("ReactorParity::Test/notification", &Available, &Strict);

	assert!(Strict_Notification.is_gap());

	assert_eq!(Strict_Notification.reason, "NoSemanticallyCompatibleRoute");

	// Events follow the same discard rule as notifications.
	let Event_Decision =
		Plan.resolve("ReactorParity::Test/event", &Available, &Compatible);

	assert_eq!(Event_Decision.route, Some(Route::DiscardAck));

	assert_eq!(Event_Decision.fidelity, Fidelity::Unverified);

	assert!(!Event_Decision.is_gap());

	assert!(!Event_Decision.is_parity());

	let Report = Plan.report(&Available, &Compatible);

	assert_eq!(Report.total, 3);

	assert_eq!(Report.gaps, 1);

	assert_eq!(Report.unverified, 2);

	assert_eq!(Report.exact, 0);

	assert_eq!(Report.equivalent, 0);

	assert_eq!(Report.degraded, 0);

	assert_eq!(Report.parity(), 0);

	assert_eq!(Report.gap_endpoints, vec!["ReactorParity::Test/request"]);

	assert_eq!(
		Report.exact
			+ Report.equivalent
			+ Report.degraded
			+ Report.unverified
			+ Report.gaps,
		Report.total
	);

	// The real catalog declares no DiscardAck candidate: every generated
	// endpoint must be served by an actual implementation, never by a discard.
	for Entry in Catalog::Current().entries() {
		for Candidate in &Entry.candidates {
			assert!(
				!Candidate.route.is_discard(),
				"catalog endpoint {} declares a discard candidate",
				Entry.endpoint
			);
		}
	}
}

use Reactor::Routing::Candidate::Candidate;
use Reactor::Routing::Contract::Contract;
use Reactor::Routing::Endpoint::Endpoint;
use Reactor::Routing::Fidelity::Fidelity;
use Reactor::Routing::Plan::Plan;
use Reactor::Routing::Policy::Policy;
use Reactor::Routing::Route::Route;

use super::super::Catalog::Catalog;
