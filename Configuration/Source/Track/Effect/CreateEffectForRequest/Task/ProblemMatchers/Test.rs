//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Test: problem-matcher unit tests
//!
//! ## Contract
//!
//! - Exercises severity capture parsing, single-line pattern defaults, built-in
//!   named matcher resolution, composite location parsing, multi-line looped
//!   and sequential patterns, invalid/unresolved matcher skipping and the
//!   `hasErrors` severity rule.
//!
//! ## Limits
//!
//! - Pure in-memory tests: no process is spawned and no IPC is sent.

use serde_json::json;

use super::{
	Contributions::Struct as Contributions,
	Engine::Struct as Engine,
	Matcher::Struct as Matcher,
	ResolveAll::{Fn as ResolveAll, With as ResolveAllWith},
	Severity::Enum as Severity,
};

/// Severity capture text maps to Error/Warning/Info case-insensitively and
/// unknown text declines.
#[test]
fn ParsesSeverityText() {
	assert_eq!(Severity::FromText("error"), Some(Severity::Error));

	assert_eq!(Severity::FromText("Error"), Some(Severity::Error));

	assert_eq!(Severity::FromText("E"), Some(Severity::Error));

	assert_eq!(Severity::FromText("warning"), Some(Severity::Warning));

	assert_eq!(Severity::FromText("Warn"), Some(Severity::Warning));

	assert_eq!(Severity::FromText("W"), Some(Severity::Warning));

	assert_eq!(Severity::FromText("info"), Some(Severity::Info));

	assert_eq!(Severity::FromText("hint"), Some(Severity::Info));

	assert_eq!(Severity::FromText("note"), Some(Severity::Info));

	assert_eq!(Severity::FromText("I"), Some(Severity::Info));

	assert_eq!(Severity::FromText("fatal"), None);

	assert_eq!(Severity::Error.AsText(), "error");

	assert_eq!(Severity::Warning.AsText(), "warning");

	assert_eq!(Severity::Info.AsText(), "info");

	assert_eq!(Severity::Error.MarkerSeverity(), 8);

	assert_eq!(Severity::Warning.MarkerSeverity(), 4);

	assert_eq!(Severity::Info.MarkerSeverity(), 2);
}

/// An inline single-line matcher applies default group indices, lets a
/// captured severity override the matcher default and sets `hasErrors` only
/// for Error results.
#[test]
fn MatchesInlineSingleLinePattern() {
	let Matchers = ResolveAll(
		&[json!({
			"owner": "eslint",
			"pattern": {
				"column": 3,
				"file": 1,
				"line": 2,
				"message": 5,
				"regexp": r"^(.*):(\d+):(\d+): (error|warning) (.*)$",
				"severity": 4
			},
			"severity": "warning",
			"source": "eslint"
		})],
		"workspace",
	);

	assert_eq!(Matchers.len(), 1);

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine("src/a.ts:12:5: error Unexpected token");

	assert_eq!(Engine.Problems().len(), 1);

	let Problem = &Engine.Problems()[0];

	assert_eq!(Problem.Owner, "eslint");

	assert_eq!(Problem.Source.as_deref(), Some("eslint"));

	assert_eq!(Problem.File, "src/a.ts");

	assert_eq!(Problem.Line, 12);

	assert_eq!(Problem.Column, 5);

	assert_eq!(Problem.EndLine, 12);

	assert_eq!(Problem.EndColumn, 5);

	assert_eq!(Problem.Severity, Severity::Error);

	assert_eq!(Problem.Message, "Unexpected token");

	assert_eq!(Problem.Code, None);

	assert!(Engine.HasErrors());

	Engine.PushLine("src/a.ts:14:2: warning Unused variable");

	assert_eq!(Engine.Problems().len(), 2);

	assert_eq!(Engine.Problems()[1].Severity, Severity::Warning);

	assert!(Engine.HasErrors());

	assert_eq!(Engine.Report()["problems"].as_array().unwrap().len(), 2);
}

