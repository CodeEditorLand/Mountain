//! # LibraryMountain::Binary::Main::Entry::Test: boot prelude and deferred diagnostic contract
//!
//! ## Contract
//!
//! - Proves the boot prelude (`Parse::Run::Fn`) no longer selects the keyring
//!   store or builds the feature availability report, the setup hook
//!   (`Setup::Fn`) no longer runs the Tauri security drift check, and the
//!   one-time `RunEvent::Ready` startup hooks in `Run::Fn` own both deferred
//!   diagnostics while preserving the drift warning.
//! - Proves the Secret provider selects the keyring default store on first use
//!   before every keyring entry creation, and the TLS certificate manager
//!   shares that first-use owner instead of relying on a boot selection.

/// Reads an authored source file relative to the Mountain package root.
fn Read(Relative:&str) -> String {

	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(Relative);

	std::fs::read_to_string(&Path)
		.unwrap_or_else(|Error| panic!("read {}: {Error}", Path.display()))
}

/// Returns the source slice from `Start` up to (excluding) `End`.
fn Between<'a>(Source:&'a str, Start:&str, End:&str) -> &'a str {

	let Begin = Source.find(Start).unwrap_or_else(|| panic!("missing {Start}"));

	let Tail = &Source[Begin..];

	let Finish =
		Tail.find(End).unwrap_or_else(|| panic!("missing {End} after {Start}"));

	&Tail[..Finish]
}

/// The boot prelude must not touch the keyring or build the feature report.
#[test]
fn BootPreludeDefersKeyringSelectionAndFeatureSummary() {

	let Prelude = Read("Configuration/Source/Binary/Main/Entry/Parse/Run.rs");

	assert!(
		!Prelude.contains("store_status"),

		"boot prelude must not select the keyring store"
	);

	assert!(
		!Prelude.contains("FeatureAvailability::Summary"),

		"boot prelude must not build the feature availability report"
	);
}

/// The setup hook defers the security drift check to the Ready diagnostics.
#[test]
fn SetupHookDefersTauriSecurityToReadyDiagnostics() {

	let Setup = Read("Configuration/Source/Binary/Main/Entry/Setup.rs");

	assert!(
		!Setup.contains("TauriSecurity::Fn"),

		"setup hook must not run the Tauri security drift check"
	);

	let Ready = Read("Configuration/Source/Binary/Main/Entry/Run.rs");

	let ReadyArm = Ready
		.find("RunEvent::Ready =>")
		.map(|Start| &Ready[Start..])
		.expect("RunEvent::Ready arm");

	let GateAt = ReadyArm
		.find("if !StartupLogged.swap(true, Ordering::SeqCst)")
		.expect("one-time startup gate");

	let SummaryAt = ReadyArm
		.find("FeatureAvailability::Summary::Fn()")
		.expect("feature availability summary call");

	let SecurityAt = ReadyArm
		.find("TauriSecurity::Fn(")
		.expect("Tauri security drift check call");

	assert!(
		GateAt < SummaryAt,

		"RunEvent::Ready must log the feature availability summary inside \
		 the one-time startup gate"
	);

	assert!(
		SummaryAt < SecurityAt,

		"RunEvent::Ready must run the Tauri security drift check after the \
		 feature availability summary"
	);

	assert!(
		ReadyArm[SecurityAt..].contains("warn: [TauriSecurity] {}"),

		"RunEvent::Ready must preserve the Tauri security drift warning"
	);
}

/// Every secret operation selects the store before creating a keyring entry.
#[test]
fn SecretProviderSelectsKeyringStoreBeforeEveryEntryCreation() {

	let Provider =
		Read("Configuration/Source/Environment/Language/SecretProvider.rs");

	let Ensure = Read(
		"Configuration/Source/Environment/Language/SecretProvider/\
		 EnsureKeyringStore.rs",
	);

	assert!(
		Ensure.contains("keyring::Entry::store_status()"),

		"first-use owner must select the platform keyring store"
	);

	assert!(
		Ensure.contains("Once::new()"),

		"first-use owner must announce the selection once"
	);

	for (Method, Next) in [
		("GetSecret", "StoreSecret"),

		("StoreSecret", "DeleteSecret"),

		("DeleteSecret", "GetSecretKeys"),
	] {
		let Body = Between(
			&Provider,

			&format!("async fn {Method}("),

			&format!("async fn {Next}("),
		);

		let EnsureAt =
			Body.find("EnsureKeyringStore::Fn();").unwrap_or_else(|| {
				panic!("{Method} must call the first-use owner")
			});

		let EntryAt = Body
			.find("Entry::new(")
			.unwrap_or_else(|| panic!("{Method} must create a keyring entry"));

		assert!(
			EnsureAt < EntryAt,

			"{Method} must select the store before creating an entry"
		);
	}
}

/// The TLS certificate manager shares the same keyring first-use owner.
#[test]
fn CertificateManagerSharesKeyringFirstUseOwner() {

	for File in ["LoadCAFromKeyring.rs", "SaveCAToKeyring.rs"] {
		let Source = Read(&format!(
			"Configuration/Source/Binary/Build/Support/CertificateManager/\
			 CertificateManager/Lifecycle/{File}"
		));

		let EnsureAt = Source
			.find("EnsureKeyringStore::Fn();")
			.unwrap_or_else(|| panic!("{File} must call the first-use owner"));

		let EntryAt = Source
			.find("Entry::new(")
			.unwrap_or_else(|| panic!("{File} must create a keyring entry"));

		assert!(
			EnsureAt < EntryAt,

			"{File} must select the store before creating an entry"
		);
	}
}

use std::path::PathBuf;
