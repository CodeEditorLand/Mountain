//! # LibraryMountain::IPC::WindServiceAdapters::WindEnvironmentService: env adapter
//!
//! ## Contract
//!
//! - `new() -> Self`: creates an empty accessor.
//! - `GetAppRoot() -> Result<String, String>`: reads `APP_ROOT` from the
//!   process environment.
//! - `GetUserDataPath() -> Result<String, String>`: reads `USER_DATA_PATH` from
//!   the process environment.
//! - Refuses a missing or non-Unicode variable as `Err(String)` (mechanism:
//!   `Result` / `Text`).
//!
//! ## Limits
//!
//! - Reads the process environment directly; does not read a configuration
//!   provider or cache values.

/// Wind-shaped environment-variable accessor.
pub struct Struct {}

impl Struct {

	/// Creates an environment accessor.
	pub fn new() -> Self { Self {} }

	/// Reads the `APP_ROOT` environment variable.
	///
	/// # Errors
	///
	/// Returns the `std::env::var` error stringified when `APP_ROOT` is
	/// missing or not valid Unicode.
	pub async fn GetAppRoot(&self) -> Result<String, String> {
		M!(std::env::var("APP_ROOT") |> Text)
	}

	/// Reads the `USER_DATA_PATH` environment variable.
	///
	/// # Errors
	///
	/// Returns the `std::env::var` error stringified when `USER_DATA_PATH` is
	/// missing or not valid Unicode.
	pub async fn GetUserDataPath(&self) -> Result<String, String> {
		M!(std::env::var("USER_DATA_PATH") |> Text)
	}
}
