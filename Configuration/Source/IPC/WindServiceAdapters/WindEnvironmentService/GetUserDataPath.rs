impl Struct {

	/// Reads the `USER_DATA_PATH` environment variable.
	///
	/// # Errors
	///
	/// Returns the `std::env::var` error stringified when `USER_DATA_PATH` is
	/// missing or not valid Unicode.
	pub async fn GetUserDataPath(&self) -> Result<String, String> {
		if let Some(Directory) =
			crate::CLI::LaunchOverrides::Get().UserDataDir.as_ref()

		{
			return Ok(Directory.to_string_lossy().into_owned());
		}

		M!(std::env::var("USER_DATA_PATH") |> Text)
	}
}

use super::*;
