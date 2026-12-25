//! # ExtensionScanner::ScanAndPopulateExtensions::Test: scan install regression tests
//!
//! ## Contract
//!
//! - `install_scanned_populates_state_without_logging`: a scanned/cached map
//!   must land in `ScannedExtensions` even when no `dev_log!` tag is enabled.

/// The install used to live inside a `dev_log!` argument tuple; with `Trace`
/// unset the macro evaluates no arguments, so the cache hit left the state
/// empty. `InstallScanned` runs the state update unconditionally.
#[test]
fn install_scanned_populates_state_without_logging() {
	let State =
		crate::ApplicationState::State::ExtensionState::State::Struct::default(
		);

	let Description = crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct::CreateMinimal(
		serde_json::json!({ "value": "vscode.bat" }),

		"bat".to_string(),

		"10.0.0".to_string(),

		"vscode".to_string(),
	)
	.unwrap();

	let mut Map = std::collections::HashMap::new();

	Map.insert("vscode.bat".to_string(), Description);

	let (Installed, StateCount) = super::InstallScanned(&State, Map);

	assert_eq!(Installed, 1);

	assert_eq!(StateCount, 1);

	assert!(State.ScannedExtensions.Contains("vscode.bat"));
}
