//! # CreateEffectForRequest::MainThread::Utilities::NowMillis: wall-clock milliseconds

/// Current wall-clock time in milliseconds since the Unix epoch.
pub fn Fn() -> u64 {

	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}
