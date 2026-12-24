//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::GetServiceInfo: getServiceInfo
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: `grove:getServiceInfo`: stored
//!   registration or the Grove placeholder.
//!
//! ## Limits
//!
//! - An unknown or swept id answers the placeholder registration, not an
//!   error; only a missing payload/service id is refused.

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::Payload;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Registry;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::ServiceId;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::SweepExpired;

/// `grove:getServiceInfo`: stored registration or the Grove placeholder.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let Some(Payload) = Payload::Fn(Arguments) else {
		return Err("missing getServiceInfo payload".to_string());
	};

	let Some(Service_ID) = ServiceId::Fn(&Payload) else {
		return Err("getServiceInfo payload requires serviceId".to_string());
	};

	let Stored = Registry::Fn().lock().ok().and_then(|mut Services| {
		SweepExpired::Fn(&mut Services);

		Services.get(&Service_ID).map(|Entry| Entry.Registration.clone())
	});

	Ok(Stored.unwrap_or_else(|| {
		json!({
			"capabilities": [],
			"endpoint": "",
			"metadata": null,
			"name": Service_ID,
			"service_type": "ExtensionHost",
			"version": "unknown",
		})
	}))
}
