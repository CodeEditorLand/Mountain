//! # TrackTest::Derivation::Findings::ReportsTheFindingsItCanProve: Asserts the named findings, the closed finding-kind set and the unchecked stat atoms.

/// Asserts the named findings, the closed finding-kind set, no shadowing and
/// the two unchecked stat atoms.
#[test]
fn Fn() {

	let Model = Model();

	let Named = |Domain:&str, Subject:&str| {
		Model
			.Finding
			.iter()
			.any(|Each| Each.Domain == Domain && Each.Subject == Subject)
	};

	// FileSystem's claims now include the three folded aliases and every one
	// of them has a handler arm; the former `Unimplemented` findings are gone.
	assert!(!Named("FileSystem", "openDocument"));

	assert!(!Named("FileSystem", "readFile"));

	assert!(!Named("FileSystem", "stat"));

	// FileWatcher's claims (`Watch`, `Unwatch`, `WatchStatus`, `Register`,
	// `Unregister`, `watch`, `unwatch`) are all handled by the domain; the
	// former gap removed its `Unimplemented` findings.
	assert!(!Named("FileWatcher", "FileWatcher.Watch"));

	// Workspace's predicate now claims `window.revealRange`, so its handler is
	// no longer unclaimed.
	assert!(!Named("Workspace", "window.revealRange"));

	// Handlers whose names no claims-table predicate accepts remain the
	// `Unclaimed` findings.
	assert!(Named("Terminal", "setEnvironmentVariableCollection"));

	assert!(Named("StatusBar", "setStatusBarText"));

	assert!(Named("WindowUI", "dispose"));

	assert!(Named("WindowUI", "show"));

	// SCM's claims now include `git.openChange` and `git.openFile`, so neither
	// is reported as an unclaimed handler.
	assert!(!Named("SCM", "git.openChange"));

	assert!(!Named("SCM", "git.openFile"));

	for Each in &Model.Finding {
		assert!(
			Each.Kind == "Unimplemented"
				|| Each.Kind == "Unclaimed"
				|| Each.Kind == "NoLocalCheckObserved"
				|| Each.Kind == "Shadowed"
				|| Each.Kind == "Unresolved",

			"unknown finding kind: {}",

			Each.Kind
		);
	}

	let Reachability:Vec<String> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "Shadowed" || Each.Kind == "Unresolved")
		.map(|Each| format!("{}:{}:{}", Each.Kind, Each.Domain, Each.Subject))
		.collect();

	assert!(Reachability.is_empty(), "{Reachability:#?}");

	let Unchecked:Vec<&str> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "NoLocalCheckObserved")
		.map(|Each| Each.Subject.as_str())
		.collect();

	assert_eq!(Unchecked, vec!["NativeIPC", "CocoonRPC"]);
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
