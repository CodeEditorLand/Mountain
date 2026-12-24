impl Struct {

	/// Reads the `APP_ROOT` environment variable.
	///
	/// # Errors
	///
	/// Returns the `std::env::var` error stringified when `APP_ROOT` is
	/// missing or not valid Unicode.
	pub async fn GetAppRoot(&self) -> Result<String, String> {
		M!(std::env::var("APP_ROOT") |> Text)
	}
}

use super::*;
