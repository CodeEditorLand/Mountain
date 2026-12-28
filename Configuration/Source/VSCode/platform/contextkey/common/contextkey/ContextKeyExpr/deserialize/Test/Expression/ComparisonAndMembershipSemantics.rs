//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Expression::ComparisonAndMembershipSemantics: VS Code equality, membership, regex and comparison semantics
//!
//! ## Contract
//!
//! - Asserts VS Code evaluation parity from
//!   `vs/platform/contextkey/test/common/contextkey.test.ts` (`evaluate`
//!   :77-125, `ContextKeyInExpr`/`ContextKeyNotInExpr` :174-222, numeric
//!   comparisons :356-399) and `parser.test.ts` for quoting, key characters,
//!   regex character classes and parse errors.
//!
//! ## Limits
//!
//! - Windows-only case-insensitive `file:///` membership is covered by the
//!   vendored tests on Windows; the assertions here are platform-independent.

/// `==`/`!=` use JavaScript loose equality (`contextkey.test.ts:77-125`).
#[test]
fn LooseEquality() {

	let Context = json!({
		"flag": true,
		"list": [5],
		"nothing": null,
		"num": 5,
		"off": false,
		"text": "5"
	});

	// Missing keys are `undefined` and equal no string literal.
	assert!(!EvaluateClause(Some("missing == 'undefined'"), &Context));

	assert!(!EvaluateClause(Some("missing == ''"), &Context));

	assert!(!EvaluateClause(Some("missing == 'false'"), &Context));

	assert!(EvaluateClause(Some("missing != 'x'"), &Context));

	// Explicit null equals no string literal.
	assert!(!EvaluateClause(Some("nothing == 'null'"), &Context));

	assert!(!EvaluateClause(Some("nothing == ''"), &Context));

	assert!(EvaluateClause(Some("nothing != 'null'"), &Context));

	// Numbers coerce the literal with Number().
	assert!(EvaluateClause(Some("num == '5'"), &Context));

	assert!(EvaluateClause(Some("num == '5.0'"), &Context));

	assert!(EvaluateClause(Some("num == '05'"), &Context));

	assert!(!EvaluateClause(Some("num == '5x'"), &Context));

	assert!(!EvaluateClause(Some("num == 'x'"), &Context));

	// Booleans coerce to 1/0.
	assert!(EvaluateClause(Some("flag == '1'"), &Context));

	assert!(!EvaluateClause(Some("flag == 'true'"), &Context));

	assert!(EvaluateClause(Some("off == '0'"), &Context));

	assert!(EvaluateClause(Some("off == ''"), &Context));

	assert!(!EvaluateClause(Some("off == 'false'"), &Context));

	// Arrays/objects compare by their String() form.
	assert!(EvaluateClause(Some("list == '5'"), &Context));

	assert!(!EvaluateClause(Some("list == '5.0'"), &Context));

	assert!(EvaluateClause(Some("text == '5'"), &Context));

	// Unquoted boolean equality normalizes to truthiness, quoted stays literal.
	assert!(EvaluateClause(Some("flag == true"), &Context));

	assert!(!EvaluateClause(Some("flag == 'true'"), &Context));

	assert!(EvaluateClause(Some("off == false"), &Context));

	assert!(EvaluateClause(Some("flag != false"), &Context));

	assert!(EvaluateClause(Some("off != true"), &Context));
}

/// `in`/`not in` use strict membership over arrays/objects; strings and
/// missing sources never match (`contextkey.test.ts:174-222`).
#[test]
fn StrictMembership() {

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

	// A string source is not searched by VS Code.
	assert!(!EvaluateClause(Some("a in s"), &Context));

	assert!(EvaluateClause(Some("a not in s"), &Context));

	// Object lookup requires a string item and checks own-property presence,
	// not truthiness.
	assert!(EvaluateClause(Some("item in o"), &Context));

	assert!(!EvaluateClause(Some("item not in o"), &Context));

	assert!(!EvaluateClause(Some("flag in obj"), &Context));

	assert!(EvaluateClause(Some("item in arrstr"), &Context));

	assert!(!EvaluateClause(Some("missing in p"), &Context));

	assert!(!EvaluateClause(Some("prototype in p"), &Context));

	// A missing item key never falls back to the key's own name.
	let Map_Context = json!({ "o": { "ghost": true } });

	assert!(!EvaluateClause(Some("ghost in o"), &Map_Context));

	assert!(EvaluateClause(Some("ghost not in o"), &Map_Context));

	// Quoted list key.
	let Quoted_Context = json!({ "item": "x", "list": ["x"] });

	assert!(EvaluateClause(Some("item in 'list'"), &Quoted_Context));

	// Missing source.
	assert!(!EvaluateClause(Some("a in nowhere"), &Context));

	assert!(EvaluateClause(Some("a not in nowhere"), &Context));
}

