//! # LibraryMountain::IPC::Common::ConnectionStatus::Test: connection status tests

/// The status timestamps follow the injected monotonic clock: uptime
/// accumulates across a connected interval, state duration advances with the
/// clock and the last connection age is measured from it.
#[test]
fn connection_durations_follow_the_injected_clock() {
	let Clock = Arc::new(Manual_Clock::New(0));

	let mut Status = CommonConnectionStatus::With_Clock(Clock.clone());

	Status.UpdateState(
		ConnectionState::ConnectionStatusConnectionState::Connected,
		None,
	);

	Clock.Advance_Millis(500);

	assert_eq!(Status.CurrentStateDuration(), Duration::from_millis(500));

	assert_eq!(
		Status.TimeSinceLastConnection(),
		Some(Duration::from_millis(500))
	);

	Status.UpdateState(
		ConnectionState::ConnectionStatusConnectionState::Disconnected,
		Some("closed".to_string()),
	);

	assert_eq!(Status.total_uptime, Duration::from_millis(500));

	assert_eq!(Status.CurrentStateDuration(), Duration::ZERO);

	Clock.Advance_Millis(250);

	assert_eq!(Status.CurrentStateDuration(), Duration::from_millis(250));

	assert_eq!(
		Status.TimeSinceLastConnection(),
		Some(Duration::from_millis(750))
	);
}

use std::{sync::Arc, time::Duration};

use Hosted::Time::Manual_Clock::Manual_Clock;

use super::{CommonConnectionStatus, ConnectionState};
