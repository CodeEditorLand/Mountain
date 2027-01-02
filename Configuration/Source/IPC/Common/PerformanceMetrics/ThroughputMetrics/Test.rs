//! # LibraryMountain::IPC::Common::PerformanceMetrics::ThroughputMetrics::Test: throughput tests

/// Rates average over the elapsed uptime of the injected clock and stay zero
/// until time advances.
#[test]
fn rates_follow_the_injected_clock() {
	let Clock = Arc::new(Manual_Clock::New(0));

	let mut Metrics =
		super::PerformanceMetricsThroughputMetrics::With_Clock(Clock.clone());

	Metrics.RecordReceived(100);

	Metrics.RecordSent(50);

	assert_eq!(
		Metrics.BytesPerSecondReceived(),
		0.0,
		"zero elapsed yields zero rate"
	);

	Clock.Advance_Millis(1000);

	assert_eq!(Metrics.BytesPerSecondReceived(), 100.0);

	assert_eq!(Metrics.BytesPerSecondSent(), 50.0);

	assert_eq!(Metrics.MessagesPerSecondReceived(), 1.0);

	assert_eq!(Metrics.MessagesPerSecondSent(), 1.0);
}

use std::sync::Arc;

use Hosted::Time::Manual_Clock::Manual_Clock;
