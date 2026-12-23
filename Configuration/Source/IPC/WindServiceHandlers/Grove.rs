//! # LibraryMountain::IPC::WindServiceHandlers::Grove: Grove service registry commands
//!
//! ## Contract
//!
//! - `Route(Command: &str, Arguments: &[Value]) -> Option<Result<Value,
//!   String>>`: dispatches the Grove Spine commands:
//!   - `grove:registerService`: parses a `ServiceRegistration` payload (`{name,
//!     service_type, version, endpoint, capabilities, metadata}`, as an object
//!     at `Arguments[0]` or a JSON string holding it) and answers a
//!     `ServiceRegistrationResult` (`{success, service_id, error, timestamp}`)
//!     with a fresh `service_id`;
//!   - `grove:updateService`: `{serviceId, registration}` replaces a registered
//!     service's registration;
//!   - `grove:heartbeat`: `{serviceId, timestamp?}` refreshes `last_seen`;
//!   - `grove:unregisterService`: `{serviceId}` removes the service;
//!   - `grove:getServiceInfo`: `{serviceId}` returns the stored registration or
//!     the placeholder `{name: serviceId, service_type: "ExtensionHost",
//!     version: "unknown", endpoint: "", capabilities: [], metadata: null}`;
//!   - `grove:getAllServices`: returns the JSON array of registrations;
//!   - any other `grove:*` command returns `None`.
//! - `MUST` answer every known command with a JSON value (a
//!   `ServiceRegistrationResult` with `success: false` and an `error` for an
//!   invalid payload or unknown service) - never a silent null.
//! - `MUST` normalise the registration shape so `getServiceInfo` /
//!   `getAllServices` replies deserialize into Grove's `ServiceRegistration`
//!   (`service_type` is the variant name string; numeric `0`/`1`/`2`/`99` is
//!   accepted on input).
//! - Refuses malformed payloads and unknown service ids through the result
//!   object (mechanism: `success: false` + `error`).
//!
//! ## Limits
//!
//! - In-memory registry only (process lifetime); no persistence.
//! - Heartbeats refresh `last_seen`; entries not refreshed within
//!   `ServiceTTLMs` are swept on the next registry command. `getServiceInfo`
//!   for an unknown or swept id still answers Grove's placeholder registration
//!   (the Grove client expects that shape rather than an error).
//! - `grove:getAllServices` ignores its payload and returns every registration.

use std::{
	collections::BTreeMap,
	sync::{Mutex, OnceLock},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};

/// One registered Grove service.
struct Registered {
	/// Normalised `ServiceRegistration` JSON.
	Registration:Value,

	/// Last heartbeat/update time in epoch milliseconds.
	Last_Seen:u64,
}

/// Process-wide Grove service registry keyed by `service_id`.
fn Registry() -> &'static Mutex<BTreeMap<String, Registered>> {
	static Services:OnceLock<Mutex<BTreeMap<String, Registered>>> =
		OnceLock::new();

	Services.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Epoch milliseconds.
fn Now_Ms() -> u64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Delta| Delta.as_millis() as u64)
		.unwrap_or(0)
}

/// How long a registration stays alive without a heartbeat/update before the
/// next registry command sweeps it.
const ServiceTTLMs:u64 = 5 * 60 * 1000;

/// Removes registrations whose `Last_Seen` is older than `ServiceTTLMs`.
fn Sweep_Expired(Services:&mut BTreeMap<String, Registered>) {
	let Now = Now_Ms();

	Services
		.retain(|_, Entry| Now.saturating_sub(Entry.Last_Seen) <= ServiceTTLMs);
}

/// Builds a `ServiceRegistrationResult` object.
fn Result_Of(
	Success:bool,

	Service_ID:Option<String>,

	Error:Option<String>,
) -> Value {
	json!({
		"error": Error,
		"service_id": Service_ID,
		"success": Success,
		"timestamp": Now_Ms(),
	})
}

/// Extracts the JSON payload from `Arguments[0]` (object/array or JSON string).
fn Payload(Arguments:&[Value]) -> Option<Value> {
	match Arguments.first()? {
		Value::String(Text) => serde_json::from_str(Text).ok(),

		Other @ (Value::Object(_) | Value::Array(_)) => Some(Other.clone()),

		_ => None,
	}
}

