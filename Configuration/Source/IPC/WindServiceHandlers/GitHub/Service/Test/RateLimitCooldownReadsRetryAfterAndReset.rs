//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::RateLimitCooldownReadsRetryAfterAndReset: rate-limit cooldown reads retry-after seconds and reset headers

#[test]
fn Rate_Limit_Cooldown_Reads_Retry_After_And_Reset() {
	assert_eq!(RateLimitCooldown::Fn(Some(30), None, None, 0.0), Some(30000.0));

	assert_eq!(
		RateLimitCooldown::Fn(None, Some("0"), Some("2000"), 1_000_000.0),
		Some(1_000_000.0)
	);

	assert_eq!(
		RateLimitCooldown::Fn(None, Some("5"), Some("2000"), 1_000_000.0),
		None
	);

	assert_eq!(RateLimitCooldown::Fn(None, Some("0"), None, 0.0), None);
}

use super::super::Request::RateLimitCooldown;
