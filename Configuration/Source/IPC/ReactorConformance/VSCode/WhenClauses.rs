//! # LibraryMountain::IPC::ReactorConformance::VSCode::WhenClauses: VS Code when-clause evaluation oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::WhenClauses`.
//! - Exercises
//!   `VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::
//!   deserialize::{Evaluate::EvaluateClause::Fn, Parse::Fn, Serialize::Fn,
//!   Negate::Fn, Implies::Fn, Normalize::Fn, Compare::Equals}` against
//!   expectations copied from `Dependency/Microsoft/Dependency/Editor/src/vs/
//!   platform/contextkey/test/common/contextkey.test.ts` and the evaluation
//!   semantics in `vs/platform/contextkey/common/contextkey.ts` (cited per
//!   check).
//! - Every check uses a fresh JSON context snapshot; no reactor feature is
//!   required.
//!
//! ## Limits
//!
//! - Evaluation, `serialize`, `negate`, `implies` and normalization are
//!   asserted. `Key::SpecificityOf` and `Key::NormalizeKeyExpression` are
//!   keybinding helpers and are not part of this suite; neither are
//!   programmatic `ContextKeyExpr.and/or` combinations except through their
//!   equivalent when-clause source text.
//! - Regex flags other than `i`/`m`/`s` are dropped (`g`/`y`/`u` have no
//!   Rust-regex equivalent), backreferences and look-around do not compile, and
//!   array/object literal operands are not expressible in the clause grammar.
//!   Constant platform keys are not substituted at parse time; they evaluate
//!   against the context snapshot.
//! - The Windows case-insensitive file-URI membership branches
//!   (`contextkey.test.ts:188-199`, `:216-221`) are asserted only on Windows
//!   (the helper's own branch is `cfg(windows)`); other platforms report
//!   `Unsupported` for that check.
//! - An absent clause is enabled and an unparseable clause is disabled; only
//!   the upstream expression cases are asserted here.

use Reactor::Conformance::{Check, Suite};

use serde_json::{Value, json};

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::{
	Compare::Equals as ExprEquals,
	Contract::WhenExpression::Enum as WhenExpression,
	Evaluate::EvaluateClause::Fn as EvaluateClause,
	Implies::Fn as Implies,
	Negate::Fn as Negate,
	Normalize::Fn as Normalize,
	Parse::Fn as Parse,
	Serialize::Fn as Serialize,
};

use super::Check::{Fn as Verify, Windows_Only};

