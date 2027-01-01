//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::NormalizeRegistration: registration normalisation
//!
//! ## Contract
//!
//! - `Fn(Raw) -> Result<Value, String>`: normalises a `ServiceRegistration`
//!   object into the Grove wire shape.
//!
//! ## Limits
//!
//! - Refuses a non-object registration, an empty name, a non-string capability
//!   entry and a non-array capabilities field.

/// Normalises a `ServiceRegistration` object into the Grove wire shape.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(
	Raw: &Value,
) -> Result<Value, String> {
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

	let Service_Type = NormalizeServiceType::Fn(Object.get("service_type"))?;

	let Version =
		Object.get("version").and_then(Value::as_str).unwrap_or("").to_string();

	let Capabilities: Vec<String> = match Object.get("capabilities") {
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

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::NormalizeServiceType;
