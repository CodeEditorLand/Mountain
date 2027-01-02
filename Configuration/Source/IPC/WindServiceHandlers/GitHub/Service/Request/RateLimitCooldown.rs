//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::RateLimitCooldown: compute the server-directed cooldown in milliseconds

/// Computes the server-directed cooldown in milliseconds from the rate-limit
/// headers, when the response names one: `Retry-After` seconds, or an exhausted
/// `x-ratelimit-remaining: 0` with the `x-ratelimit-reset` epoch second.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(
	RetryAfterSeconds: Option<u64>,

	Remaining: Option<&str>,

	Reset: Option<&str>,

	NowMs: f64,
) -> Option<f64> {
	if let Some(Seconds) = RetryAfterSeconds {
		return Some(Seconds as f64 * 1000.0);
	}

	if Remaining.map(|Each| Each.trim()) == Some("0") {
		let ResetSeconds = Reset?.trim().parse::<f64>().ok()?;

		return Some((ResetSeconds * 1000.0 - NowMs).max(0.0));
	}

	None
}