/// Builds the `VSCode::WhenClauses` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::WhenClauses";

	let Evaluate = "VSCode::WhenClauses::Evaluate";

	let Membership = "VSCode::WhenClauses::Membership";

	let Comparisons = "VSCode::WhenClauses::Comparisons";

	let Serialize_Surface = "VSCode::WhenClauses::Serialize";

	let Negate_Surface = "VSCode::WhenClauses::Negate";

	let Implies_Surface = "VSCode::WhenClauses::Implies";

	let Normalize_Surface = "VSCode::WhenClauses::Normalize";

	let mut Checks:Vec<Check> = Vec::new();

	let Normalized = |Source:&str| -> String {
		Serialize(&Parse(Source).expect("when clause must parse"))
	};

	let Negated = |Source:&str| -> String {
		let Parsed = Parse(Source).expect("when clause must parse");

		Serialize(&Negate(&Parsed))
	};

	let Implies_Source = |P:&str, Q:&str| -> bool {
		let Left = Parse(P).expect("left clause must parse");

		let Right = Parse(Q).expect("right clause must parse");

		Implies(&Left, &Right)
	};

	// Oracle: contextkey.test.ts:77-125 (`evaluate` / `testBatch`: bare keys
	// use JavaScript truthiness; a true key is true, a false key is false, the
	// non-empty string "5" and "d" are truthy, and the missing key z is false).
	Checks.push(Verify("bare-key-truthiness", Evaluate, Family, || {
		let Context = json!({
			"a":true,
			"b":false,
			"c":"5",
			"d":"d",
			"empty":"",
			"n":0,
			"nil":null
		});

		assert!(EvaluateClause(Some("a"), &Context));

		assert!(!EvaluateClause(Some("b"), &Context));

		assert!(EvaluateClause(Some("c"), &Context));

		assert!(EvaluateClause(Some("d"), &Context));

		assert!(!EvaluateClause(Some("z"), &Context));

		assert!(!EvaluateClause(Some("n"), &Context));

		assert!(!EvaluateClause(Some("empty"), &Context));

		assert!(!EvaluateClause(Some("nil"), &Context));
	}));

	// Oracle: contextkey.test.ts:89-110 (`testBatch` checks `== true`,
	// `!= true`, `== false`, `!= false`, `== 5`, `!= 5` and `!expr` for each
	// value, including the missing key z).
	Checks.push(Verify("equality-and-negation", Evaluate, Family, || {
		let Context = json!({ "a":true, "b":false, "c":"5", "d":"d" });

		assert!(EvaluateClause(Some("a == true"), &Context));

		assert!(!EvaluateClause(Some("a != true"), &Context));

		assert!(!EvaluateClause(Some("a == false"), &Context));

		assert!(EvaluateClause(Some("a != false"), &Context));

		assert!(!EvaluateClause(Some("b == true"), &Context));

		assert!(EvaluateClause(Some("b == false"), &Context));

		assert!(EvaluateClause(Some("b != true"), &Context));

		assert!(!EvaluateClause(Some("b != false"), &Context));

		assert!(EvaluateClause(Some("c == 5"), &Context));

		assert!(!EvaluateClause(Some("c != 5"), &Context));

		assert!(!EvaluateClause(Some("d == 5"), &Context));

		assert!(EvaluateClause(Some("d != 5"), &Context));

		assert!(!EvaluateClause(Some("!a"), &Context));

		assert!(EvaluateClause(Some("!b"), &Context));

		assert!(!EvaluateClause(Some("!c"), &Context));

		assert!(EvaluateClause(Some("!z"), &Context));

		assert!(!EvaluateClause(Some("z == true"), &Context));

		assert!(EvaluateClause(Some("z != true"), &Context));

		assert!(EvaluateClause(Some("z == false"), &Context));

		assert!(!EvaluateClause(Some("z != false"), &Context));

		assert!(!EvaluateClause(Some("z == 5"), &Context));

		assert!(EvaluateClause(Some("z != 5"), &Context));
	}));

	// Oracle: contextkey.test.ts:101-102, 117 (`=~` tests the context value
	// against the regex; `/D/i` matches `d` case-insensitively and `/e.*/`
	// does not match `d`).
	Checks.push(Verify("regex-matching", Evaluate, Family, || {
		let Context = json!({ "c":"5", "d":"d" });

		assert!(EvaluateClause(Some("d =~ /d.*/"), &Context));

		assert!(EvaluateClause(Some("d =~ /D/i"), &Context));

		assert!(!EvaluateClause(Some("d =~ /e.*/"), &Context));

		assert!(!EvaluateClause(Some("d =~ /D/"), &Context));

		assert!(EvaluateClause(Some("c =~ /5/"), &Context));
	}));

	// Oracle: contextkey.test.ts:114-124 (`a && !b`, `a && b`,
	// `a && !b && c == 5`, `b && a || a`, `a || b`, `b || b` and
	// `b && a || a && b`: `&&` binds tighter than `||` and `!` negates).
	Checks.push(Verify(
		"boolean-operators-and-precedence",
		Evaluate,
		Family,
		|| {
			let Context = json!({ "a":true, "b":false, "c":"5", "d":"d" });

			assert!(EvaluateClause(Some("a && !b"), &Context));

			assert!(!EvaluateClause(Some("a && b"), &Context));

			assert!(EvaluateClause(Some("a && !b && c == 5"), &Context));

			assert!(EvaluateClause(Some("b && a || a"), &Context));

			assert!(EvaluateClause(Some("a || b"), &Context));

			assert!(!EvaluateClause(Some("b || b"), &Context));

			assert!(!EvaluateClause(Some("b && a || a && b"), &Context));
		},
	));

	// Oracle: contextkey.test.ts:174-186 (`ContextKeyInExpr`: `a in b`
	// over arrays, objects, missing/null lists and the prototype key).
	Checks.push(Verify("in-operator-membership", Membership, Family, || {
		let Expression = Some("a in b");

		assert!(EvaluateClause(Expression, &json!({ "a":3, "b":[3, 2, 1] })));

		assert!(EvaluateClause(Expression, &json!({ "a":3, "b":[1, 2, 3] })));

		assert!(!EvaluateClause(Expression, &json!({ "a":3, "b":[1, 2] })));

		assert!(!EvaluateClause(Expression, &json!({ "a":3 })));

		assert!(!EvaluateClause(Expression, &json!({ "a":3, "b":null })));

		assert!(EvaluateClause(Expression, &json!({ "a":"x", "b":["x"] })));

		assert!(!EvaluateClause(Expression, &json!({ "a":"x", "b":["y"] })));

		assert!(!EvaluateClause(Expression, &json!({ "a":"x", "b":{} })));

		assert!(EvaluateClause(
			Expression,
			&json!({ "a":"x", "b":{ "x":false } })
		));

		assert!(EvaluateClause(
			Expression,
			&json!({ "a":"x", "b":{ "x":true } })
		));

		assert!(!EvaluateClause(
			Expression,
			&json!({ "a":"prototype", "b":{} })
		));
	}));

	// Oracle: contextkey.test.ts:202-214 (`ContextKeyNotInExpr`: `a not in b`
	// is the complement of membership for arrays, objects, missing/null lists
	// and the prototype key).
	Checks.push(Verify(
		"not-in-operator-membership",
		Membership,
		Family,
		|| {
			let Expression = Some("a not in b");

			assert!(!EvaluateClause(
				Expression,
				&json!({ "a":3, "b":[3, 2, 1] })
			));

			assert!(!EvaluateClause(
				Expression,
				&json!({ "a":3, "b":[1, 2, 3] })
			));

			assert!(EvaluateClause(Expression, &json!({ "a":3, "b":[1, 2] })));

			assert!(EvaluateClause(Expression, &json!({ "a":3 })));

			assert!(EvaluateClause(Expression, &json!({ "a":3, "b":null })));

			assert!(!EvaluateClause(
				Expression,
				&json!({ "a":"x", "b":["x"] })
			));

			assert!(EvaluateClause(Expression, &json!({ "a":"x", "b":["y"] })));

			assert!(EvaluateClause(Expression, &json!({ "a":"x", "b":{} })));

			assert!(!EvaluateClause(
				Expression,
				&json!({ "a":"x", "b":{ "x":false } })
			));

			assert!(!EvaluateClause(
				Expression,
				&json!({ "a":"x", "b":{ "x":true } })
			));

			assert!(EvaluateClause(
				Expression,
				&json!({ "a":"prototype", "b":{} })
			));
		},
	));

	// Oracle: contextkey.test.ts:356-399 (`Greater, GreaterEquals, Smaller,
	// SmallerEquals evaluate`: numeric and numeric-string comparisons, decimal
	// operands, non-numeric values and missing keys).
	Checks.push(Verify("numeric-comparisons", Comparisons, Family, || {
		assert!(!EvaluateClause(Some("a > 1"), &json!({})));

		assert!(!EvaluateClause(Some("a > 1"), &json!({ "a":0 })));

		assert!(!EvaluateClause(Some("a > 1"), &json!({ "a":1 })));

		assert!(EvaluateClause(Some("a > 1"), &json!({ "a":2 })));

		assert!(!EvaluateClause(Some("a > 1"), &json!({ "a":"0" })));

		assert!(!EvaluateClause(Some("a > 1"), &json!({ "a":"1" })));

		assert!(EvaluateClause(Some("a > 1"), &json!({ "a":"2" })));

		assert!(!EvaluateClause(Some("a > 1"), &json!({ "a":"a" })));

		assert!(!EvaluateClause(Some("a > 10"), &json!({ "a":2 })));

		assert!(EvaluateClause(Some("a > 10"), &json!({ "a":11 })));

		assert!(EvaluateClause(Some("a > 10"), &json!({ "a":"11" })));

		assert!(!EvaluateClause(Some("a > 10"), &json!({ "a":"2" })));

		assert!(!EvaluateClause(Some("a > 1.1"), &json!({ "a":1 })));

		assert!(EvaluateClause(Some("a > 1.1"), &json!({ "a":2 })));

		assert!(EvaluateClause(Some("a > 1.1"), &json!({ "a":11 })));

		assert!(!EvaluateClause(Some("a > 1.1"), &json!({ "a":"1.1" })));

		assert!(EvaluateClause(Some("a > 1.1"), &json!({ "a":"2" })));

		assert!(EvaluateClause(Some("a > 1.1"), &json!({ "a":"11" })));

		assert!(!EvaluateClause(Some("a > b"), &json!({ "a":"b" })));

		assert!(!EvaluateClause(Some("a > b"), &json!({ "a":"c" })));

		assert!(!EvaluateClause(Some("a > b"), &json!({ "a":1000 })));

		assert!(!EvaluateClause(Some("a >= 2"), &json!({ "a":"1" })));

		assert!(EvaluateClause(Some("a >= 2"), &json!({ "a":"2" })));

		assert!(EvaluateClause(Some("a >= 2"), &json!({ "a":"3" })));

		assert!(EvaluateClause(Some("a < 2"), &json!({ "a":"1" })));

		assert!(!EvaluateClause(Some("a < 2"), &json!({ "a":"2" })));

		assert!(!EvaluateClause(Some("a < 2"), &json!({ "a":"3" })));

		assert!(EvaluateClause(Some("a <= 2"), &json!({ "a":"1" })));

		assert!(EvaluateClause(Some("a <= 2"), &json!({ "a":"2" })));

		assert!(!EvaluateClause(Some("a <= 2"), &json!({ "a":"3" })));
	}));

	// Oracle: contextkey.test.ts:65-75 (`normalize`: `key1 == true` and
	// `key1 != false` are equivalent to `key1`; `key1 == false` and
	// `key1 != true` are equivalent to `!key1`).
	Checks.push(Verify("true-false-normalization", Evaluate, Family, || {
		let Truthy:Value = json!({ "key1":true });

		let Missing:Value = json!({});

		for Context in [&Truthy, &Missing] {
			let Value = EvaluateClause(Some("key1"), Context);

			assert_eq!(EvaluateClause(Some("key1 == true"), Context), Value);

			assert_eq!(EvaluateClause(Some("key1 != false"), Context), Value);

			assert_eq!(EvaluateClause(Some("key1 == false"), Context), !Value);

			assert_eq!(EvaluateClause(Some("key1 != true"), Context), !Value);

			assert_eq!(EvaluateClause(Some("!key1"), Context), !Value);
		}
	}));

	// Oracle: contextkey.test.ts:141-158 (`false, true`: constants fold),
	// :278-310 (duplicate and complementary terms are removed/folded) and
	// contextkey.ts `ContextKeyAndExpr`/`ContextKeyOrExpr` normalization.
	Checks.push(Verify(
		"serialize-folds-constants-and-duplicates",
		Serialize_Surface,
		Family,
		|| {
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
				("A || B || A", "A || B"),
				("A && B && A", "A && B"),
				("A || !A", "true"),
				("A && !A", "false"),
				("b && a", "a && b"),
				("b || a", "a || b"),
			] {
				assert_eq!(Normalized(Source), Expected, "{Source}");
			}
		},
	));

	// Oracle: contextkey.test.ts:160-172 (`issue #101015: distribute OR`),
	// :224-243 (`issue #338834` collapsing OR to a flat AND), :245-255
	// (`in` and comparison terms are unaffected by distribution) and
	// :257-276 (`issue #106524` distributing AND normalizes).
	Checks.push(Verify(
		"serialize-distributes-or-over-and",
		Serialize_Surface,
		Family,
		|| {
			for (Source, Expected) in [
				("a && b", "a && b"),
				("(a || b) && c", "a && c || b && c"),
				(
					"(a || b) && (c || d)",
					"a && c || a && d || b && c || b && d",
				),
				("(a || b) && c && d", "a && c && d || b && c && d"),
				("a && b && (!b || a && c)", "a && b && c"),
				("a && b && (!b || !b && c)", "false"),
				("(a || b) && c > 1", "a && c > 1 || b && c > 1"),
				("(a || b) && c in d", "a && c in 'd' || b && c in 'd'"),
			] {
				assert_eq!(Normalized(Source), Expected, "{Source}");
			}

			let Actual = Parse("(a || b) && c").unwrap();

			let Expected = Parse("a && c || b && c").unwrap();

			assert!(ExprEquals(&Actual, &Expected));
		},
	));

	// Oracle: contextkey.test.ts:65-75 (unquoted boolean equality
	// normalizes to the key or its negation), :356-423 leaf syntax
	// (`==`, `!=`, `in`, `=~`, comparisons) and the `serialize()` text from
	// contextkey.ts (for example `ContextKeyEqualsExpr.serialize` at
	// :881-883 and `ContextKeyInExpr.serialize` at :968-970).
	Checks.push(Verify(
		"serialize-leaf-syntax",
		Serialize_Surface,
		Family,
		|| {
			for (Source, Expected) in [
				("foo.bar==enabled", "foo.bar == 'enabled'"),
				("foo.bar == 'enabled'", "foo.bar == 'enabled'"),
				("a != b", "a != 'b'"),
				("a in b", "a in 'b'"),
				("a not in b", "a not in 'b'"),
				("a =~ /bar/", "a =~ /bar/"),
				("a =~ /bar/i", "a =~ /bar/i"),
				("a =~ /bar/giym", "a =~ /bar/im"),
				("a =~ /bar/smi", "a =~ /bar/ims"),
				("a =~ '/bar/i'", "a =~ /bar/i"),
				("a > 0", "a > 0"),
				("a >= 0", "a >= 0"),
				("a < 0", "a < 0"),
				("a <= 0", "a <= 0"),
				("a > 1.1", "a > 1.1"),
				("a > b", "a > b"),
				("foo == 'true'", "foo == 'true'"),
				("foo == true", "foo"),
				("foo == false", "!foo"),
				("foo != true", "!foo"),
				("foo != false", "foo"),
			] {
				assert_eq!(Normalized(Source), Expected, "{Source}");
			}

			assert!(Parse("!foo == 'test'").is_err());

			assert!(Parse("!!foo").is_err());
		},
	));

	// Oracle: contextkey.test.ts:127-139 (`negate`: constants, De Morgan
	// and distribution) and :312-324 (`Remove duplicated terms when
	// negating`).
	Checks.push(Verify(
		"negate-de-morgan-and-constants",

		Negate_Surface,

		Family,

		|| {
			for (Source, Expected) in [
				("true", "false"),
				("false", "true"),
				("a", "!a"),
				("a && b || c", "!a && !c || !b && !c"),
				("a && b || c || d", "!a && !c && !d || !b && !c && !d"),
				(
					"!a && !b || !c && !d",

					"a && c || a && d || b && c || b && d"
				),
				(
					"!a && !b || !c && !d || !e && !f",

					"a && c && e || a && c && f || a && d && e || a && d && f || b && c && e || b && c && f || b && d && e || b && d && f"
				),
				(
					"A && (B1 || B2)",

					"!A || !A && !B1 || !A && !B2 || !B1 && !B2"
				),
			] {
				assert_eq!(Negated(Source), Expected, "{Source}");
			}
		},
	));

	// Oracle: contextkey.test.ts:401-423 (comparison operators flip on
	// negation) and `negate()` of the `in`, equality and regex leaves from
	// contextkey.ts:893-898, :980-985, :1504-1509.
	Checks.push(Verify(
		"negate-leaf-operators",
		Negate_Surface,
		Family,
		|| {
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
			}
		},
	));

	// Oracle: contextkey.test.ts:326-354 (`implies` matrix) plus
	// contextkey.ts:2130-2169 (`false` implies anything and anything
	// implies `true`).
	Checks.push(Verify("implies-matrix", Implies_Surface, Family, || {
		for (P, Q, Expected) in [
			("a && b", "a", true),
			("a", "a && b", false),
			("a", "a", true),
			("a", "a || b", true),
			("a", "a && b", false),
			("a", "a && b || a && c", false),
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
	}));

	// Oracle: contextkey.test.ts:65-75 (`normalize`: unquoted boolean
	// equality is equivalent to the key/negation), :257-276 (`issue
	// #106524` distributing AND normalizes) and :278-310 (duplicate and
	// complementary terms), against `contextkey.ts` `ContextKeyAndExpr` /
	// `ContextKeyOrExpr` constructors. `Normalize::Fn` is exercised directly
	// on unnormalized expression trees and through `Parse::Fn`.
	Checks.push(Verify(
		"normalize-folds-sorts-and-distributes",
		Normalize_Surface,
		Family,
		|| {
			assert_eq!(Parse("key1 == true").unwrap(), Parse("key1").unwrap());

			assert_eq!(Parse("key1 != false").unwrap(), Parse("key1").unwrap());

			assert_eq!(
				Parse("key1 == false").unwrap(),
				Parse("!key1").unwrap()
			);

			assert_eq!(Parse("key1 != true").unwrap(), Parse("!key1").unwrap());

			assert_ne!(
				Parse("key1 == 'true'").unwrap(),
				Parse("key1").unwrap()
			);

			let Actual = Parse("(a || b) && c").unwrap();

			let Expected = Parse("a && c || b && c").unwrap();

			assert!(ExprEquals(&Actual, &Expected));

			let Sorted = Normalize(WhenExpression::And(vec![
				WhenExpression::Defined("b".to_string()),
				WhenExpression::True,
				WhenExpression::Defined("a".to_string()),
				WhenExpression::Defined("b".to_string()),
			]));

			assert_eq!(Serialize(&Sorted), "a && b");

			let Flattened = Normalize(WhenExpression::And(vec![
				WhenExpression::And(vec![
					WhenExpression::Defined("b".to_string()),
					WhenExpression::Defined("c".to_string()),
				]),
				WhenExpression::Defined("a".to_string()),
			]));

			assert_eq!(Serialize(&Flattened), "a && b && c");

			let DeMorgan = Normalize(WhenExpression::Not(Box::new(
				WhenExpression::And(vec![
					WhenExpression::Defined("a".to_string()),
					WhenExpression::Defined("b".to_string()),
				]),
			)));

			assert_eq!(Serialize(&DeMorgan), "!a || !b");

			let Tautology = Normalize(WhenExpression::Or(vec![
				WhenExpression::Defined("A".to_string()),
				WhenExpression::Not(Box::new(WhenExpression::Defined(
					"A".to_string(),
				))),
			]));

			assert_eq!(Serialize(&Tautology), "true");

			let Contradiction = Normalize(WhenExpression::And(vec![
				WhenExpression::Defined("A".to_string()),
				WhenExpression::Not(Box::new(WhenExpression::Defined(
					"A".to_string(),
				))),
			]));

			assert_eq!(Serialize(&Contradiction), "false");
		},
	));

	// Oracle: contextkey.ts:934-966 (`ContextKeyInExpr.evaluate`: arrays use
	// strict `includes`, object lookup requires a string item and tests
	// own-property presence, string/missing sources never match) and
	// :1023-1025 (`ContextKeyNotInExpr.evaluate` is the complement).
	Checks.push(Verify(
		"evaluate-strict-membership",
		Membership,
		Family,
		|| {
			let Context = json!({
				"a": 3,
				"arrstr": ["x"],
				"b": [3, 2, 1],
				"c": ["3"],
				"flag": true,
				"item": "x",
				"o": { "x": false },
				"obj": { "true": true },
				"p": { "missing": true },
				"s": "xyz"
			});

			assert!(EvaluateClause(Some("a in b"), &Context));

			assert!(!EvaluateClause(Some("a in c"), &Context));

			assert!(EvaluateClause(Some("a not in c"), &Context));

			assert!(!EvaluateClause(Some("a in s"), &Context));

			assert!(EvaluateClause(Some("a not in s"), &Context));

			assert!(EvaluateClause(Some("item in o"), &Context));

			assert!(!EvaluateClause(Some("item not in o"), &Context));

			assert!(!EvaluateClause(Some("flag in obj"), &Context));

			assert!(EvaluateClause(Some("item in arrstr"), &Context));

			assert!(!EvaluateClause(Some("missing in p"), &Context));

			assert!(!EvaluateClause(Some("prototype in p"), &Context));

			let Map_Context = json!({ "o": { "ghost": true } });

			assert!(!EvaluateClause(Some("ghost in o"), &Map_Context));

			assert!(EvaluateClause(Some("ghost not in o"), &Map_Context));

			let Quoted_Context = json!({ "item": "x", "list": ["x"] });

			assert!(EvaluateClause(Some("item in 'list'"), &Quoted_Context));

			assert!(!EvaluateClause(Some("a in nowhere"), &Context));

			assert!(EvaluateClause(Some("a not in nowhere"), &Context));
		},
	));

	// Oracle: contextkey.test.ts:188-199, :216-221 (on Windows, `file:///`
	// membership items compare case-insensitively in arrays and object
	// keys; non-file URIs stay case-sensitive).
	Checks.push(Windows_Only(
		"windows-file-uri-membership-is-case-insensitive",
		Membership,
		Family,
		|| {
			let Expression = Some("a in b");

			assert!(EvaluateClause(
				Expression,
				&json!({
					"a": "file:///c%3A/Users/path/file.ts",
					"b": ["file:///c%3A/users/path/file.ts"]
				})
			));

			assert!(EvaluateClause(
				Expression,
				&json!({
					"a": "file:///c%3A/users/path/file.ts",
					"b": ["file:///c%3A/Users/path/file.ts"]
				})
			));

			assert!(EvaluateClause(
				Expression,
				&json!({
					"a": "file:///c%3A/Users/path/file.ts",
					"b": { "file:///c%3A/users/path/file.ts": true }
				})
			));

			assert!(!EvaluateClause(
				Expression,
				&json!({
					"a": "git:/path/File.ts",
					"b": ["git:/path/file.ts"]
				})
			));

			assert!(EvaluateClause(
				Expression,
				&json!({
					"a": "file:///c%3A/Users/path/file.ts",
					"b": ["file:///c%3A/Users/path/file.ts"]
				})
			));

			let Not = Some("a not in b");

			assert!(!EvaluateClause(
				Not,
				&json!({
					"a": "file:///c%3A/Users/path/file.ts",
					"b": ["file:///c%3A/users/path/file.ts"]
				})
			));

			assert!(!EvaluateClause(
				Not,
				&json!({
					"a": "file:///c%3A/users/path/file.ts",
					"b": ["file:///c%3A/Users/path/file.ts"]
				})
			));

			assert!(EvaluateClause(
				Not,
				&json!({
					"a": "git:/path/File.ts",
					"b": ["git:/path/file.ts"]
				})
			));
		},
	));

	// Oracle: contextkey.ts:875-879 (`ContextKeyEqualsExpr.evaluate` uses
	// intentional `==`) and :1093-1099 (`ContextKeyNotEqualsExpr.evaluate`
	// negates it): JavaScript loose equality. Numbers/booleans coerce the
	// literal with `Number()`, arrays/objects compare their `String()` form,
	// and `null`/`undefined` equal no string literal.
	Checks.push(Verify("evaluate-loose-equality", Evaluate, Family, || {
		let Context = json!({
			"flag": true,
			"list": [5],
			"nothing": null,
			"num": 5,
			"off": false,
			"text": "5"
		});

		assert!(!EvaluateClause(Some("missing == 'undefined'"), &Context));

		assert!(!EvaluateClause(Some("missing == ''"), &Context));

		assert!(!EvaluateClause(Some("missing == 'false'"), &Context));

		assert!(EvaluateClause(Some("missing != 'x'"), &Context));

		assert!(!EvaluateClause(Some("nothing == 'null'"), &Context));

		assert!(!EvaluateClause(Some("nothing == ''"), &Context));

		assert!(EvaluateClause(Some("nothing != 'null'"), &Context));

		assert!(EvaluateClause(Some("num == '5'"), &Context));

		assert!(EvaluateClause(Some("num == '5.0'"), &Context));

		assert!(EvaluateClause(Some("num == '05'"), &Context));

		assert!(!EvaluateClause(Some("num == '5x'"), &Context));

		assert!(!EvaluateClause(Some("num == 'x'"), &Context));

		assert!(EvaluateClause(Some("flag == '1'"), &Context));

		assert!(!EvaluateClause(Some("flag == 'true'"), &Context));

		assert!(EvaluateClause(Some("off == '0'"), &Context));

		assert!(EvaluateClause(Some("off == ''"), &Context));

		assert!(!EvaluateClause(Some("off == 'false'"), &Context));

		assert!(EvaluateClause(Some("list == '5'"), &Context));

		assert!(!EvaluateClause(Some("list == '5.0'"), &Context));

		assert!(EvaluateClause(Some("text == '5'"), &Context));

		assert!(EvaluateClause(Some("flag == true"), &Context));

		assert!(!EvaluateClause(Some("flag == 'true'"), &Context));

		assert!(EvaluateClause(Some("off == false"), &Context));

		assert!(EvaluateClause(Some("flag != false"), &Context));

		assert!(EvaluateClause(Some("off != true"), &Context));
	}));

	// Oracle: contextkey.ts:1484-1487 (`ContextKeyRegexExpr.evaluate` tests
	// `RegExp.test(value)`, which coerces the subject with `String(value)`,
	// so a missing key tests `"undefined"` and `null` tests `"null"`), with
	// `m`/`s`/`i` flags from contextkey.test.ts:101-102, :117.
	Checks.push(Verify(
		"evaluate-regex-subject-and-flags",
		Evaluate,
		Family,
		|| {
			let Context = json!({
				"lines": "one\ntwo",
				"list": [1, 2],
				"nothing": null,
				"object": { "a": 1 }
			});

			assert!(EvaluateClause(Some("missing =~ /undefined/"), &Context));

			assert!(EvaluateClause(Some("nothing =~ /null/"), &Context));

			assert!(!EvaluateClause(Some("nothing =~ /undefined/"), &Context));

			assert!(EvaluateClause(Some("list =~ /^1,2$/"), &Context));

			assert!(EvaluateClause(
				Some("object =~ /^\\[object Object\\]$/"),
				&Context
			));

			assert!(EvaluateClause(Some("lines =~ /^two$/m"), &Context));

			assert!(!EvaluateClause(Some("lines =~ /^two$/"), &Context));

			assert!(EvaluateClause(Some("lines =~ /one.two/s"), &Context));

			assert!(!EvaluateClause(Some("lines =~ /one.two/"), &Context));

			let Slash = json!({ "path": "a/b" });

			assert!(EvaluateClause(Some("path =~ /a[/]b/"), &Slash));
		},
	));

	// Oracle: contextkey.test.ts:356-399 (numeric-string comparisons and
	// non-numeric values) plus contextkey.ts:1183-1194 (`withFloatOrStr`
	// keeps a non-numeric operand as text) and :1228-1233, :1291, :1351,
	// :1411 (`parseFloat(context.getValue(key))` comparisons, which are
	// `false` against a non-numeric text operand).
	Checks.push(Verify(
		"evaluate-numeric-and-text-comparisons",
		Comparisons,
		Family,
		|| {
			let Context = json!({
				"flag": true,
				"list": [3],
				"neg": -3,
				"num": 3,
				"str": "2",
				"trailing": "2abc",
				"word": "b"
			});

			assert!(EvaluateClause(Some("num > 2"), &Context));

			assert!(EvaluateClause(Some("num >= 3"), &Context));

			assert!(!EvaluateClause(Some("num < 3"), &Context));

			assert!(EvaluateClause(Some("str > 1"), &Context));

			assert!(EvaluateClause(Some("str >= 2"), &Context));

			assert!(EvaluateClause(Some("str < 2.5"), &Context));

			assert!(!EvaluateClause(Some("str <= 1.9"), &Context));

			assert!(EvaluateClause(Some("trailing > 1"), &Context));

			assert!(!EvaluateClause(Some("flag > 0"), &Context));

			assert!(EvaluateClause(Some("list > 2"), &Context));

			assert!(EvaluateClause(Some("neg < -2"), &Context));

			assert!(!EvaluateClause(Some("neg > -2"), &Context));

			assert!(EvaluateClause(Some("num >= -2"), &Context));

			assert!(!EvaluateClause(Some("num < -2"), &Context));

			assert!(!EvaluateClause(Some("word > b"), &Context));

			assert!(!EvaluateClause(Some("word <= b"), &Context));

			assert!(!EvaluateClause(Some("word > b"), &json!({ "word": 5 })));

			assert!(EvaluateClause(Some("word =~ /b/"), &Context));
		},
	));

	Suite::new("VSCode::WhenClauses", Family, Checks)
}
