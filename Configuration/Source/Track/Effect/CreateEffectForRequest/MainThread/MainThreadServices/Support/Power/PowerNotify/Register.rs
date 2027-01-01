//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::PowerNotify::Register: suspend/resume registration

/// Registers the process-wide suspend/resume callback once.
#[cfg(target_os = "windows")]
pub(crate) fn Fn() {
	#[link(name = "powrprof")]
	unsafe extern "system" {
		fn PowerRegisterSuspendResumeNotification(
			Flags: u32,

			Recipient: *mut std::ffi::c_void,

			RegistrationHandle: *mut *mut std::ffi::c_void,
		) -> u32;
	}

	static Registered: Once = Once::new();

	Registered.call_once(|| {
		let Parameters =
			Box::leak(Box::new(super::SubscribeParameters::PowerNotifySubscribeParameters {
				Callback:Some(super::Callback::Fn),

				Context:std::ptr::null_mut(),
			}));

		let mut Handle:*mut std::ffi::c_void = std::ptr::null_mut();

		// `DEVICE_NOTIFY_CALLBACK` = 2. The registration lives for the
		// whole process; the returned handle is not used.
		let _ = unsafe {
			PowerRegisterSuspendResumeNotification(
				2,

				Parameters as *mut super::SubscribeParameters::PowerNotifySubscribeParameters
					as *mut std::ffi::c_void,

				&mut Handle,
			)
		};
	});
}

/// Non-Windows fallback: no OS suspend/resume registration.
#[cfg(not(target_os = "windows"))]
pub(crate) fn Fn() {}

#[cfg(target_os = "windows")]
use std::sync::Once;
