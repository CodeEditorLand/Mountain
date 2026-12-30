//! # TrackTest::Declaration::ReadsEffectClaimCallsThroughTheTable: Asserts `EffectClaims::Claims` and `Matches` read the claim table and a `Gate` claim is unreadable.

/// Asserts `EffectClaims::Claims` becomes `Any` of the domain's exact claims,
/// `EffectClaims::Matches` reads every claim kind, and a `Gate` claim is
/// unreadable rather than a wildcard.
#[test]
fn Fn() {
	let mut Table:Table::Type = BBTreeMap::new();

	Table.insert(
		String::from("A"),
		vec![
			(String::from("one"), String::from("Exact")),
			(String::from("two"), String::from("Exact")),
		],
	);

	Table.insert(
		String::from("B"),
		vec![
			(String::from("pre"), String::from("Prefix")),
			(String::from("suf"), String::from("Suffix")),
			(String::from("exact"), String::from("Exact")),
		],
	);

	Table.insert(
		String::from("C"),
		vec![(String::from("*"), String::from("Gate"))],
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

use bbtree::unsync::BBTreeMap;

use crate::{
	Track::{
		Declaration::Claims::Table,
		Predicate::{Enum::Type as Predicate, Forms},
	},
	TrackTest::Support::Parse::Expression::Fn as Expression,
};
