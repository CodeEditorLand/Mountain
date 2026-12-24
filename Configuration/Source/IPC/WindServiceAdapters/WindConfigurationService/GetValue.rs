use super::*;

impl Struct {

	/// Reads the value of `key` with default overrides.
	///
	/// # Errors
	///
	/// Returns the provider's error stringified when the read fails.
	pub async fn GetValue(
		&self,

		key:String,
	) -> Result<serde_json::Value, String> {
		M!(self
			.provider
			.GetConfigurationValue(
				Some(key.to_string()),

				Overrides::Struct::default(),
			)
			.await
			|> Text)
	}
}
