//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::PowerNotify::SubscribeParameters: notification registration payload

#[repr(C)]
#[cfg(target_os = "windows")]
pub(super) struct PowerNotifySubscribeParameters {
	pub(super) Callback:
		Option<unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> u32>,

	pub(super) Context: *mut c_void,
}

use std::ffi::c_void;