/// An inline single-line pattern without group indices gets VS Code's
/// defaults (`file: 1`, `line: 2`, `column: 3`, `message: 0`) and a matcher
/// with Info severity never marks `hasErrors`.
#[test]
fn AppliesSingleLineDefaultsAndMatcherSeverity() {
	let Matchers = ResolveAll(
		&[json!({
			"owner": "note",
			"pattern": {
				"message": 4,
				"regexp": r"^(.*):(\d+):(\d+): (.*)$"
			},
			"severity": "info"
		})],
		"workspace",
	);

	assert_eq!(Matchers.len(), 1);

	assert_eq!(Matchers[0].Owner, "note");

	assert_eq!(Matchers[0].Name, "note");

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine("lib/a.rs:3:4: oops");

	assert_eq!(Engine.Problems().len(), 1);

	let Problem = &Engine.Problems()[0];

	assert_eq!(Problem.File, "lib/a.rs");

	assert_eq!(Problem.Line, 3);

	assert_eq!(Problem.Column, 4);

	assert_eq!(Problem.Severity, Severity::Info);

	assert_eq!(Problem.Message, "oops");

	assert_eq!(Problem.ToJSON()["severity"], "info");

	assert_eq!(Problem.ToJSON()["markerSeverity"], 2);

	assert!(!Engine.HasErrors());

	assert_eq!(Engine.Report()["hasErrors"], false);
}

/// The built-in `$tsc` matcher resolves from the built-in table and parses a
/// TypeScript diagnostic into owner, source, code and severity.
#[test]
fn ResolvesBuiltinTscMatcher() {
	let Matchers = ResolveAll(&[json!("$tsc")], "workspace");

	assert_eq!(Matchers.len(), 1);

	assert_eq!(Matchers[0].Owner, "typescript");

	assert_eq!(Matchers[0].Name, "tsc");

	assert_eq!(Matchers[0].Source.as_deref(), Some("ts"));

	assert_eq!(Matchers[0].Patterns.len(), 1);

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine(
		"src/app.ts(10,4): error TS2322: Type 'string' is not assignable to \
		 type 'number'.",
	);

	assert_eq!(Engine.Problems().len(), 1);

	let Problem = &Engine.Problems()[0];

	assert_eq!(Problem.File, "src/app.ts");

	assert_eq!(Problem.Line, 10);

	assert_eq!(Problem.Column, 4);

	assert_eq!(Problem.Severity, Severity::Error);

	assert_eq!(Problem.Code.as_deref(), Some("2322"));

	assert_eq!(
		Problem.Message,
		"Type 'string' is not assignable to type 'number'."
	);

	assert!(Engine.HasErrors());

	let Report = Engine.Report();

	assert_eq!(Report["hasErrors"], true);

	assert_eq!(Report["matchers"][0]["owner"], "typescript");

	assert_eq!(Report["matchers"][0]["severity"], "error");

	assert_eq!(Report["matchers"][0]["patterns"][0]["file"], json!(1));

	assert_eq!(Report["problems"][0]["code"], "2322");

	assert_eq!(Report["problems"][0]["markerSeverity"], 8);
}

/// `$msCompile` uses a composite `location` capture that splits into
/// line/column and end positions.
#[test]
fn ParsesCompositeLocationCapture() {
	let Matchers = ResolveAll(&[json!("$msCompile")], "workspace");

	assert_eq!(Matchers.len(), 1);

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine(
		"C:\\src\\main.cpp(12,5): error C2065: 'x': undeclared identifier",
	);

	assert_eq!(Engine.Problems().len(), 1);

	let Problem = &Engine.Problems()[0];

	assert_eq!(Problem.File, "C:\\src\\main.cpp");

	assert_eq!(Problem.Line, 12);

	assert_eq!(Problem.Column, 5);

	assert_eq!(Problem.EndLine, 12);

	assert_eq!(Problem.EndColumn, 5);

	assert_eq!(Problem.Severity, Severity::Error);

	assert_eq!(Problem.Code.as_deref(), Some("C2065"));

	assert_eq!(Problem.Message, "'x': undeclared identifier");

	assert_eq!(Problem.Owner, "msCompile");
}

