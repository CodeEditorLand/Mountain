//! # LibraryMountain::Binary::Build::Builder::WindowBuild::CdpPort: WebView2 CDP port resolution
//!
//! ## Contract
//!
//! - `Fn() -> Option<u16>`: reads `CdpPort`; unset defaults to
//!   `Common::Generated::Endpoint::WebView2CDP_DefaultPort` (9222) in debug
//!   builds and disables CDP in release builds, `0`/`off`/`false`/`disabled`/
//!   `no` disables it, `1`/`on`/`true`/`yes` selects the generated default, and
//!   a positive numeric value selects that port.
//!
//! ## Limits
//!
//! - Only controls the Windows WebView2 `--remote-debugging-port` argument;
//!   other webview backends ignore it.
//! - Does not reserve the port; WebView2 binds it and reports a conflict.

/// Returns the loopback CDP port WebView2 should expose, or `None`.
pub(super) fn Fn() -> Option<u16> {

	match Hosted::Environment::Read::String("CdpPort") {
		Some(Value) => {
			let Value = Value.trim();

			if Value.is_empty() {
				return Default_Port();
			}

			let Lower = Value.to_ascii_lowercase();

			if matches!(
				Lower.as_str(),

				"0" | "off" | "false" | "disabled" | "no"
			) {
				return None;
			}

			if matches!(Lower.as_str(), "1" | "on" | "true" | "yes") {
				return Some(DefaultPort);
			}

			match Value.parse::<u16>() {
				Ok(Port) if Port > 0 => Some(Port),

				_ => {
					log::warn!(
						"[WindowBuild] Ignoring invalid CdpPort '{}'; CDP disabled",

						Value
					);

					None
				},
			}
		},

		None => Default_Port(),
	}
}

/// Debug builds expose CDP on the conventional 9222 port by default.
fn Default_Port() -> Option<u16> {

	if cfg!(debug_assertions) { Some(DefaultPort) } else { None }
}

const DefaultPort:u16 = Common::Generated::Endpoint::WebView2CDP_DefaultPort;
