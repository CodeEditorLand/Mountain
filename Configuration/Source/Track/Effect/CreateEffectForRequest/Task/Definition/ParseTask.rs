//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition::ParseTask: spawnable task parser
//!
//! ## Contract
//!
//! - `Fn(&Value, u64) -> Option<TaskSpec::Struct>`: extracts a spawnable task
//!   from the `Task.Execute` payload, or `None` when the task must be delegated
//!   to Cocoon.
//! - Accepts `{ task: {...} }` and a bare task DTO; a bare DTO may carry both
//!   `definition` and `execution`.
//! - Reads the task's problem matchers from `problemMatchers` (array or single
//!   value) and falls back to the task definition's `problemMatchers` or the
//!   singular `problemMatcher` spelling (a single string/object becomes a
//!   one-element list).
//!
//! ## Limits
//!
//! - Does not validate the payload; a task with no `command`/`commandLine`/
//!   `process` declines.

/// Extracts a spawnable task from the `Task.Execute` payload, or `None` when
/// the task must be delegated to Cocoon.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn Fn(
	Raw:&Value,

	DefaultID:u64,
) -> Option<super::TaskSpec::Struct> {
	// Accept `{ task: {...} }` and a bare task DTO. A bare DTO may carry both
	// `definition` and `execution`; keeping `Raw` as the task is what lets the
	// execution block be read (the previous `definition` fallback dropped it).
	let Task = Raw.get("task").filter(|Inner| Inner.is_object()).unwrap_or(Raw);

	let Execution = Task.get("execution").filter(|Inner| Inner.is_object());

	let Definition = Task
		.get("definition")
		.filter(|Inner| Inner.is_object())
		.unwrap_or(Task);

	let CommandLine = super::StringValue::Fn(
		Execution
			.and_then(|Inner| Inner.get("commandLine"))
			.or_else(|| Definition.get("commandLine")),
	);

	let ProcessCommand = super::StringValue::Fn(
		Execution
			.and_then(|Inner| Inner.get("process"))
			.or_else(|| Definition.get("process")),
	);

	let ShellCommand = super::StringValue::Fn(
		Execution
			.and_then(|Inner| Inner.get("command"))
			.or_else(|| Definition.get("command")),
	);

	// `execution.commandLine` is a shell line by definition; a `process`
	// execution is direct; everything else with a command runs via the shell
	// unless the task type says `process`.
	let Shell = CommandLine.is_some()
		|| (ProcessCommand.is_none()
			&& Definition.get("type").and_then(Value::as_str).unwrap_or("")
				!= "process");

	let Command = ShellCommand
		.or(ProcessCommand)
		.or_else(|| super::StringValue::Fn(Definition.get("command")))?;

	let Args = {
		let ExecutionArgs = super::StringList::Fn(
			Execution.and_then(|Inner| Inner.get("args")),
		);

		if ExecutionArgs.is_empty() {
			super::StringList::Fn(Definition.get("args"))
		} else {
			ExecutionArgs
		}
	};

	let Options = Execution
		.and_then(|Inner| Inner.get("options"))
		.or_else(|| Definition.get("options"));

	let Cwd = Options
		.and_then(|Inner| Inner.get("cwd"))
		.and_then(Value::as_str)
		.filter(|Text| !Text.trim().is_empty())
		.map(str::to_string);

	let Name = Raw
		.get("name")
		.and_then(Value::as_str)
		.or_else(|| Task.get("name").and_then(Value::as_str))
		.or_else(|| Definition.get("name").and_then(Value::as_str))
		.or_else(|| Definition.get("label").and_then(Value::as_str))
		.unwrap_or("Task")
		.to_string();

	let Source = {
		let RawSource = super::SourceLabel::Fn(Raw.get("source"));

		if RawSource.is_empty() {
			let TaskSource = super::SourceLabel::Fn(Task.get("source"));

			if TaskSource.is_empty() {
				super::SourceLabel::Fn(Definition.get("source"))
			} else {
				TaskSource
			}
		} else {
			RawSource
		}
	};

	let RunID = Raw
		.get("_id")
		.and_then(super::super::Commands::ExecutionID::Fn)
		.or_else(|| {
			Raw.get("id").and_then(super::super::Commands::ExecutionID::Fn)
		})
		.or_else(|| {
			Task.get("_id").and_then(super::super::Commands::ExecutionID::Fn)
		})
		.or_else(|| {
			Task.get("id").and_then(super::super::Commands::ExecutionID::Fn)
		})
		.unwrap_or(DefaultID);

	Some(super::TaskSpec::Struct {
		Args,
		Command,
		CommandLine,
		Cwd,
		Definition:Definition.clone(),
		Env:{
			let Eliminated:Vec<(String, String)> = Options
				.and_then(|Inner| Inner.get("env"))
				.and_then(Value::as_object)
				.map(|Map| {
					Map.iter()
						.filter_map(|(Key, Value)| {
							Value
								.as_str()
								.map(|Text| (Key.clone(), Text.to_string()))
						})
						.collect()
				})
				.unwrap_or_default();

			Eliminated
		},
		Name,
		ProblemMatchers:{
			let Candidates = [
				Task.get("problemMatchers"),
				Task.get("problemMatcher"),
				Definition.get("problemMatchers"),
				Definition.get("problemMatcher"),
			];

			let Arrays:Vec<&Value> = Candidates
				.iter()
				.flatten()
				.filter(|Matchers| Matchers.is_array())
				.copied()
				.collect();

			let RawMatchers = Arrays
				.iter()
				.find(|Matchers| {
					Matchers
						.as_array()
						.map(|List| !List.is_empty())
						.unwrap_or(false)
				})
				.copied()
				.or_else(|| Arrays.first().copied())
				.or_else(|| {
					Candidates
						.iter()
						.flatten()
						.find(|Matchers| {
							Matchers.is_string() || Matchers.is_object()
						})
						.copied()
				});

			match RawMatchers {
				Some(Value::Array(Matchers)) => Matchers.clone(),

				Some(Matcher @ (Value::String(_) | Value::Object(_))) => {
					vec![Matcher.clone()]
				},

				_ => Vec::new(),
			}
		},
		RunID,
		Shell,
		Source,
	})
}

use serde_json::Value;
