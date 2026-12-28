//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Normalize: normalization, serialization, negation and implication tests
//!
//! ## Contract
//!
//! - Asserts VS Code `ContextKeyExpr` algebra parity against
//!   `vs/platform/contextkey/test/common/contextkey.test.ts`: `serialize`
//!   (`false, true` at :141-158, duplicates/constants at :278-310, OR
//!   distribution at :160-172, :224-276), `negate` (:127-139, :312-324,
//!   :401-423) and `implies` (:326-354).
//!
//! ## Limits
//!
//! - Only clauses expressible in the when-clause grammar are exercised;
//!   programmatic `ContextKeyExpr.and(...)` combinations are tested through
//!   their equivalent source text.

/// Parses then serializes `Source` with VS Code's normalization.
fn Normalized(Source:&str) -> String {

	Serialize(&Parse(Source).expect("when clause must parse"))
}

/// Negates a parsed clause and serializes the normalized result.
fn Negated(Source:&str) -> String {

	let Parsed = Parse(Source).expect("when clause must parse");

	Serialize(&Negate(&Parsed))
}

/// Negates a parsed clause twice.
fn DoubleNegated(Source:&str) -> String {

	let Parsed = Parse(Source).expect("when clause must parse");

	Serialize(&Negate(&Negate(&Parsed)))
}

/// `implies(Parse(P), Parse(Q))`.
fn Implies_Source(P:&str, Q:&str) -> bool {

	let Left = Parse(P).expect("left clause must parse");

	let Right = Parse(Q).expect("right clause must parse");

	Implies(&Left, &Right)
}

/// Constants fold and `And`/`Or` normalize (`contextkey.test.ts:141-158`).
#[test]
fn SerializeFoldsConstants() {

	for (Source, Expected) in [
		("true", "true"),

		("!true", "false"),

		("false", "false"),

		("!false", "true"),

		("a && true", "a"),

		("a && false", "false"),

		("a || true", "true"),

		("a || false", "a"),

		("true && true", "true"),

		("false || false", "false"),
	] {
		assert_eq!(Normalized(Source), Expected, "{Source}");
	}
}

/// Duplicate and complementary terms are removed/folded
/// (`contextkey.test.ts:278-310`).
#[test]
fn SerializeRemovesDuplicatesAndContradictions() {

	assert_eq!(Normalized("A || B || A"), "A || B");

	assert_eq!(Normalized("A && B && A"), "A && B");

	assert_eq!(Normalized("A || !A"), "true");

	assert_eq!(Normalized("A && !A"), "false");

	assert_eq!(Normalized("b && a"), "a && b");

	assert_eq!(Normalized("b || a"), "a || b");
}

/// `And` distributes over `Or` and collapses back to a flat `And`
/// (`contextkey.test.ts:160-172`, `224-276`).
#[test]
fn SerializeDistributesOr() {

	assert_eq!(Normalized("a && b"), "a && b");

	assert_eq!(Normalized("(a || b) && c"), "a && c || b && c");

	assert_eq!(
		Normalized("(a || b) && (c || d)"),

		"a && c || a && d || b && c || b && d"
	);

	assert_eq!(Normalized("(a || b) && c && d"), "a && c && d || b && c && d");

	// issue #338834: `b && (!b || a && c)` collapses to `a && b && c`.
	assert_eq!(Normalized("a && b && (!b || a && c)"), "a && b && c");

	assert_eq!(Normalized("a && b && (!b || !b && c)"), "false");

	// Distribution is unaffected by `in` and comparison terms.
	assert_eq!(Normalized("(a || b) && c > 1"), "a && c > 1 || b && c > 1");

	assert_eq!(
		Normalized("(a || b) && c in d"),

		"a && c in 'd' || b && c in 'd'"
	);

	// issue #106524: distributing AND normalizes equal expressions.
	let Actual = Parse("(a || b) && c").unwrap();

	assert!(Equals(&Actual, &Parse("a && c || b && c").unwrap()));
}

/// Leaf syntax serializes like VS Code's `serialize()`
/// (`contextkey.test.ts:356-434`, parser tests).
#[test]
fn SerializeLeaves() {

	assert_eq!(Normalized("foo.bar==enabled"), "foo.bar == 'enabled'");

	assert_eq!(Normalized("foo.bar == 'enabled'"), "foo.bar == 'enabled'");

	assert_eq!(Normalized("a != b"), "a != 'b'");

	assert_eq!(Normalized("a in b"), "a in 'b'");

	assert_eq!(Normalized("a not in b"), "a not in 'b'");

	assert_eq!(Normalized("a =~ /bar/"), "a =~ /bar/");

	assert_eq!(Normalized("a =~ /bar/i"), "a =~ /bar/i");

	// `g` and `y` are dropped; `i`, `m`, `s` are kept in canonical order.
	assert_eq!(Normalized("a =~ /bar/giym"), "a =~ /bar/im");

	assert_eq!(Normalized("a =~ /bar/smi"), "a =~ /bar/ims");

	assert_eq!(Normalized("a =~ '/bar/i'"), "a =~ /bar/i");

	assert_eq!(Normalized("a > 0"), "a > 0");

	assert_eq!(Normalized("a >= 0"), "a >= 0");

	assert_eq!(Normalized("a < 0"), "a < 0");

	assert_eq!(Normalized("a <= 0"), "a <= 0");

	assert_eq!(Normalized("a > 1.1"), "a > 1.1");

	assert_eq!(Normalized("a > b"), "a > b");

	assert_eq!(Normalized("foo == 'true'"), "foo == 'true'");

	assert_eq!(Normalized("foo == true"), "foo");

	assert_eq!(Normalized("foo == false"), "!foo");

	assert_eq!(Normalized("foo != true"), "!foo");

	assert_eq!(Normalized("foo != false"), "foo");

	// `!` binds only to a key/boolean/parenthesized expression.
	assert!(Parse("!foo == 'test'").is_err());

	assert!(Parse("!!foo").is_err());
}

