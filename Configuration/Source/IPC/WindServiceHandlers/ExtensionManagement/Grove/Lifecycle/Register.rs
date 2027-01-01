//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Register: registerService
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: `grove:registerService`: stores
//!   a new registration and assigns an id.
//!
//! ## Limits
//!
//! - Refuses a missing/malformed payload or a poisoned registry lock through
//!   the result object.

/// `grove:registerService`: stores a new registration and assigns an id.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(
	Arguments:&[Value],
) -> Result<Value, String> {

	let Some(Raw) = Payload::Fn(Arguments) else {
		return Ok(ResultOf::Fn(
			false,

			None,

			Some("missing ServiceRegistration payload".to_string()),
		));
	};

	let Registration = match NormalizeRegistration::Fn(&Raw) {
		Ok(Registration) => Registration,

		Err(Error) => return Ok(ResultOf::Fn(false, None, Some(Error))),
	};

	let Service_ID = format!("grove-{}", Hosted::Identity::UUID::Mint());

	let Ok(mut Services) = Registry::Fn().lock() else {
		return Ok(ResultOf::Fn(
			false,

			None,

			Some("grove registry lock poisoned".to_string()),
		));
	};

	SweepExpired::Fn(&mut Services);

	Services.insert(
		Service_ID.clone(),

		Registered::LifecycleRegistered {
			Last_Seen:Hosted::Time::Now_Millis::Fn(),
			Registration,
		},
	);

	Ok(ResultOf::Fn(true, Some(Service_ID), None))
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::{
	Contract::{NormalizeRegistration, Registry},
	Lifecycle::{Registered, SweepExpired},
	Query::{Payload, ResultOf},
};
