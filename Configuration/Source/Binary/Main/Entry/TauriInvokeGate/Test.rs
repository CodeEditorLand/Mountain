//! # LibraryMountain::Binary::Main::Entry::TauriInvokeGate::Test: rejection text pin
//!
//! ## Contract
//!
//! - Proves the static gate's rejection text matches Tauri's release-mode ACL
//!   rejection format (`Command <name> not allowed by ACL`).

use super::Rejection_Message;

/// The rejection text is Tauri's release-mode ACL text, verbatim.
#[test]
fn RejectionMessageMatchesTauriReleaseACLText() {

	assert_eq!(
		Rejection_Message("MountainIPCInvoke"),

		"Command MountainIPCInvoke not allowed by ACL"
	);

	assert_eq!(
		Rejection_Message("NotARealCommand"),

		"Command NotARealCommand not allowed by ACL"
	);
}