/// `$eslint-stylish` is a multi-line matcher whose looped last pattern emits
/// one problem per error/warning line under the shared file header.
#[test]
fn MatchesMultiLineLoopedStylishPattern() {
	let Matchers = ResolveAll(&[json!("$eslint-stylish")], "workspace");

	assert_eq!(Matchers.len(), 1);

	assert_eq!(Matchers[0].Patterns.len(), 2);

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine("C:\\project\\src\\app.js");

	Engine.PushLine("  1:5  error  Unexpected var  no-var");

	Engine.PushLine("  2:9  warning  Missing semicolon  semi");

	Engine.PushLine("");

	assert_eq!(Engine.Problems().len(), 2);

	let First = &Engine.Problems()[0];

	assert_eq!(First.File, "C:\\project\\src\\app.js");

	assert_eq!(First.Line, 1);

	assert_eq!(First.Column, 5);

	assert_eq!(First.Severity, Severity::Error);

	assert_eq!(First.Message, "Unexpected var");

	assert_eq!(First.Code.as_deref(), Some("no-var"));

	assert_eq!(First.Owner, "eslint");

	let Second = &Engine.Problems()[1];

	assert_eq!(Second.File, "C:\\project\\src\\app.js");

	assert_eq!(Second.Line, 2);

	assert_eq!(Second.Column, 9);

	assert_eq!(Second.Severity, Severity::Warning);

	assert_eq!(Second.Message, "Missing semicolon");

	assert_eq!(Second.Code.as_deref(), Some("semi"));

	assert!(Engine.HasErrors());
}

/// `$jshint-stylish` maps the letter severity capture (`W`) and numeric code
/// capture into Warning + code.
#[test]
fn MatchesMultiLineStylishSeverityLetter() {
	let Matchers = ResolveAll(&[json!("$jshint-stylish")], "workspace");

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine("src/a.js");

	Engine.PushLine("  line 3 col 7 Missing semicolon (W033)");

	assert_eq!(Engine.Problems().len(), 1);

	let Problem = &Engine.Problems()[0];

	assert_eq!(Problem.File, "src/a.js");

	assert_eq!(Problem.Line, 3);

	assert_eq!(Problem.Column, 7);

	assert_eq!(Problem.Severity, Severity::Warning);

	assert_eq!(Problem.Code.as_deref(), Some("033"));

	assert_eq!(Problem.Message, "Missing semicolon");

	assert_eq!(Problem.Owner, "jshint");

	assert!(!Engine.HasErrors());
}

/// A sequential (non-loop) multi-line matcher emits only after all patterns
/// match, and an interrupted sequence does not emit.
#[test]
fn MatchesSequentialMultiLinePattern() {
	let Matchers = ResolveAll(
		&[json!({
			"owner": "custom",
			"pattern": [
				{
					"file": 1,
					"kind": "location",
					"regexp": r"^FILE (.+)$"
				},
				{
					"column": 2,
					"line": 1,
					"message": 3,
					"regexp": r"^AT (\d+):(\d+) (.+)$"
				}
			],
			"severity": "error"
		})],
		"workspace",
	);

	assert_eq!(Matchers.len(), 1);

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine("FILE a.rs");

	Engine.PushLine("AT 7:3 boom");

	assert_eq!(Engine.Problems().len(), 1);

	assert_eq!(Engine.Problems()[0].File, "a.rs");

	assert_eq!(Engine.Problems()[0].Line, 7);

	assert_eq!(Engine.Problems()[0].Column, 3);

	assert_eq!(Engine.Problems()[0].Message, "boom");

	assert!(Engine.HasErrors());

	Engine.PushLine("FILE b.rs");

	Engine.PushLine("garbage");

	Engine.PushLine("AT 1:1 never");

	assert_eq!(Engine.Problems().len(), 1);
}

/// An inline object may inherit a named matcher through `base` and override
/// its owner/source/severity; a `pattern` string resolves a named pattern.
#[test]
fn MergesBaseAndNamedPattern() {
	let Matchers = ResolveAll(
		&[json!({
			"base": "$tsc",
			"name": "custom-tsc",
			"owner": "custom",
			"severity": "warning",
			"source": "custom-ts"
		})],
		"workspace",
	);

	assert_eq!(Matchers.len(), 1);

	assert_eq!(Matchers[0].Owner, "custom");

	assert_eq!(Matchers[0].Name, "custom-tsc");

	assert_eq!(Matchers[0].Source.as_deref(), Some("custom-ts"));

	assert_eq!(Matchers[0].Severity, Severity::Warning);

	assert_eq!(Matchers[0].Patterns.len(), 1);

	let Named = ResolveAll(
		&[json!({ "owner": "lint", "pattern": "$eslint-compact" })],
		"workspace",
	);

	assert_eq!(Named.len(), 1);

	assert_eq!(Named[0].Owner, "lint");

	assert_eq!(Named[0].Patterns.len(), 1);

	let mut Engine = Engine::New(Named);

	Engine.PushLine("src/x.js: line 4, col 2, Error - Bad thing (no-bad)");

	assert_eq!(Engine.Problems().len(), 1);

	assert_eq!(Engine.Problems()[0].Severity, Severity::Error);

	assert_eq!(Engine.Problems()[0].Code.as_deref(), Some("no-bad"));

	assert_eq!(Engine.Problems()[0].Message, "Bad thing");
}

