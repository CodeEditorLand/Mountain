//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Pattern: compiled problem pattern
//!
//! ## Contract
//!
//! - `Struct`: one compiled problem pattern (`regexp` source text, compiled
//!   `Regex`, capture-group indices for `file`, `location`, `line`, `column`,
//!   `endLine`, `endColumn`, `severity`, `code` and `message`, `loop` and
//!   `FileOnly`).
//! - `Compile(&Value, bool) -> Option<Struct>`: parses a pattern object
//!   (`regexp` string or `{ regexp, flags }`; `column`/`character` and
//!   `endColumn`/`endCharacter` aliases) and compiles it through the shared
//!   bounded `Hosted::Regex::Compile::With_Options::Fn` with the `i`, `m` and
//!   `s` flags. `Defaults` applies VS Code's single-line default group indices;
//!   multi-line and named patterns pass `false`.
//! - `Match(&self, &str) -> Option<Captures>` and `Fill(&self, &mut
//!   Data::Struct, &Captures)`: regex execution and VS Code's first-wins field
//!   fill (message appends with `\n`).
//! - `ToJSON(&self) -> Value`: the resolved definition stored at spawn.
//!
//! ## Limits
//!
//! - Returns `None` for a non-object, missing/empty regexp, invalid regexp or
//!   unsupported JavaScript regex syntax.
//! - `flags` recognises `i`, `m` and `s`; other JavaScript flags (`g`, `u`,
//!   `y`) are ignored.
//! - Group indices that exceed the compiled capture count are ignored at fill
//!   time.

/// One compiled problem pattern.
#[derive(Clone)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)

struct Struct
{

	/// Original regexp source text, kept for the resolved definition report.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Source:
		String,

	/// Compiled regular expression.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Regexp:
		Regex,

	/// Capture group index of the file path.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) File:
		Option<usize>,

	/// Capture group index of the composite location.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Location:
		Option<usize>,

	/// Capture group index of the start line.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Line:
		Option<usize>,

	/// Capture group index of the start column.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Column:
		Option<usize>,

	/// Capture group index of the end line.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) EndLine:
		Option<usize>,

	/// Capture group index of the end column.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) EndColumn:
		Option<usize>,

	/// Capture group index of the severity text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Severity:
		Option<usize>,

	/// Capture group index of the problem code.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Code:
		Option<usize>,

	/// Capture group index of the message.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Message:
		Option<usize>,

	/// Whether this (last) pattern repeats while consecutive lines match.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Loop:
		bool,

	/// Whether `kind` is `"file"` (location is line 0, column 0).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) FileOnly:
		bool,
}

impl Struct {

	/// Parses and compiles one pattern object, applying single-line defaults
	/// when `Defaults` is true.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Compile(
		Value:&Value,

		Defaults:bool,
	) -> Option<Self> {
		let Map = Value.as_object()?;

		let (Source, Flags) = match Map.get("regexp")? {
			Value::String(Text) => (Text.clone(), String::new()),

			Value::Object(RegExp) => {
				let Flags = RegExp
					.get("flags")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				(RegExp.get("regexp")?.as_str()?.to_string(), Flags)
			},

			_ => return None,
		};

		if Source.is_empty() {
			return None;
		}

		let Regexp = Hosted::Regex::Compile::With_Options::Fn(
			&Source,

			&Hosted::Regex::Compile::Options::Struct::New(
				Flags.contains('i'),

				Flags.contains('m'),

				Flags.contains('s'),
			),
		)
		.ok()?;

		let Index = |Key:&str| {
			Map.get(Key).and_then(Value::as_u64).map(|Group| Group as usize)
		};

		let mut Result = Self {
			Code:Index("code"),

			Column:Index("column").or_else(|| Index("character")),

			EndColumn:Index("endColumn").or_else(|| Index("endCharacter")),

			EndLine:Index("endLine"),

			File:Index("file"),

			FileOnly:Map.get("kind").and_then(Value::as_str) == Some("file"),

			Line:Index("line"),

			Location:Index("location"),

			Loop:Map.get("loop").and_then(Value::as_bool).unwrap_or(false),

			Message:Index("message"),

			Regexp,

			Severity:Index("severity"),

			Source,
		};

		if Defaults {
			if Result.Location.is_some() || Result.FileOnly {
				Result.File.get_or_insert(1);

				Result.Message.get_or_insert(0);
			} else {
				Result.File.get_or_insert(1);

				Result.Line.get_or_insert(2);

				Result.Column.get_or_insert(3);

				Result.Message.get_or_insert(0);
			}
		}

		Some(Result)
	}

	/// Runs the compiled regular expression against one output line.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Match<
		'a,

	>(
		&'a self,

		Line:&'a str,
	) -> Option<regex::Captures<'a>> {
		self.Regexp.captures(Line)
	}

	/// Fills unset fields of `Data` from `Captures`; a message capture appends
	/// to an already-filled message with a newline.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fill(
		&self,

		Data:&mut super::Data::Struct,

		Captures:&regex::Captures,
	) {
		if Data.File.is_none() {
			Data.File = CaptureOf(Captures, self.File);
		}

		if Data.Code.is_none() {
			Data.Code = CaptureOf(Captures, self.Code);
		}

		if Data.Severity.is_none() {
			Data.Severity = CaptureOf(Captures, self.Severity);
		}

		if Data.Location.is_none() {
			Data.Location = CaptureOf(Captures, self.Location);
		}

		if Data.Line.is_none() {
			Data.Line = CaptureOf(Captures, self.Line);
		}

		if Data.Column.is_none() {
			Data.Column = CaptureOf(Captures, self.Column);
		}

		if Data.EndLine.is_none() {
			Data.EndLine = CaptureOf(Captures, self.EndLine);
		}

		if Data.EndColumn.is_none() {
			Data.EndColumn = CaptureOf(Captures, self.EndColumn);
		}

		if let Some(Text) = CaptureOf(Captures, self.Message) {
			match &mut Data.Message {
				None => Data.Message = Some(Text),

				Some(Existing) => {
					if !Text.is_empty() {
						Existing.push('\n');

						Existing.push_str(&Text);
					}
				},
			}
		}
	}

	/// Serializes the resolved pattern definition.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn ToJSON(
		&self,
	) -> Value {
		json!({
			"code": self.Code,
			"column": self.Column,
			"endColumn": self.EndColumn,
			"endLine": self.EndLine,
			"file": self.File,
			"kind": if self.FileOnly { "file" } else { "location" },
			"line": self.Line,
			"location": self.Location,
			"loop": self.Loop,
			"message": self.Message,
			"regexp": self.Source,
			"severity": self.Severity,
		})
	}
}

/// Reads one capture group, trimmed, or `None` when the index is absent or the
/// group did not participate.
fn CaptureOf(Captures:&regex::Captures, Index:Option<usize>) -> Option<String> {

	let Index = Index?;

	Captures.get(Index).map(|Matched| Matched.as_str().trim().to_string())
}

use serde_json::{Value, json};

use regex::Regex;