/// Extracts the required `serviceId` string from a payload object.
fn Service_Id(Payload:&Value) -> Option<String> {
	Payload
		.get("serviceId")
		.or_else(|| Payload.get("service_id"))
		.and_then(Value::as_str)
		.filter(|ID| !ID.is_empty())
		.map(str::to_string)
}

/// Normalises `service_type` (variant name string or numeric tag).
fn Normalize_Service_Type(Value:Option<&Value>) -> Result<String, String> {
	match Value {
		None | Some(Value::Null) => Ok("ExtensionHost".to_string()),

		Some(Value::String(Text)) => {
			match Text.as_str() {
				"ExtensionHost" | "Configuration" | "Logging" | "Custom" => {
					Ok(Text.clone())
				},

				Other => Err(format!("unknown service_type: {}", Other)),
			}
		},

		Some(Value::Number(Number)) => {
			match Number.as_u64() {
				Some(0) => Ok("ExtensionHost".to_string()),

				Some(1) => Ok("Configuration".to_string()),

				Some(2) => Ok("Logging".to_string()),

				Some(99) => Ok("Custom".to_string()),

				_ => Err(format!("unknown service_type: {}", Number)),
			}
		},

		_ => {
			Err("registration.service_type must be a string or number"
				.to_string())
		},
	}
}

/// Normalises a `ServiceRegistration` object into the Grove wire shape.
fn Normalize_Registration(Raw:&Value) -> Result<Value, String> {
	let Object = Raw
		.as_object()
		.ok_or_else(|| "registration must be an object".to_string())?;

	let Name = Object
		.get("name")
		.and_then(Value::as_str)
		.filter(|Name| !Name.is_empty())
		.ok_or_else(|| {
			"registration.name must be a non-empty string".to_string()
		})?
		.to_string();

	let Service_Type = Normalize_Service_Type(Object.get("service_type"))?;

	let Version =
		Object.get("version").and_then(Value::as_str).unwrap_or("").to_string();

	let Capabilities:Vec<String> = match Object.get("capabilities") {
		None | Some(Value::Null) => Vec::new(),

		Some(Value::Array(Items)) => {
			Items
				.iter()
				.map(|Item| {
					Item.as_str().map(str::to_string).ok_or_else(|| {
						"registration.capabilities must be strings".to_string()
					})
				})
				.collect::<Result<Vec<String>, String>>()?
		},

		_ => {
			return Err(
				"registration.capabilities must be an array".to_string()
			);
		},
	};

	Ok(json!({
		"capabilities": Capabilities,
		"endpoint": Object
		.get("endpoint")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string(),
		"metadata": Object.get("metadata").cloned().unwrap_or(Value::Null),
		"name": Name,
		"service_type": Service_Type,
		"version": Version,
	}))
}

/// `grove:registerService`: stores a new registration and assigns an id.
fn Register(Arguments:&[Value]) -> Result<Value, String> {
	let Some(Raw) = Payload(Arguments) else {
		return Ok(Result_Of(
			false,
			None,
			Some("missing ServiceRegistration payload".to_string()),
		));
	};

	let Registration = match Normalize_Registration(&Raw) {
		Ok(Registration) => Registration,

		Err(Error) => return Ok(Result_Of(false, None, Some(Error))),
	};

	let Service_ID = format!("grove-{}", uuid::Uuid::new_v4());

	let Ok(mut Services) = Registry().lock() else {
		return Ok(Result_Of(
			false,
			None,
			Some("grove registry lock poisoned".to_string()),
		));
	};

	Sweep_Expired(&mut Services);

	Services.insert(
		Service_ID.clone(),
		Registered { Last_Seen:Now_Ms(), Registration },
	);

	Ok(Result_Of(true, Some(Service_ID), None))
}

