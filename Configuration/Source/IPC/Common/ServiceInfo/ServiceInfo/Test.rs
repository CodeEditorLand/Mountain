//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceInfo::Test: service info tests

/// Heartbeat age, state timer and uptime follow the injected clock.
#[test]
fn heartbeat_and_uptime_follow_the_injected_clock() {
	let Clock = Arc::new(Manual_Clock::New(0));

	let mut Service = Struct::With_Clock("svc", "1.0", Clock.clone());

	Service.UpdateState(ServiceState::Enum::Running);

	Clock.Advance_Millis(1_000);

	Service.RecordHeartbeat();

	assert_eq!(Service.Uptime, Duration::from_millis(1_000));

	Clock.Advance_Millis(30_000);

	assert!(
		Service.IsHealthy(),
		"exactly 30 s since heartbeat is not stale"
	);

	Clock.Advance_Millis(1);

	assert!(!Service.IsHealthy(), "older than 30 s is stale");
}

use std::sync::Arc;

use std::time::Duration;

use Hosted::Time::Manual_Clock;

use super::Struct;

use crate::IPC::Common::ServiceInfo::ServiceState;
