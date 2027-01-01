//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Registry: service table
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<BBTreeMap<String,
//!   Registered::LifecycleRegistered>>`: process-wide Grove service registry
//!   keyed by `service_id`.
//!
//! ## Limits
//!
//! - In-memory only; initialized once.

/// Process-wide Grove service registry keyed by `service_id`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn()
-> &'static Mutex<BBTreeMap<String, Registered::LifecycleRegistered>> {
	static Services: OnceLock<
		Mutex<BBTreeMap<String, Registered::LifecycleRegistered>>,
	> = OnceLock::new();

	Services.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::sync::{Mutex, OnceLock};

use bbtree::unsync::BBTreeMap;

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Registered;
