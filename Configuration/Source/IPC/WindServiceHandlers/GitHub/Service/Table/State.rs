//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Table::State: process-wide GitHub service state

/// The process-wide GitHub service state.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn() -> &'static Mutex<ServiceState> {
	static Shared: OnceLock<Mutex<ServiceState>> = OnceLock::new();

	Shared.get_or_init(|| {
		Mutex::new(ServiceState {
			Leases: BBTreeMap::new(),
			Pending: BBTreeMap::new(),
		})
	})
}

use std::sync::{Mutex, OnceLock};

use bbtree::unsync::BBTreeMap;

use super::ServiceState::Struct as ServiceState;
