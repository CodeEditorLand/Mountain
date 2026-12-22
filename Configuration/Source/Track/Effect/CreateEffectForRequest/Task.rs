//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task: task methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for `Task.Fetch`, `Task.Execute`,
//!   `Task.Terminate`, `terminate_task` and the MainThread task methods
//!   `fetchTasks`, `executeTask`, `terminateTask`, `createTaskId`,
//!   `customExecutionComplete`, `getTaskExecution`,
//!   `registerSupportedExecutions` and `registerTaskSystem`.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a matched method and returns `None`
//!   otherwise.
//! - `Task.Fetch` proxies `fetchTasks` (5000 ms), `Task.Execute` proxies
//!   `executeTask` (30000 ms) and `Task.Terminate`/`terminate_task` proxy
//!   `terminateTask` (5000 ms) to `ExtHostTaskService`. The bare MainThread
//!   spellings share those arms; `createTaskId` mints an id from the task state
//!   counter, `getTaskExecution` resolves a task DTO to its recorded execution
//!   id (`{ id, task }`), `customExecutionComplete` records the custom
//!   execution result and emits `sky://task/completed`,
//!   `registerSupportedExecutions`/`registerTaskSystem` store their flags and
//!   task-system descriptors in `ApplicationState.Feature.MainThread.Services`.
//! - `Task.Execute` MUST run a `shell`/`process` task locally in Mountain when
//!   the payload carries a `command`/`commandLine` (or `execution.command`,
//!   `execution.commandLine` or `execution.process`): spawn it with
//!   `tokio::process::Command`, register its run id and pid in
//!   `ApplicationState.Feature.Tasks`, stream stdout/stderr line-by-line into
//!   an output channel through `Output::Manager::Trait`, notify Cocoon
//!   `$onDidStartTask` / `$onDidStartTaskProcess`, and on exit remove the run
//!   and emit `sky://task/completed` plus `$onDidEndTaskProcess` /
//!   `$onDidEndTask`.
//! - `Task.Execute` MUST fall back to the Cocoon proxy when the payload is not
//!   a locally spawnable task (extension-provided, custom execution or no
//!   command).
//! - `Task.Terminate`/`terminate_task` MUST kill a locally spawned process by
//!   pid (and answer `{ id, terminated: true }`) and fall back to the Cocoon
//!   proxy for every other execution.
//! - Refuses a method outside that set by returning `None` (mechanism: `match`
//!   in `Matches` and `CreateEffect`).
//! - Refuses an extension-host error by logging a warning and returning `[]`
//!   for `Task.Fetch` or `null` for the other methods (mechanism: `or_else` on
//!   the proxy `Result`).
//!
//! ## Limits
//!
//! - Shell tasks join `args` with best-effort quoting; Windows `cmd.exe`
//!   escaping of embedded quotes is not exact.
//! - Does not surface proxy timeouts or sidecar errors to the caller.
//! - Does not validate the filter, task or execution payloads.
//! - `Task.Execute` does not emit `sky://task/execute`: a locally spawned task
//!   must not be started a second time by Sky's workbench task service.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is one of the task methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Task").contains(&MethodName)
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

