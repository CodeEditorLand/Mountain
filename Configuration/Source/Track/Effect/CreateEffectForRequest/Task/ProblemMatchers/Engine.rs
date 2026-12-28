//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Engine: streaming problem-matcher engine
//!
//! ## Contract
//!
//! - `Struct`: per-run engine holding the resolved `Matchers`, one multi-line
//!   state per matcher, the background/watching active phase per matcher, the
//!   accumulated `Problems` and `HasErrors`.
//! - `New(Vec<Matcher::Struct>) -> Struct`: builds an engine; an empty matcher
//!   list is a no-op engine that reports no problems and `hasErrors: false`. A
//!   watching matcher starts active when its `background.activeOnStart` is
//!   true, otherwise inactive.
//! - `PushLine(&str)`: runs every matcher against one output line. Single-line
//!   matchers emit at most one problem per line; multi-line matchers advance
//!   through their pattern sequence, emit when the last pattern matches and
//!   keep the base captures for a looped last pattern so every subsequent
//!   matching line emits another problem for the same file. A non-matching
//!   continuation line resets the state and is retried as a fresh first
//!   pattern. Background/watching phases run first: a line matching a watching
//!   matcher's `beginsPattern` while inactive flips it active, and a line
//!   matching its `endsPattern` while active flips it inactive; either
//!   transition consumes the line (no problem matcher scans it), matching VS
//!   Code's `WatchingProblemCollector`. A line that matches while the matcher
//!   is already in that phase does not transition and is scanned normally.
//! - `HasErrors() -> bool`: true once an emitted problem has severity `Error`.
//! - `Report() -> Value`: `{ hasErrors, matchers, problems }` where `matchers`
//!   are the resolved definitions stored at spawn and `problems` are the
//!   emitted markers in output order. A watching matcher's reported definition
//!   additionally carries its current `active` phase flag.
//! - `DrainWatching() -> Vec<Watching::Transition>`: returns and clears the
//!   begin/end watching transitions recorded since the last drain, carrying the
//!   matcher owner, the optional captured `file` group and the matcher's
//!   `fileLocation` so the task publisher can clean the previously published
//!   markers for that file (or for every marker of the owner when no file was
//!   captured).
//! - `ClearProblems(Owner, Option<File>) -> Vec<Problem::Struct>`: removes the
//!   emitted problems matching the owner and optional captured file, recomputes
//!   `HasErrors` and returns the removed markers so the publisher can clear
//!   their diagnostics. Used by the watching cleanup path; problems for other
//!   owners/files stay in the report.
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
//! - Watching `active` drives line consumption and reporting only; problem
//!   patterns are still scanned while a watching matcher is inactive, and the
//!   engine does not publish or clean diagnostics itself. The task publisher
//!   drains transitions and clears markers after every output line.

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

	Transitions:Vec<super::Watching::Transition>,
}

#[derive(Clone, Default)]
struct State {

	Active:bool,

	Next:usize,

	Data:Data::Struct,

	WatchingActive:bool,
}

impl Struct {

