//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::PowerNotify::Take: pending suspend/resume consumer

/// Consumes the pending suspend/resume flags.
#[cfg(target_os = "windows")]
pub(crate) fn Fn() -> (bool, bool) {

	(
		super::PendingSuspend::Static
			.swap(false, std::sync::atomic::Ordering::SeqCst),

		super::PendingResume::Static
			.swap(false, std::sync::atomic::Ordering::SeqCst),
	)
}

/// Non-Windows fallback: no OS suspend/resume registration.
#[cfg(not(target_os = "windows"))]
pub(crate) fn Fn() -> (bool, bool) { (false, false) }
