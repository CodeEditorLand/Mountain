//! # LibraryMountain::IPC::WindServiceHandlers::Native::KeyboardLayout::Read_InputSource::Fn: Read_InputSource

/// Reads the current input source id (macOS) or layout name (other OSes).
pub fn Fn() -> String {

	if cfg!(target_os = "macos") {
		if let Ok(Output) =
			crate::ProcessManagement::HiddenCommand::Std("defaults")
				.args([
					"read",

					"com.apple.HIToolbox",

					"AppleCurrentKeyboardLayoutInputSourceID",
				])
				.output()

		{
			if Output.status.success() {
				let Text =
					String::from_utf8_lossy(&Output.stdout).trim().to_string();

				if !Text.is_empty() {
					return Text;
				}
			}
		}
	}

	std::env::var("XKB_DEFAULT_LAYOUT").unwrap_or_default()
}

use serde_json::{Value, json};