/// `grove:updateService`: replaces an existing service's registration.
fn Update(Arguments:&[Value]) -> Result<Value, String> {
	let Some(Payload) = Payload(Arguments) else {
		return Ok(Result_Of(
			false,
			None,
			Some("missing update payload".to_string()),
		));
	};

	let Some(Service_ID) = Service_Id(&Payload) else {
		return Ok(Result_Of(
			false,
			None,
			Some("update payload requires serviceId".to_string()),
		));
	};

	let Some(Raw) = Payload.get("registration") else {
		return Ok(Result_Of(
			false,
			Some(Service_ID),
			Some("update payload requires registration".to_string()),
		));
	};

	let Registration = match Normalize_Registration(Raw) {
		Ok(Registration) => Registration,

		Err(Error) => {
			return Ok(Result_Of(false, Some(Service_ID), Some(Error)));
		},
	};

	let Ok(mut Services) = Registry().lock() else {
		return Ok(Result_Of(
			false,
			Some(Service_ID),
			Some("grove registry lock poisoned".to_string()),
		));
	};

	Sweep_Expired(&mut Services);

	match Services.get_mut(&Service_ID) {
		Some(Entry) => {
			Entry.Registration = Registration;

			Entry.Last_Seen = Now_Ms();

			Ok(Result_Of(true, Some(Service_ID), None))
		},

		None => {
			Ok(Result_Of(
				false,
				Some(Service_ID.clone()),
				Some(format!("Unknown service: {}", Service_ID)),
			))
		},
	}
}

/// `grove:heartbeat`: refreshes a service's last-seen time.
fn Heartbeat(Arguments:&[Value]) -> Result<Value, String> {
	let Some(Payload) = Payload(Arguments) else {
		return Ok(Result_Of(
			false,
			None,
			Some("missing heartbeat payload".to_string()),
		));
	};

	let Some(Service_ID) = Service_Id(&Payload) else {
		return Ok(Result_Of(
			false,
			None,
			Some("heartbeat payload requires serviceId".to_string()),
		));
	};

	let Ok(mut Services) = Registry().lock() else {
		return Ok(Result_Of(
			false,
			Some(Service_ID),
			Some("grove registry lock poisoned".to_string()),
		));
	};

	Sweep_Expired(&mut Services);

	match Services.get_mut(&Service_ID) {
		Some(Entry) => {
			Entry.Last_Seen = Now_Ms();

			Ok(Result_Of(true, Some(Service_ID), None))
		},

		None => {
			Ok(Result_Of(
				false,
				Some(Service_ID.clone()),
				Some(format!("Unknown service: {}", Service_ID)),
			))
		},
	}
}

/// `grove:unregisterService`: removes a service.
fn Unregister(Arguments:&[Value]) -> Result<Value, String> {
	let Some(Payload) = Payload(Arguments) else {
		return Ok(Result_Of(
			false,
			None,
			Some("missing unregister payload".to_string()),
		));
	};

	let Some(Service_ID) = Service_Id(&Payload) else {
		return Ok(Result_Of(
			false,
			None,
			Some("unregister payload requires serviceId".to_string()),
		));
	};

	let Ok(mut Services) = Registry().lock() else {
		return Ok(Result_Of(
			false,
			Some(Service_ID),
			Some("grove registry lock poisoned".to_string()),
		));
	};

	Sweep_Expired(&mut Services);

	match Services.remove(&Service_ID) {
		Some(_) => Ok(Result_Of(true, Some(Service_ID), None)),

		None => {
			Ok(Result_Of(
				false,
				Some(Service_ID.clone()),
				Some(format!("Unknown service: {}", Service_ID)),
			))
		},
	}
}

/// `grove:getServiceInfo`: stored registration or the Grove placeholder.
fn Get_Service_Info(Arguments:&[Value]) -> Result<Value, String> {
	let Some(Payload) = Payload(Arguments) else {
		return Err("missing getServiceInfo payload".to_string());
	};

	let Some(Service_ID) = Service_Id(&Payload) else {
		return Err("getServiceInfo payload requires serviceId".to_string());
	};

	let Stored = Registry().lock().ok().and_then(|mut Services| {
		Sweep_Expired(&mut Services);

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

/// `grove:getAllServices`: every stored registration.
fn Get_All_Services() -> Result<Value, String> {
	let Ok(mut Services) = Registry().lock() else {
		return Err("grove registry lock poisoned".to_string());
	};

	Sweep_Expired(&mut Services);

	let List:Vec<Value> =
		Services.values().map(|Entry| Entry.Registration.clone()).collect();

	Ok(json!(List))
}

/// Dispatches one `grove:*` command, or `None` for an unknown command.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"grove:registerService" => Some(Register(Arguments)),

		"grove:updateService" => Some(Update(Arguments)),

		"grove:heartbeat" => Some(Heartbeat(Arguments)),

		"grove:unregisterService" => Some(Unregister(Arguments)),

		"grove:getServiceInfo" => Some(Get_Service_Info(Arguments)),

		"grove:getAllServices" => Some(Get_All_Services()),

		_ => None,
	}
}
