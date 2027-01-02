//! # LibraryMountain::IPC::WindServiceHandlers::Shared::PlatformOpener::Open_And_Wait::Fn: Open_And_Wait

/// Opens `URI` with the platform opener and checks the exit status.
pub fn Fn(URI: &str) -> Result<(), String> {
	#[cfg(target_os = "macos")]
	{
		let result = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("open").With_Arguments([URI]),
			&Hosted::Process::Cancellation::New(),
		)
		.map_err(|Error| {
			format!("Failed to execute open command: {}", Error)
		})?;

		if !result.Success {
			return Err(format!(
				"Failed to open URL: {}",
				result.Stderr.Text()
			));
		}
	}

	#[cfg(target_os = "windows")]
	{
		let result = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("cmd")
				.With_Arguments(["/c", "start", URI]),
			&Hosted::Process::Cancellation::New(),
		)
		.map_err(|Error| {
			format!("Failed to execute start command: {}", Error)
		})?;

		if !result.Success {
			return Err(format!(
				"Failed to open URL: {}",
				result.Stderr.Text()
			));
		}
	}

	#[cfg(target_os = "linux")]
	{
		let handlers = ["xdg-open", "gnome-open", "kde-open", "x-www-browser"];

		let mut last_error = String::new();

		let mut opened = false;

		for handler in handlers.iter() {
			match Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New(*handler)
					.With_Arguments([URI]),
				&Hosted::Process::Cancellation::New(),
			) {
				Ok(output) if output.Success => {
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
