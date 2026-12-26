//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Engine: streaming problem-matcher engine
//!
//! ## Contract
//!
//! - `Struct`: per-run engine holding the resolved `Matchers`, one multi-line
//!   state per matcher, the accumulated `Problems` and `HasErrors`.
//! - `New(Vec<Matcher::Struct>) -> Struct`: builds an engine; an empty matcher
//!   list is a no-op engine that reports no problems and `hasErrors: false`.
//! - `PushLine(&str)`: runs every matcher against one output line. Single-line
//!   matchers emit at most one problem per line; multi-line matchers advance
//!   through their pattern sequence, emit when the last pattern matches and
//!   keep the base captures for a looped last pattern so every subsequent
//!   matching line emits another problem for the same file. A non-matching
//!   continuation line resets the state and is retried as a fresh first
//!   pattern.
//! - `HasErrors() -> bool`: true once an emitted problem has severity `Error`.
//! - `Report() -> Value`: `{ hasErrors, matchers, problems }` where `matchers`
//!   are the resolved definitions stored at spawn and `problems` are the
//!   emitted markers in output order.
//!
//! ## Limits
//!
//! - Requires a non-empty file and message capture to emit a problem (VS Code's
//!   `getMarkerMatch` rule); a location-kind pattern with no parseable
//!   line/location emits nothing.
//! - Multi-line state is per matcher, so interleaved output from concurrent
//!   tasks sharing one engine is not isolated (each run owns one engine).
//! - A looped pattern stays active until a non-matching line or the stream
//!   ends; `Report` does not need a final flush because every loop match emits
//!   immediately.

use serde_json::{Value, json};

use super::{Data, Matcher, Problem, Severity};

/// Streaming per-run problem-matcher engine.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)
struct Struct
{
	Matchers:Vec<Matcher::Struct>,

	States:Vec<State>,

	Problems:Vec<Problem::Struct>,

	HasErrors:bool,
}

#[derive(Clone, Default)]
struct State {
	Active:bool,

	Next:usize,

	Data:Data::Struct,
}

impl Struct {
	/// Builds an engine over the resolved matchers.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn New(
		Matchers:Vec<Matcher::Struct>,
	) -> Self {
		let States = Matchers.iter().map(|_| State::default()).collect();

		Self { HasErrors:false, Matchers, Problems:Vec::new(), States }
	}

	/// Returns the resolved matcher definitions.
	#[allow(dead_code)]
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Matchers(
		&self,
	) -> &[Matcher::Struct] {
		&self.Matchers
	}

	/// Returns the emitted problems in output order.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Problems(
		&self,
	) -> &[Problem::Struct] {
		&self.Problems
	}

	/// Whether any emitted problem has severity `Error`.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn HasErrors(
		&self,
	) -> bool {
		self.HasErrors
	}

	/// Feeds one output line through every matcher.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn PushLine(
		&mut self,

		Line:&str,
	) {
		let mut Emitted:Vec<Problem::Struct> = Vec::new();

		for Index in 0..self.Matchers.len() {
			let Matcher = &self.Matchers[Index];

			if Matcher.Patterns.is_empty() {
				continue;
			}

			if Matcher.Patterns.len() == 1 {
				let Pattern = &Matcher.Patterns[0];

				if let Some(Captures) = Pattern.Match(Line) {
					let mut Captured = Data::Struct::default();

					Pattern.Fill(&mut Captured, &Captures);

					let FileOnly = Pattern.FileOnly
						|| (Captured.Location.is_none()
							&& Captured.Line.is_none()
							&& Captured.File.is_some());

					if let Some(Problem) =
						BuildProblem(Matcher, FileOnly, &Captured)
					{
						Emitted.push(Problem);
					}
				}

				continue;
			}

			let Last = Matcher.Patterns.len() - 1;

			let State = &mut self.States[Index];

			if State.Active {
				let NextIndex = State.Next.min(Last);

				let Pattern = &Matcher.Patterns[NextIndex];

				if let Some(Captures) = Pattern.Match(Line) {
					let mut Captured = State.Data.clone();

					Pattern.Fill(&mut Captured, &Captures);

					if NextIndex == Last {
						let FileOnly = Matcher.Patterns[0].FileOnly;

						if let Some(Problem) =
							BuildProblem(Matcher, FileOnly, &Captured)
						{
							Emitted.push(Problem);
						}

						if !Pattern.Loop {
							State.Active = false;

							State.Next = 0;

							State.Data = Data::Struct::default();
						}
					} else {
						State.Data = Captured;

						State.Next = NextIndex + 1;
					}

					continue;
				}

				State.Active = false;

				State.Next = 0;

				State.Data = Data::Struct::default();
			}

			let First = &Matcher.Patterns[0];

			if let Some(Captures) = First.Match(Line) {
				State.Data = Data::Struct::default();

				First.Fill(&mut State.Data, &Captures);

				State.Active = true;

				State.Next = 1;
			}
		}

		for Problem in Emitted {
			if Problem.Severity == Severity::Enum::Error {
				self.HasErrors = true;
			}

			self.Problems.push(Problem);
		}
	}

	/// Serializes the matcher definitions, emitted problems and error flag.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Report(
		&self,
	) -> Value {
		json!({
			"hasErrors": self.HasErrors,
			"matchers": self.Matchers.iter().map(Matcher::Struct::ToJSON).collect::<Vec<_>>(),
			"problems": self.Problems.iter().map(Problem::Struct::ToJSON).collect::<Vec<_>>(),
		})
	}
}

