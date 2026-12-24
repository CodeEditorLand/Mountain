//! # TrackTest::Declaration::ReadsEffectClaimCallsThroughTheTable: Asserts `EffectClaims::Claims` and `Matches` read the claim table and a `Gate` claim is unreadable.

/// Asserts `EffectClaims::Claims` becomes `Any` of the domain's exact claims,
/// `EffectClaims::Matches` reads every claim kind, and a `Gate` claim is
/// unreadable rather than a wildcard.
#[test]
fn Fn() {
	let Table = ClaimTable(
		"pub const Rows:&[(&str, &str, &str)] = &[(\"A\", \"one\", \"Exact\"), \
		 (\"A\", \"two\", \"Exact\"), (\"B\", \"pre\", \"Prefix\"), \
		 (\"B\", \"suf\", \"Suffix\"), (\"B\", \"exact\", \"Exact\"), \
		 (\"C\", \"*\", \"Gate\")];",
	);

	assert_eq!(
		Forms::With::Fn(
			&Expression(
				r#"crate::EffectClaims::Claims("A").contains(&MethodName)"#
			),
			&Table,
		),
		Predicate::Any(vec![
			Predicate::Exact("one".to_string()),
			Predicate::Exact("two".to_string()),
		])
	);

	assert_eq!(
		Forms::With::Fn(
			&Expression(r#"crate::EffectClaims::Matches("B", MethodName)"#),
			&Table,
		),
		Predicate::Any(vec![
			Predicate::Prefix("pre".to_string()),
			Predicate::Suffix("suf".to_string()),
			Predicate::Exact("exact".to_string()),
		])
	);

	// `Claims` is the exact-method lookup; the prefix row is not part of it.
	assert_eq!(
		Forms::With::Fn(
			&Expression(
				r#"crate::EffectClaims::Claims("B").contains(&MethodName)"#
			),
			&Table,
		),
		Predicate::Any(vec![Predicate::Exact("exact".to_string())])
	);

	assert!(matches!(
		Forms::With::Fn(
			&Expression(r#"crate::EffectClaims::Matches("C", MethodName)"#),
			&Table,
		),
		Predicate::Unsupported(_)
	));
}

use crate::TrackTest::Support::Parse::ClaimTable::Fn as ClaimTable;
use crate::TrackTest::Support::Parse::Expression::Fn as Expression;
use crate::Track::Predicate::Enum::Type as Predicate;
use crate::Track::Predicate::Forms;
use crate::Track::Declaration::Claims;
