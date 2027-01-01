//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::SweepExpired: sweep stale services
//!
//! ## Contract
//!
//! - `Fn(Services)`: removes registrations whose `Last_Seen` is older than
//!   `ServiceTTLMs::Const`.
//!
//! ## Limits
//!
//! - Mutates the passed table only.

/// Removes registrations whose `Last_Seen` is older than `ServiceTTLMs`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(
	Services:&mut BBTreeMap<String, Registered::LifecycleRegistered>,
) {

	let Now = Hosted::Time::Now_Millis::Fn();

	*Services = std::mem::take(Services)
		.into_iter()
		.filter(|(_, Entry)| {
			Now.saturating_sub(Entry.Last_Seen) <= ServiceTTLMs::Const
		})
		.collect();
}


use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::{
	Contract::ServiceTTLMs,
	Lifecycle::Registered,
};

use bbtree::unsync::BBTreeMap;
