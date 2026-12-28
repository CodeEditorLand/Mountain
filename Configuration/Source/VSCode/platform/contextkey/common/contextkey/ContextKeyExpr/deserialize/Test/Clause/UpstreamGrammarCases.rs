//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Test::Clause::UpstreamGrammarCases: upstream scanner, parser and equality cases
//!
//! ## Contract
//!
//! - Mirrors the upstream VS Code cases in
//!   `vs/platform/contextkey/test/common/scanner.test.ts`,
//!   `vs/platform/contextkey/test/common/parser.test.ts` and the `equals`
//!   ordering case in `vs/platform/contextkey/test/common/contextkey.test.ts`
//!   that are expressible through the when-clause grammar: scanner whitespace
//!   (`NoBreakSpace`), word characters (`<`, `>`, `:`, `-`), quoted regex
//!   literals, `===`/`!==`, key/value serialization, `And`/`Or` ordering and
//!   malformed-input refusal.
//!
//! ## Limits
//!
//! - The scanner is private to `Parse`; cases assert the parse/serialize result
//!   rather than individual token offsets.
//! - Programmatic `ContextKeyExpr.and(...)` combinations are expressed as
//!   equivalent source text.

/// Parses then serializes `Source` with VS Code's normalization.
fn Normalized(Source:&str) -> String {

	Serialize(&Parse(Source).expect("when clause must parse"))
}

/// Upstream scanner/parser cases normalize to VS Code's canonical text.
#[test]
fn UpstreamGrammarCases() {

	assert_eq!(Normalized(" foo"), "foo");

	assert_eq!(
		Normalized("foo || (foo =~ /bar/ && baz)"),

		"foo || baz && foo =~ /bar/"
	);

	assert_eq!(
		Normalized("foo || (foo =~ /bar/ || baz)"),

		"baz || foo || foo =~ /bar/"
	);

	assert_eq!(
		Normalized("(foo || bar) && (jee || jar)"),

		"bar && jar || bar && jee || foo && jar || foo && jee"
	);

	assert_eq!(Normalized("foo.bar==enabled"), "foo.bar == 'enabled'");

	assert_eq!(
		Normalized("foo.bar:zed==completed"),

		"foo.bar:zed == 'completed'"
	);

	assert_eq!(Normalized("a && b || c"), "c || a && b");

	assert_eq!(
		Normalized("fooBar && baz.jar && fee.bee<K-loo+1>"),

		"baz.jar && fee.bee<K-loo+1> && fooBar"
	);

	assert_eq!(
		Normalized("foo.barBaz<C-r> < 2"),

		"foo.barBaz<C-r> < 2"
	);

	assert_eq!(Normalized("foo.bar >= -1"), "foo.bar >= -1");

	assert_eq!(Normalized("foo.bar <= -1"), "foo.bar <= -1");

	// NoBreakSpace is whitespace in VS Code's scanner.
	assert_eq!(
		Normalized(
			"view == vsc-packages-activitybar-folders\u{00A0}&& \
			 vsc-packages-folders-loaded"
		),

		"vsc-packages-folders-loaded && view == \
		 'vsc-packages-activitybar-folders'"
	);

	assert_eq!(
		Normalized(
			"!cmake:hideBuildCommand && cmake:enableFullFeatureSet"
		),

		"cmake:enableFullFeatureSet && !cmake:hideBuildCommand"
	);

	assert_eq!(Normalized("!(foo && bar)"), "!bar || !foo");

	assert_eq!(
		Normalized("!(foo && bar || boar) || deer"),

		"deer || !bar && !boar || !boar && !foo"
	);

	assert_eq!(Normalized("!(!foo)"), "foo");

	// issue #111899: context keys can use `<` or `>`.
	assert_eq!(
		Normalized("editorTextFocus && vim.active && vim.use<C-r>"),

		"editorTextFocus && vim.active && vim.use<C-r>"
	);

	// A single-quoted `=~` operand is a regex literal.
	assert_eq!(
		Normalized("view =~ '/(servers)/'"),

		"view =~ /(servers)/"
	);

	assert_eq!(
		Normalized(
			"view =~ '/(servers)/' && viewItem =~ \
			 '/^(Starting|Started|Debugging|Stopping|Stopped)/'"
		),

		"view =~ /(servers)/ && viewItem =~ \
		 /^(Starting|Started|Debugging|Stopping|Stopped)/"
	);

	// `===` / `!==` are the same operators as `==` / `!=`.
	assert_eq!(Normalized("a === b"), "a == 'b'");

	assert_eq!(Normalized("a !== b"), "a != 'b'");

	// Double quotes stay part of the value (VS Code keeps the old parser's
	// behaviour).
	assert_eq!(
		Normalized("debugState == \"stopped\""),

		"debugState == '\"stopped\"'"
	);
}

/// Upstream malformed clauses are refused by `Parse`.
#[test]
fn UpstreamParserRejectsMalformed() {

	for Source in [
		"foo === bar'",

		"foo === '",

		"foo && 'bar",

		"foo|bar",

		"!b == 'true'",

		"!foo &&  in bar",

		"config.foo &&  &&bar =~ /^foo$|^bar-foo$|^joo$|^jar$/ && !foo",

		"!foo == 'test'",

		"!!foo",

		"/foo",

		"viewItem == VSCode WorkSpace",

		"vim<c-r> == 1 && vim<2<=3",

		"foo =~ bar",

		"foo =~ /unterminated",

		"a & b",

		"a &&",
	] {
		assert!(Parse(Source).is_err(), "{Source}");
	}
}

/// `ContextKeyExpr.equals` ignores term order (`contextkey.test.ts:22-50`).
#[test]
fn UpstreamEqualsIsOrderInsensitive() {

	let Left = Parse(
		"a1 && and.a && a2 && d3 =~ /d.*/ && d4 =~ /\\*\\*3*/ && \
		 b1 == bb1 && b2 == bb2 && c1 != cc1 && c2 != cc2 && !d1 && !d2",
	)
	.expect("left clause must parse");

	let Right = Parse(
		"b2 == bb2 && c1 != cc1 && !d1 && d4 =~ /\\*\\*3*/ && c2 != cc2 && \
		 a2 && b1 == bb1 && d3 =~ /d.*/ && a1 && and.a == true && !d2",
	)
	.expect("right clause must parse");

	assert!(Equals(&Left, &Right));
}

use crate::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::{
	Compare::Equals,
	Parse::Fn as Parse,
	Serialize::Fn as Serialize,
};
