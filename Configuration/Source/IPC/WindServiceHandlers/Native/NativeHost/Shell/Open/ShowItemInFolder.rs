//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::ShowItemInFolder: reveals a path
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: reads a path from
//!   argument 0, verifies it exists, and reveals it with `open -R` (macOS),
//!   `explorer /select,` (Windows) or the first successful of `nautilus`,
//!   `dolphin`, `thunar`, `pcmanfm`, `nemo` (Linux); returns `true`.
//! - Refuses a missing argument, a non-string path or a nonexistent path when
//!   `Err` carries the message (mechanism: `ok_or` and `M!(Guard(...))`).
//! - Refuses a platform command failure when `Err` carries the command or
//!   stderr text (mechanism: `Result` and `M!(Guard(...))`).
//!
//! ## Limits
//!
//! - `RunTime` is not used.
//! - On Linux, a file manager that spawns but exits non-zero does not record an
//!   error; only spawn failures fail the guard, so all non-zero exits can still
//!   answer `true`.
//! - Does not fall back between platforms.

/// Reveals argument 0's path in the platform file manager.
///
/// # Errors
///
/// Returns `Err` for a missing, non-string or nonexistent path, or when the
/// platform command fails to spawn or exits unsuccessfully.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let path_str = Arguments
		.get(0)
		.ok_or("Missing file path".to_string())?
		.as_str()
		.ok_or("File path must be a string".to_string())?;

	dev_log!("vfs", "showInFolder: {}", path_str);

	let path = std::path::PathBuf::from(path_str);

	M!(Guard(path.exists(), format!("Path does not exist: {}", path_str)));

	#[cfg(target_os = "macos")]
	{
		let result = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("open").With_Arguments([
				String::from("-R"),
				path.to_string_lossy().to_string(),
			]),
			&Hosted::Process::Cancellation::New(),
		)
		.map_err(|Error| {
			format!("Failed to execute open command: {}", Error)
		})?;

		M!(Guard(
			result.Success,
			format!("Failed to show item in folder: {}", result.Stderr.Text())
		));
	}

	#[cfg(target_os = "windows")]
	{
		let result = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("explorer").With_Arguments([
				String::from("/select,"),
				path.to_string_lossy().to_string(),
			]),
			&Hosted::Process::Cancellation::New(),
		)
		.map_err(|Error| {
			format!("Failed to execute explorer command: {}", Error)
		})?;

		M!(Guard(
			result.Success,
			format!("Failed to show item in folder: {}", result.Stderr.Text())
		));
	}

	#[cfg(target_os = "linux")]
	{
		let file_managers =
			["nautilus", "dolphin", "thunar", "pcmanfm", "nemo"];

		let mut last_error = String::new();

		for manager in file_managers.iter() {
			match Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New(*manager)
					.With_Arguments([path.to_string_lossy().to_string()]),
				&Hosted::Process::Cancellation::New(),
			) {
				Ok(output) if output.Success => {
					dev_log!("lifecycle", "opened with {}", manager);

					break;
				},

				Err(e) => {
					last_error = e.to_string();

					continue;
				},

				_ => continue,
			}
		}

		M!(Guard(
			last_error.is_empty(),
			format!(
				"Failed to show item in folder with any file manager: {}",
				last_error
			)
		));
	}

	dev_log!("vfs", "showed in folder: {}", path_str);

	Ok(Value::Bool(true))
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