/// Reads the run id from a number, numeric string or id-bearing object.
fn ExecutionID(Value:&Value) -> Option<u64> {
	match Value {
		Value::Number(Number) => Number.as_u64(),

		Value::String(Text) => Text.parse::<u64>().ok(),

		Value::Object(Map) => {
			for Key in ["id", "taskId", "executionId", "task"] {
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

/// Extracts a spawnable task from the `Task.Execute` payload, or `None` when
/// the task must be delegated to Cocoon.
fn ParseTask(Raw:&Value, DefaultID:u64) -> Option<TaskSpec> {
	// Accept `{ task: {...} }`, `{ definition: {...} }` and a bare task.
	let Task = Raw
		.get("task")
		.filter(|Inner| Inner.is_object())
		.or_else(|| Raw.get("definition").filter(|Inner| Inner.is_object()))
		.unwrap_or(Raw);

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
		.get("id")
		.and_then(ExecutionID)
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

	let ExecutionDTO = json!({
		"id": TaskID.to_string(),
		"task": {
			"_id": TaskID.to_string(),
			"definition": Spec.Definition.clone(),
			"hasDefinedMatchers": false,
			"name": Spec.Name.clone(),
			"problemMatchers": [],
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
			format!("{}$onDidStartTask", TaskPrefix),
			json!([ExecutionDTO, 0, Spec.Definition.clone()]),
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
			json!([{ "id": TaskID.to_string(), "processId": PID }]),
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

	let MonitorEnvironment = RunTime.Environment.clone();

	let MonitorHandle = RunTime.Environment.ApplicationHandle.clone();

	let MonitorIPC = IPCProvider;

	let MonitorName = Spec.Name.clone();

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

		MonitorEnvironment.ApplicationState.Feature.Tasks.Remove(TaskID);

		let _ = MonitorHandle.emit(
			"sky://task/completed",
			json!({
				"exitCode": ExitCode,
				"id": TaskID,
				"name": MonitorName,
			}),
		);

		let EndPrefix = Target::Enum::ExtHostTaskService.GetTargetPrefix();

		let _ = MonitorIPC
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				format!("{}$onDidEndTaskProcess", EndPrefix),
				json!([{
					"exitCode": ExitCode,
					"id": TaskID.to_string(),
				}]),
			)
			.await;

		let _ = MonitorIPC
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				format!("{}$onDidEndTask", EndPrefix),
				json!([{ "id": TaskID.to_string() }]),
			)
			.await;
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
				let filter = ValAt(&Parameters, 0);

				ProxyCocoon(
					&run_time,
					Target::Enum::ExtHostTaskService,
					"fetchTasks",
					json!([filter]),
					5000,
				)
				.await
				.or_else(|error| {
					dev_log!(
						"ipc",
						"warn: [Task.Fetch] extension did not answer ({:?}); \
						 returning []",
						error
					);

					Ok(json!([]))
				})
			})
		},

		"Task.Execute" | "executeTask" => {
			effect!(run_time, {
				let task = ValAt(&Parameters, 0);

				let DefaultID = run_time
					.Environment
					.ApplicationState
					.Feature
					.Tasks
					.NextID();

				if let Some(Spec) = ParseTask(&task, DefaultID) {
					match SpawnLocalTask(&run_time, Spec).await {
						Ok(Value) => return Ok(Value),

						Err(Error) => {
							dev_log!(
								"task",
								"warn: [Task.Execute] local spawn failed \
								 ({}); falling back to Cocoon",
								Error
							);
						},
					}
				}

				ProxyCocoon(
					&run_time,
					Target::Enum::ExtHostTaskService,
					"executeTask",
					json!([task]),
					30000,
				)
				.await
				.or_else(|error| {
					dev_log!(
						"ipc",
						"warn: [Task.Execute] extension did not answer \
						 ({:?}); returning null",
						error
					);

					Store::Discard::Ack(Store::Discard::Reason::New(
						"Effect:Task",
					))
				})
			})
		},

		// Cocoon's `Tasks/Namespace.ts:104` sends `terminate_task` when an
		// extension calls `vscode.tasks.executeTask(...).terminate()` on
		// the returned TaskExecution. Forward to the extension host so the
		// task provider can stop the underlying process. A locally spawned
		// shell task is killed by pid first.
		"terminate_task" | "Task.Terminate" | "terminateTask" => {
			effect!(run_time, {
				let execution = ValAt(&Parameters, 0);

				if let Some(TaskID) = ExecutionID(&execution) {
					let PID = RunningTaskMap()
						.lock()
						.ok()
						.and_then(|mut Map| Map.remove(&TaskID));

					if let Some(PID) = PID {
						KillProcess(PID).await;

						run_time
							.Environment
							.ApplicationState
							.Feature
							.Tasks
							.Remove(TaskID);

						dev_log!(
							"task",
							"[Task.Terminate] killed local task id={} \
							 pid={}",
							TaskID,
							PID
						);

						return Ok(json!({
							"id": TaskID,
							"terminated": true,
						}));
					}
				}

				ProxyCocoon(
					&run_time,
					Target::Enum::ExtHostTaskService,
					"terminateTask",
					json!([execution]),
					5000,
				)
				.await
				.or_else(|error| {
					dev_log!(
						"ipc",
						"warn: [Task.Terminate] extension did not answer \
						 ({:?}); treating as no-op",
						error
					);

					Store::Discard::Ack(Store::Discard::Reason::New(
						"Effect:Task",
					))
				})
			})
		},

		// MainThreadTaskShape.$createTaskId(task): mint a stable id for a task
		// DTO. The shared task state counter keeps ids unique across calls.
		"createTaskId" => {
			effect!(run_time, {
				let ID = run_time
					.Environment
					.ApplicationState
					.Feature
					.Tasks
					.NextID();

				Ok(json!(format!("task-{}", ID)))
			})
		},

		// MainThreadTaskShape.$customExecutionComplete(id, result): record
		// the custom-execution result and report completion to Sky.
		"customExecutionComplete" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let RawID = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let ID = match &RawID {
					Value::String(Text) => Text.clone(),

					Value::Number(Number) => Number.to_string(),

					Value::Object(Map) => Map
						.get("id")
						.or_else(|| Map.get("taskId"))
						.map(|Inner| match Inner {
							Value::String(Text) => Text.clone(),

							Value::Number(Number) => Number.to_string(),

							_ => String::new(),
						})
						.unwrap_or_default(),

					_ => String::new(),
				};

				let Result = Parameters.get(1).cloned().unwrap_or(Value::Null);

				let ExitCode = Result
					.get("exitCode")
					.and_then(Value::as_i64)
					.unwrap_or(0);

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

					if let Some(TaskID) = ExecutionID(&RawID) {
						run_time
							.Environment
							.ApplicationState
							.Feature
							.Tasks
							.Remove(TaskID);
					}

					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://task/completed",
						json!({
							"exitCode": ExitCode,
							"id": ID,
							"name": "",
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadTaskShape.$getTaskExecution(value): resolve the task
		// handle to the execution id Mountain recorded, returning the DTO
		// shape extHost expects (`{ id, task }`) or null when unknown.
		"getTaskExecution" => {
			effect!(run_time, {
				let DTO = ValAt(&Parameters, 0);

				let ID = DTO
					.get("_id")
					.and_then(ExecutionID)
					.or_else(|| ExecutionID(&DTO));

				let Some(TaskID) = ID else {
					return Ok(json!(null));
				};

				let Stored = run_time
					.Environment
					.ApplicationState
					.Feature
					.Tasks
					.Get(TaskID);

				let Task = match Stored {
					Some(Entry) => json!({
						"_id": TaskID.to_string(),
						"definition": Entry.get("definition").cloned().unwrap_or_else(|| json!({})),
						"hasDefinedMatchers": false,
						"name": Entry.get("name").cloned().unwrap_or(Value::Null),
						"problemMatchers": [],
						"source": { "label": Entry.get("source").cloned().unwrap_or(Value::Null) },
					}),

					None => {
						if DTO.get("definition").is_some() || DTO.get("name").is_some() {
							DTO
						} else {
							return Ok(json!(null));
						}
					},
				};

				Ok(json!({
					"id": TaskID.to_string(),
					"task": Task,
				}))
			})
		},

		// MainThreadTaskShape.$registerSupportedExecutions(custom, shell,
		// process): record which execution kinds the extension host supports.
		"registerSupportedExecutions" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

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
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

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

	use super::{ExecutionID, ParseTask, QuoteArg, ShellLine};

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
}
