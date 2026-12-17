//! # Mountain::ApplicationState::Internal::Serialization::URLDeserializer
//!
//! ## What this is
//!
//! Serde helper that deserialises a JSON string into a `url::Url` for data
//! transfer and storage.
//!
//! ## What it refuses
//!
//! - Unparseable URL strings: custom deserialisation errors.

use serde::{Deserializer, de::Deserialize};
use url::Url;

use crate::dev_log;

/// Deserializes a JSON string value to a URL.
/// # Arguments
/// * `DeserializerInstance` - The serde deserializer instance
/// # Returns
/// Result containing the parsed URL or deserialization error
/// # Behavior
/// - Deserializes a string value
/// - Parses the string as a URL
/// - Returns parse error as custom deserialization error
pub fn Fn<'de, D>(DeserializerInstance:D) -> Result<Url, D::Error>
where
	D: Deserializer<'de>, {
	let string_value = String::deserialize(DeserializerInstance)?;

	dev_log!("ipc", "[URLDeserializer] Deserializing URL: {}", string_value);

	Url::parse(&string_value).map_err(serde::de::Error::custom)
}