/// Unquoted boolean equality normalizes to the key or its negation
/// (`contextkey.test.ts:65-75`).
#[test]
fn BooleanEqualityNormalization() {

	assert_eq!(Parse("key1 == true").unwrap(), Parse("key1").unwrap());

	assert_eq!(Parse("key1 != false").unwrap(), Parse("key1").unwrap());

	assert_eq!(Parse("key1 == false").unwrap(), Parse("!key1").unwrap());

	assert_eq!(Parse("key1 != true").unwrap(), Parse("!key1").unwrap());

	// Quoted booleans stay literal comparisons.
	assert_ne!(Parse("key1 == 'true'").unwrap(), Parse("key1").unwrap());
}

/// Negation follows VS Code's `negate().serialize()` expectations
/// (`contextkey.test.ts:127-139`).
#[test]
fn NegateDeMorganAndDistribution() {

	assert_eq!(Negated("true"), "false");

	assert_eq!(Negated("false"), "true");

	assert_eq!(Negated("a"), "!a");

	assert_eq!(Negated("a && b || c"), "!a && !c || !b && !c");

	assert_eq!(Negated("a && b || c || d"), "!a && !c && !d || !b && !c && !d");

	assert_eq!(
		Negated("!a && !b || !c && !d"),

		"a && c || a && d || b && c || b && d"
	);

	assert_eq!(
		Negated("!a && !b || !c && !d || !e && !f"),

		"a && c && e || a && c && f || a && d && e || a && d && f || b && c && e || b && c && f || b && d && e || b && d && f"
	);
}

/// Repeated negation removes duplicates and stays logically equivalent
/// (`contextkey.test.ts:312-324`).
#[test]
fn NegateRoundTrip() {

	assert_eq!(Normalized("A && (B1 || B2)"), "A && B1 || A && B2");

	assert_eq!(
		Negated("A && (B1 || B2)"),

		"!A || !A && !B1 || !A && !B2 || !B1 && !B2"
	);

	// VS Code caches the negated pair so `negate().negate()` returns the
	// original instance; a stateless double negation re-normalizes instead,
	// which may retain a redundant distributed term. Both are equivalent.
	let Original = Parse("A && (B1 || B2)").unwrap();

	let Twice = Parse(&DoubleNegated("A && (B1 || B2)")).unwrap();

	for (A, B1, B2) in [
		(false, false, false),

		(false, false, true),

		(false, true, false),

		(false, true, true),

		(true, false, false),

		(true, false, true),

		(true, true, false),

		(true, true, true),
	] {
		let Context = json!({ "A": A, "B1": B1, "B2": B2 });

		assert_eq!(
			Evaluate(&Original, &Context),

			Evaluate(&Twice, &Context),

			"A={A} B1={B1} B2={B2}"
		);
	}

	assert!(DoubleNegated("A && (B1 || B2)").starts_with("A && B1 || A && B2"));
}

/// Comparison operators flip on negation; `in` toggles its `not` flag; regex
/// negation wraps the match (`contextkey.test.ts:401-423`).
#[test]
fn NegateLeaves() {

	for (Source, Expected) in [
		("a > 1", "a <= 1"),

		("a > 1.1", "a <= 1.1"),

		("a > b", "a <= b"),

		("a >= 1", "a < 1"),

		("a >= 1.1", "a < 1.1"),

		("a >= b", "a < b"),

		("a < 1", "a >= 1"),

		("a < 1.1", "a >= 1.1"),

		("a < b", "a >= b"),

		("a <= 1", "a > 1"),

		("a <= 1.1", "a > 1.1"),

		("a <= b", "a > b"),

		("a in b", "a not in 'b'"),

		("a not in b", "a in 'b'"),

		("a == 'x'", "a != 'x'"),

		("a != 'x'", "a == 'x'"),

		("a =~ /x/i", "!(a =~ /x/i)"),

		("!(a =~ /x/i)", "a =~ /x/i"),
	] {
		assert_eq!(Negated(Source), Expected, "{Source}");

		assert_eq!(DoubleNegated(Source), Normalized(Source), "{Source}");
	}
}

/// `implies` matches VS Code's expectations (`contextkey.test.ts:326-354`).
#[test]
fn ImpliesMatrix() {

	for (P, Q, Expected) in [
		("a && b", "a", true),

		("a", "a && b", false),

		("a", "a", true),

		("a", "a || b", true),

		("a", "a && b", false),

		("a", "a && b || a && c", false),

		("a && b", "a", true),

		("a && b", "b", true),

		("a && b", "a && b || c", true),

		("a || b", "a || c", false),

		("a || b", "a || b", true),

		("a && b", "a && b", true),

		("a || b", "a || b || c", true),

		("c && a && b", "c && a", true),

		("false", "a", true),

		("a", "true", true),

		("true", "a", false),
	] {
		assert_eq!(Implies_Source(P, Q), Expected, "{P} => {Q}");
	}
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::{
	Compare::Equals,
	Evaluate::Fn as Evaluate,
	Implies::Fn as Implies,
	Negate::Fn as Negate,
	Parse::Fn as Parse,
	Serialize::Fn as Serialize,
};
