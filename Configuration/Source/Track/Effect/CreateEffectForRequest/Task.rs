//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task: task methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for `Task.Fetch`, `Task.Execute`,
//!   `Task.Terminate`, `terminate_task` and the MainThread task methods
//!   `fetchTasks`, `executeTask`, `terminateTask`, `createTaskId`,
//!   `customExecutionComplete`, `getTaskExecution`,
//!   `registerSupportedExecutions` and `registerTaskSystem`.
//! - `HandlesCommand(&str) -> bool` and `RouteCommand(&Arc<RunTime>, &str,
//!   &[Value]) -> Option<Result<Value, String>>`: route the native IPC task
//!   commands (`tasks:executeTask`/`tasks.executeTask`,
//!   `tasks:fetchTasks`/`tasks:getTasks`, `tasks:taskExecutions`,
//!   `tasks:getTaskExecution` and the Grove
//!   `tasks.registerTaskProvider`/`tasks.unregisterTaskProvider` notifications)
//!   through the same `FetchTasks`/`ExecuteTask`/ `Tasks::Trait` paths; an
//!   unclaimed wire returns `None` so the caller can relay it to Cocoon.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `Task.Fetch` sends the stored provider list (`handle`, `type`) with the
//!   filter to `ExtHostTaskService$fetchTasks` (5000 ms), which Cocoon maps to
//!   `ExtHostTask.$provideTasks(handle, validTypes)` for each provider. Every
//!   returned task gets a stable `_id` (`task-<run-id>`) and is stored in
//!   `ApplicationState.Feature.Tasks.TaskDefinitions`; a provider failure is
//!   returned as an explicit error instead of silently becoming `[]`.
//! - `Task.Execute` sends a non-locally-spawnable task with its run id and the
//!   stored provider list to `ExtHostTaskService$executeTask` (30000 ms), which
//!   emits the ext-host start lifecycle; the execution is recorded as `running`
//!   in `ApplicationState.Feature.Tasks` with its stable task id.
//! - `Task.Terminate`/`terminate_task` sends a non-local execution to
//!   `ExtHostTaskService$terminateTask` (5000 ms), which emits the ext-host end
//!   lifecycle; the execution state becomes `ended`.
//! - The bare MainThread spellings share those arms; `createTaskId` remembers
//!   the canonical task signature and returns a stable `task-<id>` (reusing an
//!   earlier id for the same signature), `getTaskExecution` resolves a task
//!   handle or DTO to `{ id, task }` using the stored definition and signature,
//!   `customExecutionComplete` records the custom execution result, marks the
//!   execution `ended` with its exit code, emits `sky://task/completed` and
//!   sends `$onDidEndTaskProcess`/`$onDidEndTask`,
//!   `registerSupportedExecutions`/`registerTaskSystem` store their flags and
//!   task-system descriptors in `ApplicationState.Feature.MainThread.Services`.
//! - `Task.Execute` MUST run a `shell`/`process` task locally in Mountain when
//!   the payload carries a `command`/`commandLine` (or `execution.command`,
//!   `execution.commandLine` or `execution.process`): spawn it with
//!   `tokio::process::Command`, register its run id and pid in
//!   `ApplicationState.Feature.Tasks`, stream stdout/stderr line-by-line into
//!   an output channel through `Output::Manager::Trait`, notify Cocoon
//!   `$onWillStartTask` / `$onDidStartTask` / `$onDidStartTaskProcess`, and on
//!   exit mark the run `ended` with its exit code and emit
//!   `sky://task/completed` plus `$onDidEndTaskProcess` / `$onDidEndTask`.
//! - A local task whose definition carries a non-empty `problemMatchers` list
//!   reports `hasDefinedMatchers: true` with that list on the start DTO and
//!   sends `$onDidStartTaskProblemMatchers` after `$onDidStartTaskProcess` and
//!   `$onDidEndTaskProblemMatchers` (with `hasErrors: exitCode != 0`) after
//!   `$onDidEndTaskProcess`; a task with no matchers sends neither.
//! - `Task.Execute` MUST fall back to the Cocoon proxy when the payload is not
//!   a locally spawnable task (extension-provided, custom execution or no
//!   command); Cocoon resolves the provider from the payload list or its Relay
//!   capture and refuses a type with no provider. A handle DTO is first
//!   resolved through the stored `TaskDefinitions` entry.
//! - `Task.Terminate`/`terminate_task` MUST kill a locally spawned process by
//!   pid (and answer `{ id, terminated: true }`) and fall back to the Cocoon
//!   proxy for every other execution.
//! - Refuses a method outside that set by returning `None` (mechanism: `match`
//!   in `Matches` and `CreateEffect`).
//! - Refuses an extension-host error by logging a warning and returning the
//!   explicit `Err` for `Task.Fetch`/`Task.Execute`/`Task.Terminate`; a
//!   provider exists must never degrade to an empty task list, a silent null or
//!   an empty acknowledgement.
//!
//! ## Limits
//!
//! - Shell tasks join `args` with best-effort quoting; Windows `cmd.exe`
//!   escaping of embedded quotes is not exact.
//! - Does not validate the filter, task or execution payloads.
//! - `Task.Execute` does not emit `sky://task/execute` (the dead channel was
//!   removed with its Sky listener and catalog row): a locally spawned task
//!   must not be started a second time by Sky's workbench task service.
//! - `fetchTasks`, `executeTask`, `getTaskExecution` and `terminateTask` are
//!   vanilla main-thread APIs (`MainThreadTask`), not `ExtHostTask` proxy
//!   methods. Cocoon's reverse bridge maps the legacy
//!   `ExtHostTaskService$fetchTasks`/`$executeTask`/`$getTaskExecution`/
//!   `$terminateTask` names to the ext-host side (`$provideTasks`,
//!   `$resolveTask`, `$onWillStartTask`/`$onDidStartTask`/
//!   `$onDidStartTaskProcess`, `$OnDidEndTask`).
//! - Extension/custom tasks started through the reverse `executeTask` route
//!   pass terminal id `0`; the route does not await their completion, which
//!   arrives later through `customExecutionComplete` or the provider's own end
//!   notification. Its process-started event carries the payload's
//!   `processId`/`pid` or `0` when no OS pid is available.
//! - A task whose type has no registered provider and no local command is
//!   refused with an explicit error; no local shell spawn is attempted.
//! - Problem matcher notifications only report the start/end markers for
//!   matchers declared on the task definition; Mountain does not run a matcher
//!   engine, so no `$onDidStartTaskProblemMatchers` fires for provider/custom
//!   tasks, and `hasErrors` is the process exit code rather than a scan of the
//!   task output.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is one of the task methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Task").contains(&MethodName)
}

