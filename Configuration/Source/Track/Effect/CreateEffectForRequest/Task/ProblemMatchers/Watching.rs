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
//! - `Pattern::CaptureFile(&str) -> Option<String>`: extracts the captured file
//!   path from the pattern's `file` capture group, when it participated in the
//!   match.
//! - `Struct::ToJSON(&self) -> Value`: `{ activeOnStart, beginsPattern,
//!   endsPattern }` with each pattern's `regexp` source and `file` index.
//! - `Transition::Struct`: one begin/end phase transition (`Kind`, `Owner`,
//!   optional captured `File`, and the owning matcher's `FileLocation`) for
//!   marker cleanup by the task publisher.
//!
//! ## Limits
//!
//! - Captured file paths are returned as raw text; resolving them to document
//!   URIs belongs to the diagnostics publisher.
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
				let File = Map
					.get("file")
					.and_then(Value::as_u64)
					.map(|Group| Group as usize);

				(Map.get("regexp")?.as_str()?.to_string(), File)
			},

			_ => return None,
		};

		if Source.is_empty() {
			return None;
		}

		let Regexp = Hosted::Regex::Compile::Fn(&Source).ok()?;

		Some(Self { File:Some(File.unwrap_or(1)), Regexp, Source })
	}

	/// Whether `Line` matches this pattern.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Match(
		&self,

		Line:&str,
	) -> bool {
		self.Regexp.is_match(Line)
	}

	/// Extracts the captured file path from the `file` capture group.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn CaptureFile(
		&self,

		Line:&str,
	) -> Option<String> {
		let Group = self.File?;

		let Captures = self.Regexp.captures(Line)?;

		Captures
			.get(Group)
			.map(|Matched| Matched.as_str().trim().to_string())
			.filter(|Text| !Text.is_empty())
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

		if let (Some(Begins), Some(Ends)) = (
			LegacyBegins,

			Map.get("watchedTaskEndsRegExp").and_then(Value::as_str).and_then(
				|Text| Pattern::Compile(&Value::String(Text.to_string())),
			),
		) {
			return Some(Self { ActiveOnStart:false, Begins, Ends });
		}

		let Monitor = Map
			.get("background")
			.filter(|Monitor| Monitor.is_object())
			.or_else(|| {
				Map.get("watching").filter(|Monitor| Monitor.is_object())
			})?;

		Some(Self {
			ActiveOnStart:Monitor
				.get("activeOnStart")
				.and_then(Value::as_bool)
				.unwrap_or(false),
			Begins:Pattern::Compile(Monitor.get("beginsPattern")?)?,
			Ends:Pattern::Compile(Monitor.get("endsPattern")?)?,
		})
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

/// Which way a watching matcher transitioned on one output line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {

	/// Inactive -> active (`beginsPattern` matched).
	Begin,

	/// Active -> inactive (`endsPattern` matched).
	End,
}

/// One watching phase transition emitted by the engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transition {

	/// Direction of the transition.
	pub Kind:Kind,

	/// Matcher owner whose published markers are affected.
	pub Owner:String,

	/// Captured `file` group of the begin/end pattern, when present.
	pub File:Option<String>,

	/// Resolution mode of the owning matcher.
	pub FileLocation:super::FileLocation::Enum,

	/// Publication scope of the owning matcher.
	pub ApplyTo:super::ApplyTo::Enum,
}

use regex::Regex;

use serde_json::{Value, json};
