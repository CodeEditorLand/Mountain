//! # LibraryMountain::IPC::WindServiceAdapters::WindEnvironmentService::GetAppRoot: reads the `APP_ROOT` environment variable

impl WindServiceAdaptersWindEnvironmentService {
	/// Reads the `APP_ROOT` environment variable.
	///
	/// # Errors
	///
	/// Returns the `std::env::VarError` text when `APP_ROOT` is missing or
	/// not valid Unicode.
	pub async fn GetAppRoot(&self) -> Result<String, String> {
		Hosted::Environment::Read::OS("APP_ROOT")
			.ok_or(std::env::VarError::NotPresent)
			.and_then(|Each| {
				Each.into_string().map_err(std::env::VarError::NotUnicode)
			})
			.map_err(|Error| Error.to_string())
	}
}

use super::*;
