//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface::Parameters::DialogOptionsOf: dialog-options deserializer
//!
//! ## Contract
//!
//! - `Fn<T>(&Value, &str) -> Option<T>`: deserializes the optional options
//!   object at positional index 0 into the DTO `T`, logging a warning and
//!   falling back to `T::default()` when the object is malformed.
//!
//! ## Limits
//!
//! - Returns `None` when argument 0 is absent or not an object.

/// Deserializes the optional options object at positional index 0 into the DTO
/// `T`, logging a warning and falling back to `T::default()` when the object
/// is malformed. Returns `None` when argument 0 is absent or not an object.
pub(crate) fn Fn<T>(Parameters: &Value, Label: &str) -> Option<T>
where
	T: serde::de::DeserializeOwned + Default, {
	let Value::Object(Object) = Parameters.get(0)? else {
		return None;
	};

	match serde_json::from_value::<T>(Value::Object(Object.clone())) {
		Ok(dto) => Some(dto),

		Err(Error) => {
			dev_log!("ipc", "warn: Failed to deserialize {}: {}", Label, Error);

			Some(T::default())
		},
	}
}

use serde_json::Value;

use crate::dev_log;
