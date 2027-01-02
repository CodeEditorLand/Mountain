//! # LibraryMountain::IPC::WindServiceHandlers::Native::KeyboardLayout::Read_InputSource::Fn: Read_InputSource

/// Reads the current input source id (macOS) or layout name (other OSes).
pub fn Fn() -> String {
	if cfg!(target_os = "macos") {
		if let Ok(Output) = Hosted::Process::Run::Block(
			&Hosted::Process::Specification::Specification::New("defaults").With_Arguments([
				"read",
				"com.apple.HIToolbox",
				"AppleCurrentKeyboardLayoutInputSourceID",
			]),
			&Hosted::Process::Cancellation::New(),
		) {
			if Output.Success {
				let Text = Output.Stdout.Text().trim().to_string();

				if !Text.is_empty() {
					return Text;
				}
			}
		}
	}

	Hosted::Environment::Read::String("XKB_DEFAULT_LAYOUT").unwrap_or_default()
}

use serde_json::{Value, json};
