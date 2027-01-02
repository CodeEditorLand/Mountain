//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Table::Locked: serialize service state access

/// Locks the service state, recovering a poisoned guard.
pub(in crate::IPC::WindServiceHandlers::GitHub) fn Fn() -> MutexGuard<'static, ServiceState> {
	match State::Fn().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

use std::sync::MutexGuard;

use super::ServiceState::Struct as ServiceState;
use super::State;
