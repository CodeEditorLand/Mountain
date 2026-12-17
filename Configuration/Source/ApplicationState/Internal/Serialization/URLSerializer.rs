//! # Mountain::ApplicationState::Internal::Serialization::URLSerializer
//!
//! ## What this is
//!
//! Serde helper that serialises a `url::Url` to its JSON string representation
//! for data transfer and storage.
//!
//! ## What it refuses
//!
//! - Nothing at this level: serialiser errors propagate unchanged.

use serde::Serializer;
use url::Url;

use crate::dev_log;

/// Serializes a URL to a JSON string value.
/// # Arguments
/// * `URLInstance` - The URL to serialize
/// * `SerializerInstance` - The serde serializer instance
/// # Returns
/// Result containing the serialized string or serialization error
/// # Behavior
/// - Converts URL to its string representation
/// - Uses the serializer to create a JSON string value
pub fn Fn<S>(
	URLInstance:&Url,

	SerializerInstance:S,
) -> Result<S::Ok, S::Error>
where
	S: Serializer, {
	let url_string = URLInstance.as_str();

	dev_log!("ipc", "[URLSerializer] Serializing URL: {}", url_string);

	SerializerInstance.serialize_str(url_string)
}
