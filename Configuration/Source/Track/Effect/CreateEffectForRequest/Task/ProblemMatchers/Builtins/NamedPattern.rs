//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Builtins::NamedPattern: built-in named pattern definitions
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<Value>`: returns the JSON pattern definition (one
//!   object or a multi-line array) of a VS Code built-in named pattern (`$tsc`,
//!   `$msCompile`, `$gulp-tsc`, `$cpp`, `$csc`, `$vb`, `$lessCompile`,
//!   `$jshint`, `$jshint-stylish`, `$eslint-compact`, `$eslint-stylish`,
//!   `$go`); the leading `$` is optional.
//!
//! ## Limits
//!
//! - Returns `None` for extension-contributed or unknown pattern names.
//! - Regexp sources mirror VS Code's JavaScript regexps; patterns using
//!   JavaScript-only syntax fail Rust `regex` compilation and are skipped.

/// Returns the JSON definition of a built-in named pattern.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Name:&str,
) -> Option<Value> {
	let Key = Name.strip_prefix('$').unwrap_or(Name);

	match Key {
		"tsc" => {
			Some(json!({
				"code": 5,
				"column": 3,
				"file": 1,
				"line": 2,
				"message": 6,
				"regexp": r"^([^\s].*)[\(:](\d+)[,:](\d+)(?:\):\s+|\s+-\s+)(error|warning|info)\s+TS(\d+)\s*:\s*(.*)$",
				"severity": 4,
			}))
		},

		"msCompile" => {
			Some(json!({
				"code": 5,
				"file": 1,
				"kind": "location",
				"location": 2,
				"message": 6,
				"regexp": r"^\s*(?:\s*\d+>)?(\S.*?)(?:\((\d+|\d+,\d+|\d+,\d+,\d+,\d+)\))?\s*:\s+(?:(\S+)\s+)?((?:fatal +)?error|warning|info)\s+(\w+\d+)?\s*:\s*(.*)$",
				"severity": 4,
			}))
		},

		"gulp-tsc" => {
			Some(json!({
				"code": 3,
				"file": 1,
				"kind": "location",
				"location": 2,
				"message": 4,
				"regexp": r"^([^\s].*)\((\d+|\d+,\d+|\d+,\d+,\d+,\d+)\):\s+(\d+)\s+(.*)$",
			}))
		},

		"cpp" => {
			Some(json!({
				"code": 4,
				"file": 1,
				"kind": "location",
				"location": 2,
				"message": 5,
				"regexp": r"^(\S.*)\((\d+|\d+,\d+|\d+,\d+,\d+,\d+)\):\s+(error|warning|info)\s+(C\d+)\s*:\s*(.*)$",
				"severity": 3,
			}))
		},

		"csc" => {
			Some(json!({
				"code": 4,
				"file": 1,
				"kind": "location",
				"location": 2,
				"message": 5,
				"regexp": r"^(\S.*)\((\d+|\d+,\d+|\d+,\d+,\d+,\d+)\):\s+(error|warning|info)\s+(CS\d+)\s*:\s*(.*)$",
				"severity": 3,
			}))
		},

		"vb" => {
			Some(json!({
				"code": 4,
				"file": 1,
				"kind": "location",
				"location": 2,
				"message": 5,
				"regexp": r"^(\S.*)\((\d+|\d+,\d+|\d+,\d+,\d+,\d+)\):\s+(error|warning|info)\s+(BC\d+)\s*:\s*(.*)$",
				"severity": 3,
			}))
		},

		"lessCompile" => {
			Some(json!({
				"file": 2,
				"kind": "location",
				"line": 3,
				"message": 1,
				"regexp": r"^\s*(.*) in file (.*) line no. (\d+)$",
			}))
		},

		"jshint" => {
			Some(json!({
				"code": 6,
				"column": 3,
				"file": 1,
				"line": 2,
				"message": 4,
				"regexp": r"^(.*):\s+line\s+(\d+),\s+col\s+(\d+),\s(.+?)(?:\s+\((\w)(\d+)\))?$",
				"severity": 5,
			}))
		},

		"jshint-stylish" => {
			Some(json!([
				{
					"file": 1,
					"kind": "location",
					"regexp": r"^(.+)$",
				},

				{
					"code": 5,
					"column": 2,
					"line": 1,
					"loop": true,
					"message": 3,
					"regexp": r"^\s+line\s+(\d+)\s+col\s+(\d+)\s+(.+?)(?:\s+\((\w)(\d+)\))?$",
					"severity": 4,
				},
			]))
		},

		"eslint-compact" => {
			Some(json!({
				"code": 6,
				"column": 3,
				"file": 1,
				"line": 2,
				"message": 5,
				"regexp": r"^(.+):\sline\s(\d+),\scol\s(\d+),\s(Error|Warning|Info)\s-\s(.+)\s\((.+)\)$",
				"severity": 4,
			}))
		},

		"eslint-stylish" => {
			Some(json!([
				{
					"file": 1,
					"kind": "location",
					"regexp": r"^((?:[a-zA-Z]:)*[./\\]+.*?)$",
				},

				{
					"code": 5,
					"column": 2,
					"line": 1,
					"loop": true,
					"message": 4,
					"regexp": r"^\s+(\d+):(\d+)\s+(error|warning|info)\s+(.+?)(?:\s\s+(.*))?$",
					"severity": 3,
				},
			]))
		},

		"go" => {
			Some(json!({
				"column": 6,
				"file": 2,
				"line": 4,
				"message": 7,
				"regexp": r"^([^:]*: )?((.:)?[^:]*):(\d+)(:(\d+))?: (.*)$",
			}))
		},

		_ => None,
	}
}

use serde_json::{Value, json};
