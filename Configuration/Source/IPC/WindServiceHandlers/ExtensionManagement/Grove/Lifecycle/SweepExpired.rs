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
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(Services:&mut BTreeMap<String, Registered::Struct>) {
	let Now = NowMs::Fn();

	Services.retain(|_, Entry| {
		Now.saturating_sub(Entry.Last_Seen) <= ServiceTTLMs::Const
	});
}

use std::collections::BTreeMap;

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::NowMs;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Registered;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::ServiceTTLMs;
