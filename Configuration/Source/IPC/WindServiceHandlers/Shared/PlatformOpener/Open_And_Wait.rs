//! # LibraryMountain::IPC::WindServiceHandlers::Shared::PlatformOpener::Open_And_Wait::Fn: Open_And_Wait

/// Opens `URI` with the platform opener and checks the exit status.
pub fn Fn(URI:&str) -> Result<(), String> {

	#[cfg(target_os = "macos")]
	{
		let result = crate::ProcessManagement::HiddenCommand::Std("open")
			.arg(URI)
			.output()
			.map_err(|Error| {
				format!("Failed to execute open command: {}", Error)
			})?;

		if !result.status.success() {
			return Err(format!(
				"Failed to open URL: {}",

				String::from_utf8_lossy(&result.stderr)
			));
		}
	}

	#[cfg(target_os = "windows")]
	{
		let result = crate::ProcessManagement::HiddenCommand::Std("cmd")
			.args(["/c", "start", URI])
			.output()
			.map_err(|Error| {
				format!("Failed to execute start command: {}", Error)
			})?;

		if !result.status.success() {
			return Err(format!(
				"Failed to open URL: {}",

				String::from_utf8_lossy(&result.stderr)
			));
		}
	}

	#[cfg(target_os = "linux")]
	{
		let handlers = ["xdg-open", "gnome-open", "kde-open", "x-www-browser"];

		let mut last_error = String::new();

		let mut opened = false;

		for handler in handlers.iter() {
			match crate::ProcessManagement::HiddenCommand::Std(handler)
				.arg(URI)
				.output()

			{
				Ok(output) if output.status.success() => {
					dev_log!("lifecycle", "opened with {}", handler);

					opened = true;

					break;
				},

				Err(Error) => {
					last_error = Error.to_string();
				},

				_ => {},
			}
		}

		if !opened && !last_error.is_empty() {
			return Err(format!(
				"Failed to open URL with any handler: {}",

				last_error
			));
		}
	}

	Ok(())
}

use crate::dev_log;
