//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::PowerNotify::Callback: suspend/resume callback

use std::ffi::c_void;
use std::sync::atomic::Ordering;

use super::PendingResume::Static as PendingResume;
use super::PendingSuspend::Static as PendingSuspend;

#[cfg(target_os = "windows")]
pub(super) unsafe extern "system" fn Fn(
	_Context:*mut c_void,

	Type:u32,

	_Setting:*mut c_void,
) -> u32 {
	match Type {
		// PBT_APMSUSPEND
		0x0004 => PendingSuspend.store(true, Ordering::SeqCst),

		// PBT_APMRESUMECRITICAL / PBT_APMRESUMESUSPEND /
		// PBT_APMRESUMEAUTOMATIC
		0x0006 | 0x0007 | 0x0012 => {
			PendingResume.store(true, Ordering::SeqCst)
		},

		_ => {},
	}

	0
}
