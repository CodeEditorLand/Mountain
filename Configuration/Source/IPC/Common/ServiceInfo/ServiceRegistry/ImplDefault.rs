//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry::ImplDefault: build with a 60 s discovery interval

impl Default for ServiceInfoServiceRegistryRow {
	/// Build with a 60 s discovery interval.
	fn default() -> Self { Self::new(Duration::from_secs(60)) }
}

use super::*;