/// Returns whether `MethodName` is an IPC task command routed natively by
/// `RouteCommand` (the remaining `tasks:*` wires stay on the Cocoon tier).
pub fn HandlesCommand(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"tasks:executeTask"
			| "tasks.executeTask"
			| "tasks:fetchTasks"
			| "tasks.fetchTasks"
			| "tasks:getTasks"
			| "tasks.getTasks"
			| "tasks:taskExecutions"
			| "tasks.taskExecutions"
			| "tasks:getTaskExecution"
			| "tasks.getTaskExecution"
			| "tasks.registerTaskProvider"
			| "tasks.unregisterTaskProvider"
			| "tasks.unregisterEvent"
	)
}

use std::{
	collections::HashMap,
	process::Stdio,
	sync::{Arc, Mutex, OnceLock},
};

use Common::{
	Environment::Requires::Trait as _,
	IPC::{DTO::Target, Provider::Trait as _},
	Output,
	Output::Manager::Trait as _,
	Tasks::Trait as _,
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::{
			Params::{StringAt, ValAt},
			Proxy::ProxyCocoon,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Live Mountain-spawned task processes: run id → OS pid.
static RunningTasks:OnceLock<Mutex<HashMap<u64, u32>>> = OnceLock::new();

/// Returns the process-wide running-task map, creating it on first use.
fn RunningTaskMap() -> &'static Mutex<HashMap<u64, u32>> {
	RunningTasks.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A task definition flattened into what a local process spawn needs.
struct TaskSpec {
	/// Run id used in `ApplicationState.Feature.Tasks` and lifecycle events.
	RunID:u64,

	/// Display name (task label / name).
	Name:String,

	/// Task source label (extension or workspace).
	Source:String,

	/// Original task definition, preserved for lifecycle notifications.
	Definition:Value,

	/// Whether the command must run through a shell.
	Shell:bool,

	/// Pre-built shell command line (`commandLine` or joined
	/// `command`+`args`).
	CommandLine:Option<String>,

	/// Direct executable for `process` tasks.
	Command:String,

	/// Direct arguments for `process` tasks.
	Args:Vec<String>,

	/// Optional working directory.
	Cwd:Option<String>,

	/// Environment overrides.
	Env:Vec<(String, String)>,

	/// Problem matcher names declared on the task or its definition.
	ProblemMatchers:Vec<Value>,
}

/// Reads a string or `{ value }` quoting DTO into a non-empty string.
fn StringValue(Value:Option<&Value>) -> Option<String> {
	match Value {
		Some(Value::String(Text)) if !Text.trim().is_empty() => {
			Some(Text.clone())
		},

		Some(Value::Object(Map)) => {
			Map.get("value")
				.and_then(Value::as_str)
				.filter(|Text| !Text.trim().is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Reads an array of string or `{ value }` DTOs.
fn StringList(Value:Option<&Value>) -> Vec<String> {
	Value
		.and_then(Value::as_array)
		.map(|Array| {
			Array.iter().filter_map(|Item| StringValue(Some(Item))).collect()
		})
		.unwrap_or_default()
}

/// Reads a source label from a string or `{ label }` object.
fn SourceLabel(Value:Option<&Value>) -> String {
	match Value {
		Some(Value::String(Label)) => Label.clone(),

		Some(Value::Object(Map)) => {
			Map.get("label").and_then(Value::as_str).unwrap_or("").to_string()
		},

		_ => String::new(),
	}
}

/// Returns the stable string id used in task lifecycle events.
pub fn TaskEventID(ID:u64) -> String { format!("task-{}", ID) }

/// Parses a numeric or `task-<n>` task id.
pub fn ParseTaskID(Text:&str) -> Option<u64> {
	Text.parse::<u64>().ok().or_else(|| {
		Text.strip_prefix("task-").and_then(|Rest| Rest.parse::<u64>().ok())
	})
}

/// Reads an extHost task-provider handle from a number, numeric string or
/// `{ handle }` wrapper.
fn ProviderHandleOf(Value:&Value) -> Option<u32> {
	match Value {
		Value::Number(Number) => {
			Number.as_u64().and_then(|Raw| {
				(Raw <= u64::from(u32::MAX)).then_some(Raw as u32)
			})
		},

		Value::String(Text) => Text.parse::<u32>().ok(),

		Value::Object(Map) => {
			Map.get("handle").and_then(|Inner| ProviderHandleOf(Inner))
		},

		_ => None,
	}
}

/// Reads the run id from a number, numeric/`task-<n>` string or id-bearing
/// object.
fn ExecutionID(Value:&Value) -> Option<u64> {
	match Value {
		Value::Number(Number) => Number.as_u64(),

		Value::String(Text) => ParseTaskID(Text),

		Value::Object(Map) => {
			for Key in ["_id", "id", "taskId", "executionId", "task"] {
				if let Some(ID) =
					Map.get(Key).and_then(|Inner| ExecutionID(Inner))
				{
					return Some(ID);
				}
			}

			None
		},

		_ => None,
	}
}

/// Serializes a JSON value with object keys sorted so equal task DTOs always
/// produce the same signature.
fn CanonicalJSON(Value:&Value) -> String {
	match Value {
		Value::Object(Map) => {
			let mut Keys:Vec<&String> = Map.keys().collect();

			Keys.sort();

			let Parts:Vec<String> = Keys
				.into_iter()
				.filter_map(|Key| {
					Map.get(Key).map(|Inner| {
						format!(
							"{}:{}",
							serde_json::to_string(Key).unwrap_or_default(),
							CanonicalJSON(Inner)
						)
					})
				})
				.collect();

			format!("{{{}}}", Parts.join(","))
		},

		Value::Array(Items) => {
			format!(
				"[{}]",
				Items.iter().map(CanonicalJSON).collect::<Vec<_>>().join(",")
			)
		},

		_ => serde_json::to_string(Value).unwrap_or_default(),
	}
}

/// Builds a canonical signature for a task DTO, ignoring its transient ids.
fn TaskSignature(Task:&Value) -> String {
	let mut Copy = Task.clone();

	if let Some(Object) = Copy.as_object_mut() {
		for Key in ["_id", "id", "taskId", "executionId"] {
			Object.remove(Key);
		}
	}

	CanonicalJSON(&Copy)
}

/// Reads the task type from a task or handle DTO.
fn TaskTypeName(Task:&Value) -> String {
	let Inner =
		Task.get("task").filter(|Inner| Inner.is_object()).unwrap_or(Task);

	let Type = Inner
		.get("definition")
		.filter(|Inner| Inner.is_object())
		.and_then(|Definition| Definition.get("type"))
		.or_else(|| Inner.get("type"))
		.and_then(Value::as_str)
		.unwrap_or("");

	Type.to_string()
}

/// Resolves a handle DTO to its stored task definition; full task DTOs pass
/// through.
fn ResolveTaskDTO(
	RunTime:&crate::RunTime::ApplicationRunTime::ApplicationRunTime,

	Raw:&Value,
) -> Option<Value> {
	let State = &RunTime.Environment.ApplicationState.Feature.Tasks;

	let mut Task = Raw.clone();

	if let Some(Inner) = Task.get("task").filter(|Inner| Inner.is_object()) {
		Task = Inner.clone();
	}

	let HasDefinition =
		Task.get("definition").filter(|Inner| Inner.is_object()).is_some();

	let HasExecution = Task.get("execution").is_some()
		|| Task.get("command").is_some()
		|| Task.get("commandLine").is_some();

	if !HasDefinition && !HasExecution {
		let ID = ExecutionID(&Task)?;

		if let Some(Stored) = State.GetTask(ID) {
			return Some(Stored);
		}

		return State.Get(ID).map(|Entry| {
			json!({
				"_id": TaskEventID(ID),
				"definition": Entry
					.get("definition")
					.cloned()
					.unwrap_or_else(|| json!({})),
				"hasDefinedMatchers": false,
				"name": Entry.get("name").cloned().unwrap_or(Value::Null),
				"problemMatchers": [],
				"source": {
					"label": Entry.get("source").cloned().unwrap_or(Value::Null)
				},
			})
		});
	}

	Some(Task)
}

/// Assigns (or reuses) a stable run id and `_id` for a task DTO, storing it in
/// the task registry.
fn EnsureTaskID(
	RunTime:&crate::RunTime::ApplicationRunTime::ApplicationRunTime,

	Task:&mut Value,
) -> u64 {
	let State = &RunTime.Environment.ApplicationState.Feature.Tasks;

	let Signature = TaskSignature(Task);

	let ID = ExecutionID(Task)
		.or_else(|| State.TaskIDForSignature(&Signature))
		.unwrap_or_else(|| {
			let ID = State.NextID();

			State.RememberTaskSignature(Signature.clone(), ID);

			ID
		});

	if let Some(Object) = Task.as_object_mut() {
		Object.insert("_id".to_string(), json!(TaskEventID(ID)));
	}

	State.StoreTask(ID, Task.clone());

	ID
}

/// Assigns a stable id to one fetched task and stores its definition.
fn RegisterFetchedTask(
	RunTime:&crate::RunTime::ApplicationRunTime::ApplicationRunTime,

	Task:&Value,
) -> Value {
	let mut Stored = Task.clone();

	if !Stored.is_object() {
		return Stored;
	}

	let _ = EnsureTaskID(RunTime, &mut Stored);

	Stored
}

/// Extracts a spawnable task from the `Task.Execute` payload, or `None` when
/// the task must be delegated to Cocoon.
fn ParseTask(Raw:&Value, DefaultID:u64) -> Option<TaskSpec> {
	// Accept `{ task: {...} }` and a bare task DTO. A bare DTO may carry both
	// `definition` and `execution`; keeping `Raw` as the task is what lets the
	// execution block be read (the previous `definition` fallback dropped it).
	let Task = Raw.get("task").filter(|Inner| Inner.is_object()).unwrap_or(Raw);

	let Execution = Task.get("execution").filter(|Inner| Inner.is_object());

	let Definition = Task
		.get("definition")
		.filter(|Inner| Inner.is_object())
		.unwrap_or(Task);

	let Type = Definition.get("type").and_then(Value::as_str).unwrap_or("");

	let CommandLine = StringValue(
		Execution
			.and_then(|Inner| Inner.get("commandLine"))
			.or_else(|| Definition.get("commandLine")),
	);

	let ProcessCommand = StringValue(
		Execution
			.and_then(|Inner| Inner.get("process"))
			.or_else(|| Definition.get("process")),
	);

	let ShellCommand = StringValue(
		Execution
			.and_then(|Inner| Inner.get("command"))
			.or_else(|| Definition.get("command")),
	);

	// `execution.commandLine` is a shell line by definition; a `process`
	// execution is direct; everything else with a command runs via the shell
	// unless the task type says `process`.
	let Shell = CommandLine.is_some()
		|| (ProcessCommand.is_none() && Type != "process");

	let Command = ShellCommand
		.or(ProcessCommand)
		.or_else(|| StringValue(Definition.get("command")))?;

	let Args = {
		let ExecutionArgs =
			StringList(Execution.and_then(|Inner| Inner.get("args")));

		if ExecutionArgs.is_empty() {
			StringList(Definition.get("args"))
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

	let Env:Vec<(String, String)> = Options
		.and_then(|Inner| Inner.get("env"))
		.and_then(Value::as_object)
		.map(|Map| {
			Map.iter()
				.filter_map(|(Key, Value)| {
					Value.as_str().map(|Text| (Key.clone(), Text.to_string()))
				})
				.collect()
		})
		.unwrap_or_default();

	let Name = Raw
		.get("name")
		.and_then(Value::as_str)
		.or_else(|| Task.get("name").and_then(Value::as_str))
		.or_else(|| Definition.get("name").and_then(Value::as_str))
		.or_else(|| Definition.get("label").and_then(Value::as_str))
		.unwrap_or("Task")
		.to_string();

	let Source = {
		let RawSource = SourceLabel(Raw.get("source"));

		if RawSource.is_empty() {
			let TaskSource = SourceLabel(Task.get("source"));

			if TaskSource.is_empty() {
				SourceLabel(Definition.get("source"))
			} else {
				TaskSource
			}
		} else {
			RawSource
		}
	};

	let RunID = Raw
		.get("_id")
		.and_then(ExecutionID)
		.or_else(|| Raw.get("id").and_then(ExecutionID))
		.or_else(|| Task.get("_id").and_then(ExecutionID))
		.or_else(|| Task.get("id").and_then(ExecutionID))
		.unwrap_or(DefaultID);

	Some(TaskSpec {
		Args,
		Command,
		CommandLine,
		Cwd,
		Definition:Definition.clone(),
		Env,
		Name,
		ProblemMatchers:Task
			.get("problemMatchers")
			.filter(|Matchers| Matchers.is_array())
			.or_else(|| Definition.get("problemMatchers"))
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default(),
		RunID,
		Shell,
		Source,
	})
}

/// Best-effort argument quoting for a shell command line.
fn QuoteArg(Arg:&str) -> String {
	if Arg.is_empty() {
		return "\"\"".to_string();
	}

	let NeedsQuote = Arg.chars().any(|Character| {
		Character.is_whitespace()
			|| matches!(
				Character,
				'"' | '\'' | '&' | '|' | '<' | '>' | '^' | '%'
			)
	});

	if NeedsQuote {
		format!("\"{}\"", Arg.replace('"', "\\\""))
	} else {
		Arg.to_string()
	}
}

/// Builds the shell command line for `Spec` (or its direct process argv).
fn ShellLine(Spec:&TaskSpec) -> String {
	if let Some(Line) = &Spec.CommandLine {
		return Line.clone();
	}

	if Spec.Args.is_empty() {
		return Spec.Command.clone();
	}

	let Joined =
		Spec.Args.iter().map(|Arg| QuoteArg(Arg)).collect::<Vec<_>>().join(" ");

	format!("{} {}", Spec.Command, Joined)
}

/// Kills a Mountain-spawned process by pid, best-effort.
async fn KillProcess(PID:u32) {
	let PidText = PID.to_string();

	#[cfg(windows)]
	{
		let _ = tokio::process::Command::new("taskkill")
			.args(["/PID", PidText.as_str(), "/T", "/F"])
			.status()
			.await;
	}

	#[cfg(not(windows))]
	{
		let _ = tokio::process::Command::new("kill")
			.args(["-TERM", PidText.as_str()])
			.status()
			.await;
	}
}

/// Spawns `Spec` locally, streams its output and wires lifecycle events.
async fn SpawnLocalTask(
	RunTime:&crate::RunTime::ApplicationRunTime::ApplicationRunTime,

	Spec:TaskSpec,
) -> Result<Value, String> {
	let TaskID = Spec.RunID;

	let mut Builder = if Spec.Shell {
		let Line = ShellLine(&Spec);

		#[cfg(windows)]
		let mut Command = {
			let mut Command = tokio::process::Command::new("cmd.exe");

			Command.args(["/D", "/S", "/C", Line.as_str()]);

			Command
		};

		#[cfg(not(windows))]
		let mut Command = {
			let Shell = std::env::var("SHELL")
				.unwrap_or_else(|_| "/bin/sh".to_string());

			let mut Command = tokio::process::Command::new(Shell);

			Command.args(["-c", Line.as_str()]);

			Command
		};

		Command
	} else {
		let mut Command = tokio::process::Command::new(&Spec.Command);

		Command.args(&Spec.Args);

		Command
	};

	Builder.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

	if let Some(Cwd) = &Spec.Cwd {
		Builder.current_dir(Cwd);
	}

	for (Key, Value) in &Spec.Env {
		Builder.env(Key, Value);
	}

	let mut Child = Builder.spawn().map_err(|Error| {
		format!("Task.Execute: failed to spawn '{}': {}", Spec.Command, Error)
	})?;

	let PID = Child.id().unwrap_or(0);

	let Stdout = Child.stdout.take();

	let Stderr = Child.stderr.take();

	// One output channel per task run so the workbench output panel shows the
	// stream without mixing concurrent tasks. A failed registration still
	// leaves a channel id so the append path can log instead of panicking.
	let OutputManager:Arc<dyn Output::Manager::Trait> =
		RunTime.Environment.Require();

	let ChannelName = format!("Task - {}", Spec.Name);

	let ChannelID = match OutputManager
		.RegisterChannel(ChannelName, Some("shell".to_string()))
		.await
	{
		Ok(ChannelID) => ChannelID,

		Err(Error) => {
			dev_log!(
				"task",
				"warn: [Task.Execute] output channel registration failed for \
				 '{}': {}",
				Spec.Name,
				Error
			);

			format!("task-{}", TaskID)
		},
	};

	let Entry = json!({
		"definition": Spec.Definition.clone(),
		"id": TaskID,
		"name": Spec.Name.clone(),
		"pid": PID,
		"source": Spec.Source.clone(),
		"startedAt": std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Duration| Duration.as_millis() as u64)
			.unwrap_or(0),
		"state": "running",
		"taskId": TaskEventID(TaskID),
	});

	RunTime.Environment.ApplicationState.Feature.Tasks.Insert(TaskID, Entry);

	if let Ok(mut Map) = RunningTaskMap().lock() {
		let _ = Map.insert(TaskID, PID);
	}

	// Reader tasks: one line per append keeps the channel payload small and
	// preserves line boundaries for problem matchers and the output panel.
	if let Some(Stdout) = Stdout {
		let StdoutOutput = OutputManager.clone();

		let StdoutChannel = ChannelID.clone();

		tokio::spawn(async move {
			let mut Lines = BufReader::new(Stdout).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				let _ = StdoutOutput
					.Append(StdoutChannel.clone(), format!("{}\n", Line))
					.await;
			}
		});
	}

	if let Some(Stderr) = Stderr {
		let StderrOutput = OutputManager.clone();

		let StderrChannel = ChannelID.clone();

		tokio::spawn(async move {
			let mut Lines = BufReader::new(Stderr).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				let _ = StderrOutput
					.Append(StderrChannel.clone(), format!("{}\n", Line))
					.await;
			}
		});
	}

	let IPCProvider:Arc<dyn Common::IPC::Provider::Trait> =
		RunTime.Environment.Require();

	let ProblemMatchers = Spec.ProblemMatchers.clone();

	let HasProblemMatchers = !ProblemMatchers.is_empty();

	let ExecutionDTO = json!({
		"id": TaskEventID(TaskID),
		"task": {
			"_id": TaskEventID(TaskID),
			"definition": Spec.Definition.clone(),
			"hasDefinedMatchers": HasProblemMatchers,
			"name": Spec.Name.clone(),
			"problemMatchers": ProblemMatchers.clone(),
			"source": { "label": Spec.Source.clone() },
		},
	});

	let TaskPrefix = Target::Enum::ExtHostTaskService.GetTargetPrefix();

	// Cocoon listeners (`vscode.tasks.onDidStartTask`) need the stock
	// `ExtHostTaskService` notification shape. Delivery is best-effort: a
	// disconnected sidecar must not fail the spawn.
	match IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			format!("{}$onWillStartTask", TaskPrefix),
			json!([TaskEventID(TaskID), TaskEventID(TaskID)]),
		)
		.await
	{
		Err(Error) => {
			dev_log!(
				"task",
				"warn: [Task.Execute] $onWillStartTask notification failed for \
				 id={}: {:?}",
				TaskID,
				Error
			);
		},

		Ok(_) => {},
	}

	match IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			format!("{}$onDidStartTask", TaskPrefix),
			json!([
				ExecutionDTO.clone(),
				0,
				Spec.Definition.clone(),
				TaskEventID(TaskID)
			]),
		)
		.await
	{
		Err(Error) => {
			dev_log!(
				"task",
				"warn: [Task.Execute] $onDidStartTask notification failed for \
				 id={}: {:?}",
				TaskID,
				Error
			);
		},

		Ok(_) => {},
	}

	match IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			format!("{}$onDidStartTaskProcess", TaskPrefix),
			json!([{ "id": TaskEventID(TaskID), "processId": PID }]),
		)
		.await
	{
		Err(Error) => {
			dev_log!(
				"task",
				"warn: [Task.Execute] $onDidStartTaskProcess notification \
				 failed for id={}: {:?}",
				TaskID,
				Error
			);
		},

		Ok(_) => {},
	}

	if HasProblemMatchers {
		let _ = IPCProvider
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				format!("{}$onDidStartTaskProblemMatchers", TaskPrefix),
				json!([{ "execution": ExecutionDTO.clone() }]),
			)
			.await;
	}

	let MonitorEnvironment = RunTime.Environment.clone();

	let MonitorHandle = RunTime.Environment.ApplicationHandle.clone();

	let MonitorIPC = IPCProvider;

	let MonitorName = Spec.Name.clone();

	let MonitorExecution = ExecutionDTO.clone();

	tokio::spawn(async move {
		let ExitCode = match Child.wait().await {
			Ok(Status) => Status.code().unwrap_or(-1),

			Err(Error) => {
				dev_log!(
					"task",
					"warn: [Task.Execute] wait failed for id={}: {}",
					TaskID,
					Error
				);

				-1
			},
		};

		if let Ok(mut Map) = RunningTaskMap().lock() {
			let _ = Map.remove(&TaskID);
		}

		MonitorEnvironment
			.ApplicationState
			.Feature
			.Tasks
			.Finish(TaskID, Some(i64::from(ExitCode)));

		let _ = MonitorHandle.emit(
			"sky://task/completed",
			json!({
				"exitCode": ExitCode,
				"id": TaskID,
				"name": MonitorName,
				"state": "ended",
				"taskId": TaskEventID(TaskID),
			}),
		);

		let EndPrefix = Target::Enum::ExtHostTaskService.GetTargetPrefix();

		let _ = MonitorIPC
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				format!("{}$onDidEndTaskProcess", EndPrefix),
				json!([{
					"exitCode": ExitCode,
					"id": TaskEventID(TaskID),
				}]),
			)
			.await;

		let _ = MonitorIPC
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				format!("{}$onDidEndTask", EndPrefix),
				json!([{ "id": TaskEventID(TaskID) }]),
			)
			.await;

		if HasProblemMatchers {
			let _ = MonitorIPC
				.SendNotificationToSideCar(
					"cocoon-main".to_string(),
					format!("{}$onDidEndTaskProblemMatchers", EndPrefix),
					json!([{
						"execution": MonitorExecution,
						"hasErrors": ExitCode != 0,
					}]),
				)
				.await;
		}
	});

	dev_log!(
		"task",
		"[Task.Execute] started local task id={} name={} pid={} shell={}",
		TaskID,
		Spec.Name,
		PID,
		Spec.Shell
	);

	Ok(json!({
		"id": TaskID,
		"name": Spec.Name,
		"pid": PID,
		"success": true,
		"taskId": TaskEventID(TaskID),
	}))
}

