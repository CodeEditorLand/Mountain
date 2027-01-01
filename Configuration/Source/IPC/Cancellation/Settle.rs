//! # LibraryMountain::IPC::Cancellation::Settle: release admitted request
//!
//! ## Contract
//!
//! - `Fn(Admission)`: remove the request from the in-flight table once the
//!   handler returned. Safe to call after [`super::Consume::Fn`] already
//!   removed it.
//!
//! ## Limits
//!
//! - No-op when `Admission::StateAdmission::Scope` is `None`.

/// Remove the request from the in-flight table once the handler returned. Safe
/// to call after [`super::Consume::Fn`] already removed it.
pub fn Fn(Admission: &Admission::StateAdmission) {
	let Some((ID, Registry)) = &Admission.Scope else {
		return;
	};

	if Registry.remove(ID).is_some() {
		if let Some(Count) = &Admission.Count {
			let _ =
				Count.try_update(Ordering::AcqRel, Ordering::Acquire, |N| {
					Some(N.saturating_sub(1))
				});
		}
	}
}

use std::sync::atomic::Ordering;

use super::State::Admission;
