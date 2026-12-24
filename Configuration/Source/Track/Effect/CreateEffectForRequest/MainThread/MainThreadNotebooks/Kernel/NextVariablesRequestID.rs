//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::NextVariablesRequestID: variable request id counter

/// Monotonic counter for notebook variable pull request identifiers.
pub(in super::super) static Static:std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(1);
