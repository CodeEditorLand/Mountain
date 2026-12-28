//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Builtins::NamedMatcher: built-in named matcher definitions
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<Value>`: returns the JSON definition of a VS Code
//!   built-in named matcher (`$tsc`, `$tsc-watch`, `$tsgo-watch`, `$msCompile`,
//!   `$lessCompile`, `$gulp-tsc`, `$jshint`, `$jshint-stylish`,
//!   `$eslint-compact`, `$eslint-stylish`, `$go`); the leading `$` is optional.
//!
//! ## Limits
//!
//! - Returns `None` for extension-contributed or unknown matcher names.
//! - `$tsc-watch` and `$tsgo-watch` carry the TypeScript extension's
//!   `background` monitor (`activeOnStart: true` plus begin/end patterns);
//!   other built-ins have no watching monitor.

/// Returns the JSON definition of a built-in named matcher.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Name:&str,
) -> Option<Value> {

	let Key = Name.strip_prefix('$').unwrap_or(Name);

	match Key {
		"tsc" => {
			Some(json!({
				"name": Key,
				"owner": "typescript",
				"pattern": "$tsc",
				"source": "ts",
			}))
		},

		"tsc-watch" => {
			Some(json!({
				"background": {
					"activeOnStart": true,
					"beginsPattern": {
						"regexp": r"^\s*(?:message TS6032:|\[?\D*.{1,2}[:.].{1,2}[:.].{1,2}\D*(├\D*\d{1,2}\D+┤)?(?:\]| -)) (Starting compilation in watch mode|File change detected\. Starting incremental compilation)\.\.\.",
					},
					"endsPattern": {
						"regexp": r"^\s*(?:message TS6042:|\[?\D*.{1,2}[:.].{1,2}[:.].{1,2}\D*(├\D*\d{1,2}\D+┤)?(?:\]| -)) (?:Compilation complete\.|Found \d+ errors?\.) Watching for file changes\.",
					},
				},
				"name": "tsc-watch",
				"owner": "typescript",
				"pattern": "$tsc",
				"source": "ts",
			}))
		},

		"tsgo-watch" => {
			Some(json!({
				"background": {
					"activeOnStart": true,
					"beginsPattern": {
						"regexp": r"^build starting at .*$",
					},
					"endsPattern": {
						"regexp": r"^build finished in .*$",
					},
				},
				"name": "tsgo-watch",
				"owner": "typescript",
				"pattern": "$tsc",
				"source": "ts",
			}))
		},

		"msCompile" => {
			Some(json!({
				"name": "msCompile",
				"owner": "msCompile",
				"pattern": "$msCompile",
				"source": "cpp",
			}))
		},

		"lessCompile" => {
			Some(json!({
				"name": "lessCompile",
				"owner": "lessCompile",
				"pattern": "$lessCompile",
				"source": "less",
			}))
		},

		"gulp-tsc" => {
			Some(json!({
				"name": "gulp-tsc",
				"owner": "typescript",
				"pattern": "$gulp-tsc",
				"source": "ts",
			}))
		},

		"jshint" => {
			Some(json!({
				"name": "jshint",
				"owner": "jshint",
				"pattern": "$jshint",
				"source": "jshint",
			}))
		},

		"jshint-stylish" => {
			Some(json!({
				"name": "jshint-stylish",
				"owner": "jshint",
				"pattern": "$jshint-stylish",
				"source": "jshint",
			}))
		},

		"eslint-compact" => {
			Some(json!({
				"name": "eslint-compact",
				"owner": "eslint",
				"pattern": "$eslint-compact",
				"source": "eslint",
			}))
		},

		"eslint-stylish" => {
			Some(json!({
				"name": "eslint-stylish",
				"owner": "eslint",
				"pattern": "$eslint-stylish",
				"source": "eslint",
			}))
		},

		"go" => {
			Some(json!({
				"name": "go",
				"owner": "go",
				"pattern": "$go",
				"source": "go",
			}))
		},

		_ => None,
	}
}

use serde_json::{Value, json};