/// Fetches tasks from every registered provider through Cocoon and stores a
/// stable `task-<id>` for each returned task.
pub async fn FetchTasks(
	RunTime:&Arc<crate::RunTime::ApplicationRunTime::ApplicationRunTime>,

	Filter:Value,
) -> Result<Vec<Value>, String> {
	let Providers =
		RunTime.Environment.ApplicationState.Feature.Tasks.Providers();

	match ProxyCocoon(
		RunTime,
		Target::Enum::ExtHostTaskService,
		"fetchTasks",
		json!([Filter, Providers]),
		5000,
	)
	.await
	{
		Ok(Reply) => {
			let RawTasks = match Reply {
				Value::Array(Items) => Items,

				Value::Object(Map) => {
					Map.get("tasks")
						.and_then(Value::as_array)
						.cloned()
						.unwrap_or_default()
				},

				_ => Vec::new(),
			};

			Ok(RawTasks
				.iter()
				.map(|Task| RegisterFetchedTask(RunTime, Task))
				.collect())
		},

		Err(error) => {
			dev_log!(
				"ipc",
				"warn: [Task.Fetch] extension did not answer ({:?}); \
				 returning explicit error",
				error
			);

			Err(format!("Task.Fetch: {}", error))
		},
	}
}

/// Resolves and executes one task: local shell/process tasks spawn directly,
/// provider/custom tasks go through Cocoon's reverse `executeTask`.
pub async fn ExecuteTask(
	RunTime:&Arc<crate::RunTime::ApplicationRunTime::ApplicationRunTime>,

	RawTask:Value,
) -> Result<Value, String> {
	let Some(mut TaskValue) = ResolveTaskDTO(RunTime, &RawTask) else {
		return Err(
			"Task.Execute: task handle could not be resolved to a stored \
			 definition"
				.to_string(),
		);
	};

	let TaskID = EnsureTaskID(RunTime, &mut TaskValue);

	let TaskType = TaskTypeName(&TaskValue);

	let HasProvider = !TaskType.is_empty()
		&& RunTime
			.Environment
			.ApplicationState
			.Feature
			.Tasks
			.ProviderHandleForType(&TaskType)
			.is_some();

	if let Some(Spec) = ParseTask(&TaskValue, TaskID) {
		match SpawnLocalTask(RunTime, Spec).await {
			Ok(Value) => return Ok(Value),

			Err(Error) => {
				dev_log!(
					"task",
					"warn: [Task.Execute] local spawn failed ({}); provider={}",
					Error,
					HasProvider
				);

				if !HasProvider {
					return Err(format!("Task.Execute: {}", Error));
				}
			},
		}
	}

	let Providers =
		RunTime.Environment.ApplicationState.Feature.Tasks.Providers();

	let TaskName = TaskValue
		.get("name")
		.and_then(Value::as_str)
		.unwrap_or("Task")
		.to_string();

	let TaskSource = SourceLabel(TaskValue.get("source"));

	let Payload = json!([
		TaskValue.clone(),

		{
			"name": TaskName.clone(),
			"providers": Providers,
			"runId": TaskID,
			"source": TaskSource.clone(),
			"startId": TaskEventID(TaskID),
		}
	]);

	match ProxyCocoon(
		RunTime,
		Target::Enum::ExtHostTaskService,
		"executeTask",
		Payload,
		30000,
	)
	.await
	{
		Ok(Reply) => {
			let Entry = json!({
				"definition": TaskValue
					.get("definition")
					.cloned()
					.unwrap_or_else(|| json!({})),
				"id": TaskID,
				"name": TaskName,
				"source": TaskSource,
				"startedAt": std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|Duration| Duration.as_millis() as u64)
					.unwrap_or(0),
				"state": "running",
				"taskId": TaskEventID(TaskID),
			});

			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.Insert(TaskID, Entry);

			Ok(Reply)
		},

		Err(error) => {
			dev_log!(
				"ipc",
				"warn: [Task.Execute] extension did not answer ({:?}); \
				 returning explicit error",
				error
			);

			Err(format!("Task.Execute: {}", error))
		},
	}
}