/// Unresolved names, invalid regexps and malformed definitions are skipped;
/// an engine with no resolved matchers stays silent and reports no errors.
#[test]
fn SkipsInvalidAndUnknownMatchers() {
	let Matchers = ResolveAll(
		&[
			json!("$definitely-not-a-matcher"),
			json!({ "pattern": { "regexp": "(" } }),
			json!({ "owner": "no-pattern" }),
			json!(42),
		],
		"workspace",
	);

	assert!(Matchers.is_empty());

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine("error: something bad happened");

	Engine.PushLine("");

	assert!(Engine.Problems().is_empty());

	assert!(!Engine.HasErrors());

	assert_eq!(Engine.Report()["hasErrors"], false);

	assert_eq!(Engine.Report()["problems"], json!([]));

	assert_eq!(Engine.Report()["matchers"], json!([]));
}

/// Every built-in matcher and named pattern compiles with the Rust regex
/// crate (no unsupported JavaScript syntax slipped into the table).
#[test]
fn CompilesEveryBuiltinMatcherAndPattern() {
	for Name in [
		"tsc",
		"tsc-watch",
		"tsgo-watch",
		"msCompile",
		"lessCompile",
		"gulp-tsc",
		"jshint",
		"jshint-stylish",
		"eslint-compact",
		"eslint-stylish",
		"go",
	] {
		let Resolved =
			Matcher::Resolve(&json!(format!("${}", Name)), "workspace");

		assert!(Resolved.is_some(), "built-in matcher ${} must resolve", Name);
	}

	for Name in [
		"tsc",
		"msCompile",
		"gulp-tsc",
		"cpp",
		"csc",
		"vb",
		"lessCompile",
		"jshint",
		"jshint-stylish",
		"eslint-compact",
		"eslint-stylish",
		"go",
	] {
		let Resolved = Matcher::Resolve(
			&json!({ "owner": "probe", "pattern": format!("${}", Name) }),
			"workspace",
		);

		assert!(Resolved.is_some(), "built-in pattern ${} must resolve", Name);
	}
}

