//! # ExtensionManagement::Scanner::Scan::Policy::HasCustomExtensionScanPath::Test: override detection

/// No launch override and no environment key keeps the default cache path.
#[test]
fn default_launch_has_no_custom_scan_path() {
	assert!(!super::Detect(
		false, false, false, false, false, false, false
	));
}

/// Each individual override signal marks the launch as custom.
#[test]
fn every_override_signal_marks_the_scan_paths_custom() {
	// `--extensions-dir`
	assert!(super::Detect(true, false, false, false, false, false, false));

	// `--extensionDevelopmentPath`
	assert!(super::Detect(false, true, false, false, false, false, false));

	// `Lodge`
	assert!(super::Detect(false, false, true, false, false, false, false));

	// `Probe`
	assert!(super::Detect(false, false, false, true, false, false, false));

	// `Extend` with a non-empty segment
	assert!(super::Detect(false, false, false, false, true, false, false));

	// `Ship`
	assert!(super::Detect(false, false, false, false, false, true, false));

	// `Skip=1`
	assert!(super::Detect(false, false, false, false, false, false, true));
}
