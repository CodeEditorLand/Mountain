//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry::Test: service registry tests

/// Discovery stamps follow the injected clock: `ShouldDiscover` flips at the
/// discovery interval and `MarkDiscovery` restarts it.
#[test]
fn discovery_interval_follows_the_injected_clock() {
	let Clock = Arc::new(Manual_Clock::New(0));

	let mut Registry = super::ServiceInfoServiceRegistryRow::With_Clock(
		Duration::from_secs(60),
		Clock.clone(),
	);

	assert!(!Registry.ShouldDiscover());

	Clock.Advance_Millis(60_000);

	assert!(Registry.ShouldDiscover());

	Registry.MarkDiscovery();

	assert!(!Registry.ShouldDiscover());

	Clock.Advance_Millis(60_000);

	assert!(Registry.ShouldDiscover());
}

use std::{sync::Arc, time::Duration};

use Hosted::Time::Manual_Clock::Manual_Clock;