/// Terminates a task: local pid tasks are killed directly, every other
/// execution is forwarded to Cocoon's reverse `terminateTask`.
pub async fn TerminateTask(
	RunTime:&Arc<crate::RunTime::ApplicationRunTime::ApplicationRunTime>,

	Execution:Value,
) -> Result<Value, String> {
	if let Some(TaskID) = ExecutionID(&Execution) {
		let PID = RunningTaskMap()
			.lock()
			.ok()
			.and_then(|mut Map| Map.remove(&TaskID));

		if let Some(PID) = PID {
			KillProcess(PID).await;

			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.Finish(TaskID, None);

			dev_log!(
				"task",
				"[Task.Terminate] killed local task id={} pid={}",
				TaskID,
				PID
			);

			return Ok(json!({
				"id": TaskID,
				"taskId": TaskEventID(TaskID),
				"terminated": true,
			}));
		}
	}

	let Providers =
		RunTime.Environment.ApplicationState.Feature.Tasks.Providers();

	let TaskID = ExecutionID(&Execution);

	let TargetValue = match TaskID {
		Some(ID) => {
			json!({
				"id": TaskEventID(ID),
				"task": Execution.clone(),
			})
		},

		None => Execution.clone(),
	};

	let Payload = json!([
		TargetValue,

		{
			"providers": Providers,
			"startId": TaskID.map(TaskEventID),
		}
	]);

	match ProxyCocoon(
		RunTime,
		Target::Enum::ExtHostTaskService,
		"terminateTask",
		Payload,
		5000,
	)
	.await
	{
		Ok(Reply) => {
			if let Some(TaskID) = TaskID {
				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Tasks
					.Finish(TaskID, None);
			}

			Ok(Reply)
		},

		Err(error) => {
			dev_log!(
				"ipc",
				"warn: [Task.Terminate] extension did not answer ({:?}); \
				 returning explicit error",
				error
			);

			Err(format!("Task.Terminate: {}", error))
		},
	}
}

