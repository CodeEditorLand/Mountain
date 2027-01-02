//! # LibraryMountain::IPC::WindServiceAdapters::WindEnvironmentService::GetUserDataPath: reads the `USER_DATA_PATH` environment variable

impl WindServiceAdaptersWindEnvironmentService {
	/// Reads the `USER_DATA_PATH` environment variable.
	///
	/// # Errors
	///
	/// Returns the `std::env::VarError` text when `USER_DATA_PATH` is
	/// missing or not valid Unicode.
	pub async fn GetUserDataPath(&self) -> Result<String, String> {
		if let Some(Directory) = crate::CLI::LaunchOverrides::Get()
			.ProfileDirs
			.UserDataDir
			.as_ref()
		{
			return Ok(Directory.to_string_lossy().into_owned());
		}

		Hosted::Environment::Read::OS("USER_DATA_PATH")
			.ok_or(std::env::VarError::NotPresent)
			.and_then(|Each| {
				Each.into_string().map_err(std::env::VarError::NotUnicode)
			})
			.map_err(|Error| Error.to_string())
	}
}

use super::*;
