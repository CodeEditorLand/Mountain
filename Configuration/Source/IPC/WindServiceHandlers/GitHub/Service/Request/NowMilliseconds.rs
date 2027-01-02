//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Request::NowMilliseconds: current Unix time in milliseconds

/// The current Unix time in milliseconds.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn() -> f64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_millis() as f64)
		.unwrap_or(0.0)
}
