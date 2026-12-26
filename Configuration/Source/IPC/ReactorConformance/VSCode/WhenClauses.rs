//! # LibraryMountain::IPC::ReactorConformance::VSCode::WhenClauses: VS Code when-clause evaluation oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::WhenClauses`.
//! - Exercises
//!   `VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::
//!   deserialize::Evaluate::EvaluateClause::Fn` against expectations copied
//!   from `Dependency/Microsoft/Dependency/Editor/src/vs/platform/contextkey/
//!   test/common/contextkey.test.ts` (cited per check).
//! - Every check uses a fresh JSON context snapshot; no reactor feature is
//!   required.
//!
//! ## Limits
//!
//! - Only clause evaluation is asserted. `ContextKeyExpr` serialization,
//!   `negate`, `implies`, boolean distribution and key-expression
//!   normalization/specificity are separate helpers and are not part of this
//!   suite.
//! - Key names containing `<` or `>` (`contextkey.test.ts:425-434`, issue
//!   #111899) are not supported by Mountain's tokenizer and are not asserted.
//! - Regex flags other than `i`, non-literal operands and array/object literal
//!   operands are not supported. A regex on a missing key evaluates to `false`
//!   in Mountain, while VS Code's `RegExp.test(undefined)` coerces the missing
//!   value to `"undefined"`; that divergence is not asserted.
//! - The Windows case-insensitive file-URI membership branches
//!   (`contextkey.test.ts:188-199`, `:216-221`) are not asserted because
//!   Mountain compares membership values case-sensitively.
//! - An absent clause is enabled and an unparseable clause is disabled; only
//!   the upstream expression cases are asserted here.

use Reactor::Conformance::{Check, Suite};

use serde_json::{Value, json};

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;

use super::Check::Fn as Verify;

/// Builds the `VSCode::WhenClauses` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::WhenClauses";

	let Evaluate = "VSCode::WhenClauses::Evaluate";

	let Membership = "VSCode::WhenClauses::Membership";

	let Comparisons = "VSCode::WhenClauses::Comparisons";

	let mut Checks:Vec<Check> = Vec::new();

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

	Suite::new("VSCode::WhenClauses", Family, Checks)
}
