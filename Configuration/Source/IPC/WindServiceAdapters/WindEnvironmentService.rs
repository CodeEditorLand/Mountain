//! # Mountain::IPC::WindServiceAdapters::WindEnvironmentService
//!
//! ## What this is
//!
//! Wind-shaped environment-variable accessor reading `APP_ROOT` and
//! `USER_DATA_PATH` from the process env so Wind's desktop bootstrap stays
//! agnostic to the Tauri side.
//!
//! ## What it refuses
//!
//! - Missing variables: returned as `Err(String)` from `GetAppRoot` /
//!   `GetUserDataPath`.

pub struct Struct {}

impl Struct {
	pub fn new() -> Self { Self {} }

	pub async fn GetAppRoot(&self) -> Result<String, String> {
		M!(std::env::var("APP_ROOT") |> Text)
	}

	pub async fn GetUserDataPath(&self) -> Result<String, String> {
		M!(std::env::var("USER_DATA_PATH") |> Text)
	}
}