/// Builds a marker from accumulated capture data, or `None` when the required
/// file/message/location fields are missing.
fn BuildProblem(
	Matcher:&Matcher::Struct,

	FileOnly:bool,

	Data:&Data::Struct,
) -> Option<Problem::Struct> {
	let File = Data
		.File
		.as_deref()
		.map(str::trim)
		.filter(|Text| !Text.is_empty())?
		.to_string();

	let Message = Data
		.Message
		.as_deref()
		.map(str::trim)
		.filter(|Text| !Text.is_empty())?
		.to_string();

	let (Line, Column, EndLine, EndColumn) = if FileOnly {
		(0, 0, 0, 0)
	} else if let Some(Location) = Data.Location.as_deref() {
		ParseLocation(Location)?
	} else {
		let StartLine = NumberOf(Data.Line.as_deref())?;

		let StartColumn = NumberOf(Data.Column.as_deref());

		let EndLine = NumberOf(Data.EndLine.as_deref());

		let EndColumn = NumberOf(Data.EndColumn.as_deref());

		match (StartColumn, EndColumn) {
			(Some(StartColumn), Some(EndColumn)) => {
				(
					StartLine,
					StartColumn,
					EndLine.unwrap_or(StartLine),
					EndColumn,
				)
			},

			(Some(StartColumn), None) => {
				(StartLine, StartColumn, StartLine, StartColumn)
			},

			(None, _) => (StartLine, 1, StartLine, i32::MAX as u32),
		}
	};

	let Severity = Data
		.Severity
		.as_deref()
		.and_then(Severity::Enum::FromText)
		.unwrap_or(Matcher.Severity);

	let Code = Data
		.Code
		.as_deref()
		.map(str::trim)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string);

	Some(Problem::Struct {
		Code,
		Column,
		EndColumn,
		EndLine,
		File,
		Line,
		Message,
		Owner:Matcher.Owner.clone(),
		Severity,
		Source:Matcher.Source.clone(),
	})
}

/// Parses a numeric capture into a `u32`, or returns `None`.
fn NumberOf(Text:Option<&str>) -> Option<u32> {
	Text?.trim().parse::<u32>().ok()
}

/// Parses VS Code's composite location text (`line`, `line,column` or
/// `line,column,endLine,endColumn`).
fn ParseLocation(Text:&str) -> Option<(u32, u32, u32, u32)> {
	let Parts:Vec<&str> = Text.trim().split(',').collect();

	if Parts.is_empty() || Parts.len() > 4 {
		return None;
	}

	let StartLine = Parts[0].trim().parse::<u32>().ok()?;

	if Parts.len() == 1 {
		return Some((StartLine, 1, StartLine, i32::MAX as u32));
	}

	let StartColumn = Parts[1].trim().parse::<u32>().ok()?;

	if Parts.len() > 3 {
		let EndLine = Parts[2].trim().parse::<u32>().ok()?;

		let EndColumn = Parts[3].trim().parse::<u32>().ok()?;

		Some((StartLine, StartColumn, EndLine, EndColumn))
	} else {
		Some((StartLine, StartColumn, StartLine, StartColumn))
	}
}
