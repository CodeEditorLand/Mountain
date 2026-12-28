//! # LibraryMountain::Tables::TauriSecurity::Test: static allowlist and drift tests
//!
//! ## Contract
//!
//! - Proves the generated tables satisfy the invariants the binary searches
//!   rely on, that lookups are exact and case-sensitive, and that the
//!   generated-vs-live comparison reports missing, extra and CSP drift.

use super::{
	ALLOWED_COMMANDS,
	CSP,
	Csp_Directive,
	Is_Allowed_Command,
	Is_Granted_Permission,
	PERMISSIONS,
	Verify,
};

/// Every generated command is found by the binary search, and unknown or
/// differently-cased names are rejected.
#[test]
fn AllowedCommandsBinarySearchIsExact() {

	assert!(
		ALLOWED_COMMANDS.windows(2).all(|Pair| Pair[0] < Pair[1]),

		"ALLOWED_COMMANDS must stay strictly ascending"
	);

	for &Name in super::Active_Allowed_Commands() {
		assert!(Is_Allowed_Command(Name), "generated command {Name} missing");
	}

	assert!(!Is_Allowed_Command(""));

	assert!(!Is_Allowed_Command("NotARealMountainCommand"));

	assert!(!Is_Allowed_Command("Debugreplresult"));

	assert!(!Is_Allowed_Command("DebugREPLResult "));

	assert!(!Is_Allowed_Command("MountainIPCInvo"));
}

/// Every generated permission is found by the binary search; unknown names
/// and near-misses are rejected.
#[test]
fn GrantedPermissionsBinarySearchIsExact() {

	assert!(
		PERMISSIONS.windows(2).all(|Pair| Pair[0] < Pair[1]),

		"PERMISSIONS must stay strictly ascending"
	);

	for &Permission in super::Active_Permissions() {
		assert!(
			Is_Granted_Permission(Permission),

			"generated permission {Permission} missing"
		);
	}

	assert!(!Is_Granted_Permission(""));

	assert!(!Is_Granted_Permission("core:event:allow-emit "));

	assert!(!Is_Granted_Permission("core:process:allow-exit"));

	assert!(!Is_Granted_Permission("DEFAULT"));
}

/// Every generated CSP directive resolves to its generated value; unknown
/// directives return `None`.
#[test]
fn CspDirectiveLookupIsExact() {

	for &(Name, Value) in super::Active_Csp() {
		assert_eq!(Csp_Directive(Name), Some(Value));
	}

	assert_eq!(Csp_Directive(""), None);

	assert_eq!(Csp_Directive("not-a-real-directive"), None);

	assert_eq!(Csp_Directive("CONNECT-SRC"), None);
}

/// Matching static and live allowlists produce a clean drift report.
#[test]
fn CommandsCleanWhenStaticAndLiveAgree() {

	let Static = ["Alpha", "Beta", "Gamma"];

	let Live =
		vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()];

	let Drift = Verify::Commands(&Static, &Live);

	assert!(Drift.Is_Clean());

	assert!(Drift.Missing_From_ACL.is_empty());

	assert!(Drift.Extra_In_ACL.is_empty());
}

/// Static-only commands are reported as missing from the ACL; ACL-only
/// commands are reported as extra.
#[test]
fn CommandsReportMissingAndExtra() {

	let Static = ["Alpha", "Gamma"];

	let Live = vec!["Beta".to_string(), "Gamma".to_string()];

	let Drift = Verify::Commands(&Static, &Live);

	assert!(!Drift.Is_Clean());

	assert_eq!(Drift.Missing_From_ACL, vec!["Alpha".to_string()]);

	assert_eq!(Drift.Extra_In_ACL, vec!["Beta".to_string()]);
}

/// CSP comparison reports value mismatches and directives present on only one
/// side, and is clean for identical pairs.
#[test]
fn CspReportsValueAndMembershipDrift() {

	let Generated = [
		("connect-src", "'self' ipc:"),

		("script-src", "'self'"),

		("style-src", "'self' 'unsafe-inline'"),
	];

	let Clean = vec![
		("connect-src".to_string(), "'self' ipc:".to_string()),

		("script-src".to_string(), "'self'".to_string()),

		("style-src".to_string(), "'self' 'unsafe-inline'".to_string()),
	];

	assert!(Verify::Csp(&Generated, &Clean).is_empty());

	let Drifted = vec![
		("connect-src".to_string(), "'self' ipc: https:".to_string()),

		("script-src".to_string(), "'self'".to_string()),

		("img-src".to_string(), "'self' data:".to_string()),
	];

	let Mismatches = Verify::Csp(&Generated, &Drifted);

	assert_eq!(Mismatches.len(), 3);

	assert!(Mismatches.iter().any(|Row| Row.starts_with("connect-src:")));

	assert!(Mismatches.iter().any(|Row| Row.starts_with("style-src:")));

	assert!(Mismatches.iter().any(|Row| Row.starts_with("img-src:")));

	// An absent embedded CSP reports every generated directive as missing.
	assert_eq!(Verify::Csp(&Generated, &[]).len(), Generated.len());
}

/// The summary is bounded and names every drift category.
#[test]
fn DriftSummaryIsBounded() {

	let Many = (0..20).map(|Index| format!("Command{Index}")).collect();

	let Drift = Verify::Drift {
		Missing_From_ACL:Many,

		Extra_In_ACL:vec!["Extra".to_string()],

		Missing_Feature_Commands:vec!["DebugREPLResult".to_string()],

		Csp_Mismatches:vec!["script-src: differs".to_string()],
	};

	let Summary = Drift.Summary();

	assert!(Summary.contains("(+8 more)"));

	assert!(Summary.contains("Extra"));

	assert!(Summary.contains("DebugREPLResult"));

	assert!(Summary.contains("script-src: differs"));
}