/// Routes one IPC task command (`tasks:*` or Grove's `tasks.*`) through the
/// shared task flow, returning `None` for a command this domain does not own.
pub async fn RouteCommand(
	RunTime:&Arc<crate::RunTime::ApplicationRunTime::ApplicationRunTime>,

	MethodName:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match MethodName {
		"tasks:executeTask" | "tasks.executeTask" => {
			let Raw = Arguments.first().cloned().unwrap_or(Value::Null);

			let Task = Raw
				.get("task")
				.filter(|Inner| Inner.is_object())
				.cloned()
				.unwrap_or(Raw);

			Some(ExecuteTask(RunTime, Task).await)
		},

		"tasks:fetchTasks" | "tasks.fetchTasks" | "tasks:getTasks"
		| "tasks.getTasks" => {
			let Raw = Arguments.first().cloned().unwrap_or(Value::Null);

			let Filter = Raw.get("filter").cloned().unwrap_or(Raw);

			Some(FetchTasks(RunTime, Filter).await.map(|Tasks| json!(Tasks)))
		},

		"tasks:taskExecutions" | "tasks.taskExecutions" => {
			Some(
				RunTime
					.Environment
					.GetTaskExecutions()
					.await
					.map(|Executions| json!(Executions))
					.map_err(|Error| format!("{}: {:?}", MethodName, Error)),
			)
		},

		"tasks:getTaskExecution" | "tasks.getTaskExecution" => {
			let Raw = Arguments.first().cloned().unwrap_or(Value::Null);

			let Stored = ExecutionID(&Raw).and_then(|ID| {
				RunTime.Environment.ApplicationState.Feature.Tasks.Get(ID)
			});

			Some(Ok(Stored.unwrap_or(Value::Null)))
		},

		"tasks.registerTaskProvider" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			let Handle = Payload
				.get("handle")
				.and_then(ProviderHandleOf)
				.or_else(|| Arguments.first().and_then(ProviderHandleOf));

			let Some(Handle) = Handle else {
				return Some(Err(
					"tasks.registerTaskProvider: missing handle".to_string()
				));
			};

			let TaskType = Payload
				.get("type")
				.and_then(Value::as_str)
				.or_else(|| Arguments.get(1).and_then(Value::as_str))
				.unwrap_or("")
				.to_string();

			let Sidecar = Payload
				.get("extension_id")
				.and_then(Value::as_str)
				.unwrap_or("cocoon-main")
				.to_string();

			Some(
				RunTime
					.Environment
					.RegisterTaskProvider(TaskType, Handle, Sidecar)
					.await
					.map(|_| json!(null))
					.map_err(|Error| format!("{}: {:?}", MethodName, Error)),
			)
		},

		"tasks.unregisterTaskProvider" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			let Handle = Payload
				.get("handle")
				.and_then(ProviderHandleOf)
				.or_else(|| Arguments.first().and_then(ProviderHandleOf));

			let Some(Handle) = Handle else {
				return Some(Err(
					"tasks.unregisterTaskProvider: missing handle".to_string(),
				));
			};

			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.UnregisterProvider(Handle);

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Task:UnregisterProvider",
			)))
		},

		"tasks.unregisterEvent" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Task:UnregisterEvent",
			)))
		},

		_ => None,
	}
}