/// `=~` tests `String(value)`; missing keys test `"undefined"`, `null` tests
/// `"null"`, arrays/objects use their JavaScript string form; `m`/`s` flags
/// are honoured.
#[test]
fn RegexSubjectAndFlags() {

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

	// `/` inside a character class does not close the regex literal.
	let Slash = json!({ "path": "a/b" });

	assert!(EvaluateClause(Some("path =~ /a[/]b/"), &Slash));
}

/// `<`/`<=`/`>`/`>=` compare `parseFloat(value)` with a numeric operand and
/// are always false for a non-numeric operand (`contextkey.test.ts:356-423`).
#[test]
fn NumericComparisonsAndTextOperands() {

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

	// parseFloat parses the numeric prefix.
	assert!(EvaluateClause(Some("trailing > 1"), &Context));

	// parseFloat(true) is NaN; parseFloat([3]) is 3.
	assert!(!EvaluateClause(Some("flag > 0"), &Context));

	assert!(EvaluateClause(Some("list > 2"), &Context));

	// Negative operands and negative values.
	assert!(EvaluateClause(Some("neg < -2"), &Context));

	assert!(!EvaluateClause(Some("neg > -2"), &Context));

	assert!(EvaluateClause(Some("num >= -2"), &Context));

	assert!(!EvaluateClause(Some("num < -2"), &Context));

	// Non-numeric operand: parses, serializes and negates but is always false.
	assert!(!EvaluateClause(Some("word > b"), &Context));

	assert!(!EvaluateClause(Some("word <= b"), &Context));

	assert!(!EvaluateClause(Some("word > b"), &json!({ "word": 5 })));

	assert!(EvaluateClause(Some("word =~ /b/"), &Context));
}

/// Scanner/parser parity: double quotes stay in values, key characters
/// include `<`/`>`, empty right-hand values are allowed, triple equality is
/// accepted and invalid `!` placements are parse errors
/// (`parser.test.ts:85-226`).
#[test]
fn ScannerAndParserQuirks() {

	// Double quotes are part of the value, not delimiters.
	assert!(EvaluateClause(
		Some("debugState == \"stopped\""),

		&json!({ "debugState": "\"stopped\"" })
	));

	assert!(!EvaluateClause(
		Some("debugState == \"stopped\""),

		&json!({ "debugState": "stopped" })
	));

	// Keys may contain `<`, `>`, `-`, `.`, `:`.
	assert!(EvaluateClause(
		Some("vim.use<C-r> == 1"),

		&json!({ "vim.use<C-r>": 1 })
	));

	assert!(EvaluateClause(
		Some("cmake:enableFullFeatureSet"),

		&json!({ "cmake:enableFullFeatureSet": true })
	));

	// `foo == ` compares against the empty string.
	assert!(EvaluateClause(Some("foo == "), &json!({ "foo": "" })));

	assert!(!EvaluateClause(Some("foo == "), &json!({ "foo": "x" })));

	// Triple equality is accepted like `==`/`!=`.
	let Numbers = json!({ "a": 5 });

	assert!(EvaluateClause(Some("a === 5"), &Numbers));

	assert!(EvaluateClause(Some("a !== 6"), &Numbers));

	assert!(!EvaluateClause(Some("a !== '5'"), &json!({ "a": 5 })));

	// Invalid clauses deactivate the guarded item.
	for Invalid in [
		"!foo == 'test'",

		"!!foo",

		"!foo && in bar",

		"foo && in bar",

		"foo && 'bar",

		"foo && && bar",

		"a & b",
	] {
		assert!(!EvaluateClause(Some(Invalid), &Numbers), "{Invalid}");
	}
}

use serde_json::json;

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::EvaluateClause::Fn as EvaluateClause;