/// Extension-contributed named matchers and patterns resolve through
/// `Contributions`/`ResolveAll::With`, including a contributed multi-line
/// pattern and a `base` reference to another contributed matcher.
#[test]
fn ResolvesExtensionContributedMatchersAndPatterns() {
	let Contributions = Contributions::FromContributes(&[json!({
		"problemMatchers": [
			{
				"name": "acme",
				"owner": "acme",
				"source": "acme",
				"pattern": "$acme-lint",
				"severity": "warning"
			},
			{
				"name": "acme-multi-matcher",
				"owner": "acme-multi",
				"pattern": "$acme-multi"
			},
			{
				"name": "acme-derived",
				"base": "$acme",
				"owner": "acme-derived"
			}
		],
		"problemPatterns": [
			{
				"name": "acme-lint",
				"regexp": r"^(.+):(\d+):(\d+): (\w+): (.+)$",
				"file": 1,
				"line": 2,
				"character": 3,
				"severity": 4,
				"message": 5
			},
			{
				"name": "acme-multi",
				"patterns": [
					{
						"regexp": r"^FILE (.+)$",
						"file": 1,
						"kind": "location"
					},
					{
						"regexp": r"^AT (\d+):(\d+) (.+)$",
						"line": 1,
						"character": 2,
						"message": 3
					}
				]
			}
		]
	})]);

	// Without the contribution table the names stay unresolved.
	assert!(ResolveAll(&[json!("$acme")], "workspace").is_empty());

	let Matchers = ResolveAllWith(
		&[json!("$acme"), json!("$acme-multi-matcher"), json!("$acme-derived")],
		"workspace",
		&Contributions,
	);

	assert_eq!(Matchers.len(), 3);

	assert_eq!(Matchers[0].Owner, "acme");

	assert_eq!(Matchers[0].Name, "acme");

	assert_eq!(Matchers[0].Source.as_deref(), Some("acme"));

	assert_eq!(Matchers[0].Severity, Severity::Warning);

	assert_eq!(Matchers[1].Patterns.len(), 2);

	assert_eq!(Matchers[2].Owner, "acme-derived");

	assert_eq!(Matchers[2].Source.as_deref(), Some("acme"));

	assert_eq!(Matchers[2].Severity, Severity::Warning);

	assert_eq!(Matchers[2].Patterns.len(), 1);

	let mut Engine = Engine::New(Matchers);

	Engine.PushLine("src/a.ts:7:2: warning: something odd");

	// Both `$acme` and `$acme-derived` (its base override) match.
	assert_eq!(Engine.Problems().len(), 2);

	let Direct = &Engine.Problems()[0];

	assert_eq!(Direct.Owner, "acme");

	assert_eq!(Direct.File, "src/a.ts");

	assert_eq!(Direct.Line, 7);

	assert_eq!(Direct.Column, 2);

	assert_eq!(Direct.Severity, Severity::Warning);

	assert_eq!(Direct.Message, "something odd");

	let Derived = &Engine.Problems()[1];

	assert_eq!(Derived.Owner, "acme-derived");

	assert_eq!(Derived.Source.as_deref(), Some("acme"));

	assert_eq!(Derived.Severity, Severity::Warning);

	Engine.PushLine("FILE b.rs");

	Engine.PushLine("AT 4:2 boom");

	assert_eq!(Engine.Problems().len(), 3);

	let Multi = &Engine.Problems()[2];

	assert_eq!(Multi.Owner, "acme-multi");

	assert_eq!(Multi.File, "b.rs");

	assert_eq!(Multi.Line, 4);

	assert_eq!(Multi.Column, 2);

	assert_eq!(Multi.Message, "boom");

	// Duplicate contribution names are last-writer-wins.
	let Overridden = Contributions::FromContributes(&[
		json!({
			"problemPatterns": [{
				"name": "dup",
				"regexp": r"^FIRST (.+)$",
				"message": 1
			}]
		}),
		json!({
			"problemPatterns": [{
				"name": "dup",
				"regexp": r"^SECOND (.+)$",
				"message": 1
			}]
		}),
	]);

	let Winner = ResolveAllWith(
		&[json!({ "owner": "dup", "pattern": "$dup" })],
		"workspace",
		&Overridden,
	);

	assert_eq!(Winner.len(), 1);

	let mut WinnerEngine = Engine::New(Winner);

	WinnerEngine.PushLine("FIRST ignored");

	assert!(WinnerEngine.Problems().is_empty());

	WinnerEngine.PushLine("SECOND kept");

	assert_eq!(WinnerEngine.Problems().len(), 1);

	assert_eq!(WinnerEngine.Problems()[0].Message, "kept");
}

