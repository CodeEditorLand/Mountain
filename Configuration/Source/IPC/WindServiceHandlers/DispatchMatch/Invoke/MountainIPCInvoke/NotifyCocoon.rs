//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::NotifyCocoon: non-blocking Cocoon notification macro
//!
//! ## Contract
//!
//! - `NotifyCocoon!(Sidecar, Method, Payload)` notifies a Cocoon sidecar
//!   without letting delivery block the caller.
//! - With `ReactorBestEffort` enabled the notification is submitted to the
//!   bounded best-effort proactor through the shared
//!   `Shared::Utilities::ReactorNotify::Notify` owner, which is synchronous and
//!   non-blocking; accepted outcomes (`Queued`/`Delivered`) are silent and any
//!   other outcome is logged through `dev_log!` with the sidecar, method,
//!   clipped detail and kind.
//! - With the feature off the original direct `SendNotification::Fn(...).await`
//!   call is preserved and its result is ignored, exactly like the `let _ =`
//!   sites it replaces.
//!
//! ## Limits
//!
//! - The shared `ReactorNotify` owner owns the proactor submission, the bounded
//!   detail clip and the diagnostic log; this macro owns only the feature-gated
//!   dispatch to it.
//! - `dev_log!` is compiled out of release builds; the durable observation is
//!   the proactor bounded `ReactorBestEffort::Diagnostics` counters and gap
//!   ring.

/// Notify a Cocoon sidecar without letting delivery block the caller.
///
/// With `ReactorBestEffort` enabled the notification is submitted to the
/// bounded best-effort proactor through
/// `Shared::Utilities::ReactorNotify::Notify`, which is synchronous and
/// non-blocking; accepted outcomes (`Queued`/`Delivered`) are silent and any
/// other outcome is logged through `dev_log!` with its sidecar, method,
/// clipped detail and kind. With the feature off the original direct
/// `SendNotification::Fn(...).await` call is preserved and its result is
/// ignored, exactly like the `let _ =` sites it replaces.
macro_rules! NotifyCocoon {
	($Sidecar:expr, $Method:expr, $Payload:expr) => {{
		#[cfg(feature = "ReactorBestEffort")]
		{
			crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
					&$Sidecar, &$Method, $Payload,
				);
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			let _ = Vine::Client::Dispatch::SendNotification::Fn(
				$Sidecar, $Method, $Payload,
			)
			.await;
		}
	}};
}
