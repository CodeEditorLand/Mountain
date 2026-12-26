//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Watching: background/watching matcher phases
//!
//! ## Contract
//!
//! - `Pattern::Compile(&Value) -> Option<Pattern>`: compiles a `beginsPattern`
//!   / `endsPattern` given as a regexp string or `{ regexp, file? }`; `file`
//!   defaults to capture group `1` (VS Code's `createWatchingPattern`).
//! - `Struct::FromMatcher(&Map) -> Option<Struct>`: reads a matcher's
//!   `background` (or deprecated `watching`) monitor object, or the legacy
//!   `watchedTaskBeginsRegExp` + `watchedTaskEndsRegExp` pair. Both begin and
//!   end patterns must compile; `activeOnStart` defaults to `false` (legacy
//!   pairs always start inactive). A partial or invalid monitor returns `None`
//!   so the caller can keep the base matcher's watching state.
//! - `Pattern::Match(&str) -> bool`: whether a line matches the pattern.
//! - `Struct::ToJSON(&self) -> Value`: `{ activeOnStart, beginsPattern,
//!   endsPattern }` with each pattern's `regexp` source and `file` index.
//!
//! ## Limits
//!
//! - The `file` capture is recorded for parity with VS Code's schema but not
//!   used for marker cleanup: captured file paths are not resolved here.
//! - Regexp flags are not supported in watching patterns (VS Code compiles them
//!   with `new RegExp(value)` without flags too).

/// One compiled begin/end pattern of a background matcher.
#[derive(Clone)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)
struct Pattern
{
	/// Original regexp source text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Source:
		String,

	/// Compiled regular expression.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Regexp:
		Regex,

	/// Capture group index of the optional file path.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) File:
		Option<usize>,
}

impl Pattern {
	/// Compiles one watching pattern from a string or `{ regexp, file }`.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Compile(
		Value:&Value,
	) -> Option<Self> {
		let (Source, File) = match Value {
			Value::String(Text) => (Text.clone(), None),

			Value::Object(Map) => {
				let Source = Map.get("regexp")?.as_str()?.to_string();

				let File = Map
					.get("file")
					.and_then(Value::as_u64)
					.map(|Group| Group as usize);

				(Source, File)
			},

			_ => return None,
		};

		if Source.is_empty() {
			return None;
		}

		let Regexp = regex::Regex::new(&Source).ok()?;

		Some(Self { File:Some(File.unwrap_or(1)), Regexp, Source })
	}

	/// Whether `Line` matches this pattern.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Match(
		&self,

		Line:&str,
	) -> bool {
		self.Regexp.is_match(Line)
	}

	/// Serializes the pattern definition.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn ToJSON(
		&self,
	) -> Value {
		json!({
			"file": self.File,
			"regexp": self.Source,
		})
	}
}

/// A matcher's background/watching phase monitor.
#[derive(Clone)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)
struct Struct
{
	/// Whether the matcher starts active.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) ActiveOnStart:
		bool,

	/// Pattern whose transition to active consumes the line.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Begins:
		Pattern,

	/// Pattern whose transition to inactive consumes the line.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Ends:
		Pattern,
}

impl Struct {
	/// Parses the background/watching monitor of a matcher object.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn FromMatcher(
		Map:&serde_json::Map<String, Value>,
	) -> Option<Self> {
		// Legacy `watchedTaskBeginsRegExp`/`watchedTaskEndsRegExp` pair.
		let LegacyBegins = Map
			.get("watchedTaskBeginsRegExp")
			.and_then(Value::as_str)
			.and_then(|Text| {
				Pattern::Compile(&Value::String(Text.to_string()))
			});

		let LegacyEnds =
			Map.get("watchedTaskEndsRegExp").and_then(Value::as_str).and_then(
				|Text| Pattern::Compile(&Value::String(Text.to_string())),
			);

		if let (Some(Begins), Some(Ends)) = (LegacyBegins, LegacyEnds) {
			return Some(Self { ActiveOnStart:false, Begins, Ends });
		}

		let Monitor = Map
			.get("background")
			.filter(|Monitor| Monitor.is_object())
			.or_else(|| {
				Map.get("watching").filter(|Monitor| Monitor.is_object())
			})?;

		let Begins = Pattern::Compile(Monitor.get("beginsPattern")?)?;

		let Ends = Pattern::Compile(Monitor.get("endsPattern")?)?;

		let ActiveOnStart = Monitor
			.get("activeOnStart")
			.and_then(Value::as_bool)
			.unwrap_or(false);

		Some(Self { ActiveOnStart, Begins, Ends })
	}

	/// Serializes the monitor definition.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn ToJSON(
		&self,
	) -> Value {
		json!({
			"activeOnStart": self.ActiveOnStart,
			"beginsPattern": self.Begins.ToJSON(),
			"endsPattern": self.Ends.ToJSON(),
		})
	}
}

use regex::Regex;
use serde_json::{Value, json};