	/// Builds an engine over the resolved matchers.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn New(
		Matchers:Vec<Matcher::Struct>,
	) -> Self {
		let States = Matchers
			.iter()
			.map(|Matcher| {
				State {
					WatchingActive:Matcher
						.Watching
						.as_ref()
						.map(|Watching| Watching.ActiveOnStart)
						.unwrap_or(false),

					..State::default()
				}
			})
			.collect();

		Self {
			HasErrors:false,

			Matchers,

			Problems:Vec::new(),

			States,

			Transitions:Vec::new(),
		}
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

	/// Returns and clears the watching phase transitions recorded since the
	/// last drain.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn DrainWatching(
		&mut self,
	) -> Vec<super::Watching::Transition> {
		std::mem::take(&mut self.Transitions)
	}

	/// Removes the emitted problems matching `Owner` and optional captured
	/// `File`, recomputes `HasErrors` and returns the removed markers.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn ClearProblems(
		&mut self,

		Owner:&str,

		File:Option<&str>,
	) -> Vec<Problem::Struct> {
		let mut Removed = Vec::new();

		self.Problems.retain(|Problem| {
			let Matches = Problem.Owner == Owner
				&& File.map_or(true, |Name| Problem.File.as_str() == Name);

			if Matches {
				Removed.push(Problem.clone());
			}

			!Matches
		});

		self.HasErrors = self
			.Problems
			.iter()
			.any(|Problem| Problem.Severity == Severity::Enum::Error);

		Removed
	}

	/// Feeds one output line through every matcher.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn PushLine(
		&mut self,

		Line:&str,
	) {
		if self.AdvanceWatching(Line) {
			return;
		}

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

					if let Some(Problem) = BuildProblem(
						Matcher,

						Pattern.FileOnly
							|| (Captured.Location.is_none()
								&& Captured.Line.is_none()
								&& Captured.File.is_some()),

						&Captured,
					) {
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

	/// Advances background/watching phases for one line. Returns `true` when a
	/// matcher transitioned phase, in which case the line is consumed.
	fn AdvanceWatching(&mut self, Line:&str) -> bool {
		let mut Began = false;

		for Index in 0..self.Matchers.len() {
			let Matcher = &self.Matchers[Index];

			let Some(Watching) = &Matcher.Watching else {
				continue;
			};

			if !Watching.Begins.Match(Line) {
				continue;
			}

			let State = &mut self.States[Index];

			if State.WatchingActive {
				continue;
			}

			State.WatchingActive = true;

			self.Transitions.push(super::Watching::Transition {
				Kind:super::Watching::Kind::Begin,
				Owner:Matcher.Owner.clone(),
				File:Watching.Begins.CaptureFile(Line),
				FileLocation:Matcher.FileLocation,
				ApplyTo:Matcher.ApplyTo,
			});

			Began = true;
		}

		if Began {
			return true;
		}

		let mut Ended = false;

		for Index in 0..self.Matchers.len() {
			let Matcher = &self.Matchers[Index];

			let Some(Watching) = &Matcher.Watching else {
				continue;
			};

			if !Watching.Ends.Match(Line) {
				continue;
			}

			let State = &mut self.States[Index];

			if !State.WatchingActive {
				continue;
			}

			State.WatchingActive = false;

			self.Transitions.push(super::Watching::Transition {
				Kind:super::Watching::Kind::End,
				Owner:Matcher.Owner.clone(),
				File:Watching.Ends.CaptureFile(Line),
				FileLocation:Matcher.FileLocation,
				ApplyTo:Matcher.ApplyTo,
			});

			Ended = true;
		}

		Ended
	}

	/// Serializes the matcher definitions, emitted problems and error flag.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Report(
		&self,
	) -> Value {
		json!({
			"hasErrors": self.HasErrors,
			"matchers": self.Matchers.iter().enumerate().map(|(Index, Matcher)| {
				let mut Definition = Matcher.ToJSON();

				if Matcher.Watching.is_some() {
					if let Some(Object) = Definition.as_object_mut() {
						Object.insert(
							"active".to_string(),

							json!(self.States[Index].WatchingActive),
						);
					}
				}

				Definition
			}).collect::<Vec<_>>(),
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

		match (StartColumn, NumberOf(Data.EndColumn.as_deref())) {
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

	Some(Problem::Struct {
		Code:Data
			.Code
			.as_deref()
			.map(str::trim)
			.filter(|Text| !Text.is_empty())
			.map(str::to_string),
		Column,
		EndColumn,
		EndLine,
		File,
		Line,
		Message,
		Owner:Matcher.Owner.clone(),
		Severity,
		Source:Matcher.Source.clone(),
		FileLocation:Matcher.FileLocation,
		ApplyTo:Matcher.ApplyTo,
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
		Some((
			StartLine,

			StartColumn,

			Parts[2].trim().parse::<u32>().ok()?,

			Parts[3].trim().parse::<u32>().ok()?,
		))
	} else {
		Some((StartLine, StartColumn, StartLine, StartColumn))
	}
}
