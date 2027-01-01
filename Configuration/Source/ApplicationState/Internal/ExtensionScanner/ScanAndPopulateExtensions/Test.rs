//! # ExtensionScanner::ScanAndPopulateExtensions::Test: scan install regression tests
//!
//! ## Contract
//!
//! - `install_scanned_populates_state_without_logging`: a scanned/cached map
//!   must land in `ScannedExtensions` even when no `dev_log!` tag is enabled.
//! - `Supplement_Does_Not_Load_Configuration`: the background user-extension
//!   supplement updates extension state only; it must not trigger the
//!   configuration merge, whose defaults come from the generated model.

/// The install used to live inside a `dev_log!` argument tuple; with `Trace`
/// unset the macro evaluates no arguments, so the cache hit left the state
/// empty. `InstallScanned` runs the state update unconditionally.
#[test]
fn install_scanned_populates_state_without_logging() {

	let State =
		crate::ApplicationState::State::ExtensionState::State::ExtensionStateStateRow::default(
		);

	let Description = crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO::CreateMinimal(
		serde_json::json!({ "value": "vscode.bat" }),

		"bat".to_string(),

		"10.0.0".to_string(),

		"vscode".to_string(),
	)
	.unwrap();

	let mut Map = BBTreeMap::new();

	Map.insert("vscode.bat".to_string(), Description);

	// `InstallScanned` is async in both modes so the reactor-backed `SetAll`
	// can be awaited; the default-mode body installs synchronously.
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	let (Installed, StateCount) =
		Runtime.block_on(async { super::InstallScanned(&State, Map).await });

	assert_eq!(Installed, 1);

	assert_eq!(StateCount, 1);

	assert!(State.ScannedExtensions.Contains("vscode.bat"));
}

/// Configuration defaults come from the generated model, never from
/// `ScannedExtensions`, so a late user-extension supplement must not re-run
/// the configuration merge.
#[test]
fn Supplement_Does_Not_Load_Configuration() {

	let Source = include_str!("../ScanAndPopulateExtensions.rs");

	assert!(
		!Source.contains("Loading::Load::Fn::Fn"),

		"extension scan must not trigger a configuration re-merge"
	);
}

use bbtree::unsync::BBTreeMap;
