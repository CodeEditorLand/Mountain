//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Registry: service table
//!
//! ## Contract
//!
//! - `Fn() -> &'static Mutex<BTreeMap<String, Registered::Struct>>`:
//!   process-wide Grove service registry keyed by `service_id`.
//!
//! ## Limits
//!
//! - In-memory only; initialized once.

/// Process-wide Grove service registry keyed by `service_id`.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn()

-> &'static Mutex<BTreeMap<String, Registered::Struct>> {

	static Services:OnceLock<Mutex<BTreeMap<String, Registered::Struct>>> =
		OnceLock::new();

	Services.get_or_init(|| Mutex::new(BTreeMap::new()))
}

use std::{
	collections::BTreeMap,
	sync::{Mutex, OnceLock},
};

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Registered;