/// Watching matchers start per `activeOnStart`, consume begin/end transition
/// lines and report their current phase; the deprecated `watching` alias,
/// legacy watched-task regexps and `base` inheritance parse too.
#[test]
fn TracksBackgroundWatchingPhases() {
	let Matchers = ResolveAll(
		&[json!({
			"owner": "watch",
			"pattern": {
				"regexp": r"^(.+):(\d+):(\d+): (.+)$",
				"file": 1,
				"line": 2,
				"column": 3,
				"message": 4
			},
			"background": {
				"activeOnStart": false,
				"beginsPattern": "^BEGIN$",
				"endsPattern": "^END$"
			}
		})],
		"workspace",
	);

	assert_eq!(Matchers.len(), 1);

	assert!(Matchers[0].Watching.is_some());

	let mut Engine = Engine::New(Matchers);

	assert_eq!(Engine.Report()["matchers"][0]["active"], false);

	assert_eq!(
		Engine.Report()["matchers"][0]["background"]["beginsPattern"]["regexp"],
		"^BEGIN$"
	);

	// The begin transition line is consumed and activates the matcher.
	Engine.PushLine("BEGIN");

	assert!(Engine.Problems().is_empty());

	assert_eq!(Engine.Report()["matchers"][0]["active"], true);

	// Problem lines are scanned while active.
	Engine.PushLine("a.ts:1:2: first");

	assert_eq!(Engine.Problems().len(), 1);

	// The end transition line is consumed and deactivates the matcher.
	Engine.PushLine("END");

	assert_eq!(Engine.Problems().len(), 1);

	assert_eq!(Engine.Report()["matchers"][0]["active"], false);

	// A second cycle re-activates and scans again.
	Engine.PushLine("BEGIN");

	assert_eq!(Engine.Report()["matchers"][0]["active"], true);

	Engine.PushLine("b.ts:2:3: second");

	assert_eq!(Engine.Problems().len(), 2);

	assert_eq!(Engine.Problems()[1].File, "b.ts");

	// Deprecated `watching` alias with activeOnStart true.
	let Aliased = ResolveAll(
		&[json!({
			"owner": "alias",
			"pattern": {
				"regexp": r"^(.+):(\d+): (.+)$",
				"file": 1,
				"line": 2,
				"message": 3
			},
			"watching": {
				"activeOnStart": true,
				"beginsPattern": "S",
				"endsPattern": "E"
			}
		})],
		"workspace",
	);

	assert_eq!(Aliased.len(), 1);

	assert!(Aliased[0].Watching.is_some());

	let mut AliasEngine = Engine::New(Aliased);

	assert_eq!(AliasEngine.Report()["matchers"][0]["active"], true);

	AliasEngine.PushLine("E");

	assert_eq!(AliasEngine.Report()["matchers"][0]["active"], false);

	// Legacy watchedTaskBeginsRegExp/watchedTaskEndsRegExp pair.
	let Legacy = ResolveAll(
		&[json!({
			"owner": "legacy",
			"pattern": {
				"regexp": r"^(.+):(\d+): (.+)$",
				"file": 1,
				"line": 2,
				"message": 3
			},
			"watchedTaskBeginsRegExp": "^start$",
			"watchedTaskEndsRegExp": "^stop$"
		})],
		"workspace",
	);

	assert_eq!(Legacy.len(), 1);

	assert!(Legacy[0].Watching.is_some());

	let mut LegacyEngine = Engine::New(Legacy);

	assert_eq!(LegacyEngine.Report()["matchers"][0]["active"], false);

	LegacyEngine.PushLine("start");

	assert_eq!(LegacyEngine.Report()["matchers"][0]["active"], true);

	// An inline override of a built-in watching matcher inherits its monitor.
	let Inherited = ResolveAll(
		&[json!({ "base": "$tsc-watch", "owner": "inherited-watch" })],
		"workspace",
	);

	assert_eq!(Inherited.len(), 1);

	assert_eq!(Inherited[0].Owner, "inherited-watch");

	assert!(Inherited[0].Watching.is_some());

	// A partial background monitor is ignored rather than half-compiled.
	let Partial = ResolveAll(
		&[json!({
			"owner": "partial",
			"pattern": {
				"regexp": r"^(.+):(\d+): (.+)$",
				"file": 1,
				"line": 2,
				"message": 3
			},
			"background": { "beginsPattern": "^only-begin$" }
		})],
		"workspace",
	);

	assert_eq!(Partial.len(), 1);

	assert!(Partial[0].Watching.is_none());
}

/// The built-in `$tsc-watch` matcher carries its background monitor and
/// consumes realistic TypeScript watch begin/end lines.
#[test]
fn BuiltinTscWatchTracksBackgroundPhase() {
	let Matchers = ResolveAll(&[json!("$tsc-watch")], "workspace");

	assert_eq!(Matchers.len(), 1);

	assert!(Matchers[0].Watching.is_some());

	let mut Engine = Engine::New(Matchers);

	assert_eq!(Engine.Report()["matchers"][0]["active"], true);

	Engine.PushLine("src/app.ts(3,1): error TS1005: ';' expected.");

	assert_eq!(Engine.Problems().len(), 1);

	Engine.PushLine(
		"[3:14:27 PM] Compilation complete. Watching for file changes.",
	);

	assert_eq!(Engine.Problems().len(), 1);

	assert_eq!(Engine.Report()["matchers"][0]["active"], false);

	Engine.PushLine(
		"[3:14:27 PM] File change detected. Starting incremental compilation...",
	);

	assert_eq!(Engine.Problems().len(), 1);

	assert_eq!(Engine.Report()["matchers"][0]["active"], true);
}