/// Resolves a task handle or DTO to `{ id, task }`, storing the definition.
pub fn GetTaskExecution(
	RunTime:&crate::RunTime::ApplicationRunTime::ApplicationRunTime,

	Raw:Value,
) -> Option<Value> {
	let mut TaskValue = ResolveTaskDTO(RunTime, &Raw)?;

	let TaskID = EnsureTaskID(RunTime, &mut TaskValue);

	Some(json!({
		"id": TaskEventID(TaskID),
		"task": TaskValue,
	}))
}

/// Builds the effect for a task method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to the proxied result or a fallback value.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Task.Fetch" | "fetchTasks" => {
			effect!(run_time, {
				FetchTasks(&run_time, ValAt(&Parameters, 0))
					.await
					.map(|Tasks| json!(Tasks))
			})
		},

		"Task.Execute" | "executeTask" => {
			effect!(run_time, {
				ExecuteTask(&run_time, ValAt(&Parameters, 0)).await
			})
		},

		// Cocoon's `Tasks/Namespace.ts:104` sends `terminate_task` when an
		// extension calls `vscode.tasks.executeTask(...).terminate()` on
		// the returned TaskExecution. Forward to the extension host so the
		// task provider can stop the underlying process. A locally spawned
		// shell task is killed by pid first.
		"terminate_task" | "Task.Terminate" | "terminateTask" => {
			effect!(run_time, {
				TerminateTask(&run_time, ValAt(&Parameters, 0)).await
			})
		},

		// MainThreadTaskShape.$createTaskId(task): mint a stable id for a task
		// DTO. The canonical signature keeps the same task on one id across
		// `$provideTasks` and a later `$executeTask`.
		"createTaskId" => {
			effect!(run_time, {
				let TaskDTO = ValAt(&Parameters, 0);

				let State =
					&run_time.Environment.ApplicationState.Feature.Tasks;

				let Signature = TaskSignature(&TaskDTO);

				let ID =
					State.TaskIDForSignature(&Signature).unwrap_or_else(|| {
						let ID = State.NextID();

						State.RememberTaskSignature(Signature.clone(), ID);

						ID
					});

				Ok(json!(TaskEventID(ID)))
			})
		},

		// MainThreadTaskShape.$customExecutionComplete(id, result): record
		// the custom-execution result and report completion to Sky.
		"customExecutionComplete" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let RawID = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let ID = match &RawID {
					Value::String(Text) => Text.clone(),

					Value::Number(Number) => Number.to_string(),

					Value::Object(Map) => {
						Map.get("_id")
							.or_else(|| Map.get("id"))
							.or_else(|| Map.get("taskId"))
							.map(|Inner| {
								match Inner {
									Value::String(Text) => Text.clone(),

									Value::Number(Number) => Number.to_string(),

									_ => String::new(),
								}
							})
							.unwrap_or_default()
					},

					_ => String::new(),
				};

				let Result = Parameters.get(1).cloned().unwrap_or(Value::Null);

				let ExitCode =
					Result.get("exitCode").and_then(Value::as_i64).unwrap_or(0);

				let TaskID = ExecutionID(&RawID);

				let ID = if ID.is_empty() {
					TaskID.map(TaskEventID).unwrap_or_default()
				} else {
					ID
				};

				if !ID.is_empty() {
					State.CustomExecutions.Insert(
						ID.clone(),
						json!({
							"completedAt": std::time::SystemTime::now()
								.duration_since(std::time::UNIX_EPOCH)
								.map(|Duration| Duration.as_millis() as u64)
								.unwrap_or(0),
							"id": ID,
							"result": Result,
						}),
					);

					if let Some(TaskID) = TaskID {
						run_time
							.Environment
							.ApplicationState
							.Feature
							.Tasks
							.Finish(TaskID, Some(ExitCode));
					}

					let EventID =
						TaskID.map(TaskEventID).unwrap_or_else(|| ID.clone());

					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://task/completed",
						json!({
							"exitCode": ExitCode,
							"id": TaskID.unwrap_or(0),
							"name": "",
							"state": "ended",
							"taskId": EventID,
						}),
					);

					if let Some(TaskID) = TaskID {
						let IPCProvider:Arc<dyn Common::IPC::Provider::Trait> =
							run_time.Environment.Require();

						let Prefix =
							Target::Enum::ExtHostTaskService.GetTargetPrefix();

						let _ = IPCProvider
							.SendNotificationToSideCar(
								"cocoon-main".to_string(),
								format!("{}$onDidEndTaskProcess", Prefix),
								json!([{
									"exitCode": ExitCode,
									"id": TaskEventID(TaskID),
								}]),
							)
							.await;

						let _ = IPCProvider
							.SendNotificationToSideCar(
								"cocoon-main".to_string(),
								format!("{}$onDidEndTask", Prefix),
								json!([{ "id": TaskEventID(TaskID) }]),
							)
							.await;
					}
				}

				Ok(json!(null))
			})
		},

		// MainThreadTaskShape.$getTaskExecution(value): resolve the task
		// handle to the execution id Mountain recorded, returning the DTO
		// shape extHost expects (`{ id, task }`) or null when unknown.
		"getTaskExecution" => {
			effect!(run_time, {
				Ok(GetTaskExecution(&run_time, ValAt(&Parameters, 0))
					.unwrap_or(Value::Null))
			})
		},

		// MainThreadTaskShape.$registerSupportedExecutions(custom, shell,
		// process): record which execution kinds the extension host supports.
		"registerSupportedExecutions" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.TaskSupportedExecutions.Insert(
					"flags".to_string(),
					json!({
						"custom": ValAt(&Parameters, 0),
						"process": ValAt(&Parameters, 2),
						"shell": ValAt(&Parameters, 1),
					}),
				);

				Ok(json!(null))
			})
		},

		// MainThreadTaskShape.$registerTaskSystem(key, info): store the task
		// system description keyed by its scheme.
		"registerTaskSystem" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Key = StringAt(&Parameters, 0);

				if !Key.is_empty() {
					State.TaskSystems.Insert(Key, ValAt(&Parameters, 1));
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::{
		ExecutionID,
		HandlesCommand,
		ParseTask,
		ProviderHandleOf,
		QuoteArg,
		ShellLine,
	};

	/// A shell task with command + args becomes a quoted shell line.
	#[test]
	fn ParsesShellTask() {
		let Raw = json!({
			"definition": {
				"args": ["run", "build"],
				"command": "npm",
				"options": { "cwd": "/tmp/project" },
				"type": "shell",
			},
			"id": 7,
			"name": "build",
			"source": "workspace",
		});

		let Spec = ParseTask(&Raw, 1).expect("shell task must parse");

		assert_eq!(Spec.RunID, 7);

		assert_eq!(Spec.Name, "build");

		assert!(Spec.Shell);

		assert_eq!(Spec.Cwd.as_deref(), Some("/tmp/project"));

		assert_eq!(ShellLine(&Spec), "npm run build");
	}

	/// A process execution keeps argv separate and does not use the shell.
	#[test]
	fn ParsesProcessTask() {
		let Raw = json!({
			"execution": {
				"args": ["--version"],
				"process": "node",
			},
			"name": "version",
			"source": { "label": "npm" },
		});

		let Spec = ParseTask(&Raw, 1).expect("process task must parse");

		assert!(!Spec.Shell);

		assert_eq!(Spec.Command, "node");

		assert_eq!(Spec.Args, vec!["--version".to_string()]);

		assert_eq!(Spec.Source, "npm");
	}

	/// A task with no command (custom execution / provider task) declines.
	#[test]
	fn DeclinesProviderTask() {
		let Raw = json!({ "definition": { "type": "npm" }, "name": "x" });

		assert!(ParseTask(&Raw, 1).is_none());
	}

	/// Shell arguments with spaces and quotes are wrapped.
	#[test]
	fn QuotesShellArguments() {
		assert_eq!(QuoteArg("plain"), "plain");

		assert_eq!(QuoteArg("two words"), "\"two words\"");

		assert_eq!(QuoteArg("a\"b"), "\"a\\\"b\"");
	}

	/// Run ids are read from numbers, numeric strings and task objects.
	#[test]
	fn ReadsExecutionIds() {
		assert_eq!(ExecutionID(&json!(42)), Some(42));

		assert_eq!(ExecutionID(&json!("42")), Some(42));

		assert_eq!(ExecutionID(&json!({ "task": { "id": 9 } })), Some(9));

		assert_eq!(ExecutionID(&json!({ "id": "x" })), None);
	}

	/// IPC task commands are claimed natively; other task wires stay on the
	/// Cocoon tier.
	#[test]
	fn ClaimsIpcTaskCommands() {
		assert!(HandlesCommand("tasks:executeTask"));

		assert!(HandlesCommand("tasks.executeTask"));

		assert!(HandlesCommand("tasks:fetchTasks"));

		assert!(HandlesCommand("tasks:taskExecutions"));

		assert!(HandlesCommand("tasks.registerTaskProvider"));

		assert!(!HandlesCommand("tasks:unknown"));

		assert!(!HandlesCommand("Task.Execute"));
	}

	/// Provider handles are read from numbers, numeric strings and objects.
	#[test]
	fn ReadsProviderHandles() {
		assert_eq!(ProviderHandleOf(&json!(7)), Some(7));

		assert_eq!(ProviderHandleOf(&json!("9")), Some(9));

		assert_eq!(ProviderHandleOf(&json!({ "handle": 11 })), Some(11));

		assert_eq!(ProviderHandleOf(&json!({ "handle": "12" })), Some(12));

		assert_eq!(ProviderHandleOf(&json!({ "handle": "x" })), None);
	}
}
