//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::GetAllServices: getAllServices
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: `grove:getAllServices`: every stored
//!   registration as a JSON array.
//!
//! ## Limits
//!
//! - Refuses a poisoned registry lock; ignores any payload.

/// `grove:getAllServices`: every stored registration.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn() -> Result<Value, String> {
	let Ok(mut Services) = Registry::Fn().lock() else {
		return Err("grove registry lock poisoned".to_string());
	};

	SweepExpired::Fn(&mut Services);

	let List:Vec<Value> =
		Services.values().map(|Entry| Entry.Registration.clone()).collect();

	Ok(json!(List))
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Registry;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::SweepExpired;
