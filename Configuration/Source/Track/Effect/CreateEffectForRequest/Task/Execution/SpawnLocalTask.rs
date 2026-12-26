//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::SpawnLocalTask: local task process spawner
//!
//! ## Contract
//!
//! - `Fn(&RunTime, TaskSpec::Struct) -> Result<Value, String>`: spawns `Spec`
//!   locally, streams its output line-by-line into an output channel, registers
//!   its run id and pid, and wires the task lifecycle notifications.
//!
//! ## Limits
//!
//! - Best-effort lifecycle notifications: a disconnected sidecar does not fail
//!   the spawn.
//! - Does not run a problem-matcher engine; matcher notifications report the
//!   start/end markers and `hasErrors` is the process exit code.

/// Spawns `Spec` locally, streams its output and wires lifecycle events.
pub(super) async fn Fn(
	RunTime:&crate::RunTime::ApplicationRunTime::Struct,

	Spec:super::super::Definition::TaskSpec::Struct,
) -> Result<Value, String> {
	let TaskID = Spec.RunID;

	let mut Builder = if Spec.Shell {
		let Line = super::super::Definition::ShellLine::Fn(&Spec);

		#[cfg(windows)]
		let mut Command = {
			let mut Command =
				crate::ProcessManagement::HiddenCommand::Tokio("cmd.exe");

			Command.args(["/D", "/S", "/C", Line.as_str()]);

			Command
		};

		#[cfg(not(windows))]
		let mut Command = {
			let mut Command = crate::ProcessManagement::HiddenCommand::Tokio(
				std::env::var("SHELL")
					.unwrap_or_else(|_| "/bin/sh".to_string()),
			);

			Command.args(["-c", Line.as_str()]);

			Command
		};

		Command
	} else {
		let mut Command =
			crate::ProcessManagement::HiddenCommand::Tokio(&Spec.Command);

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

	let ChannelID = match OutputManager
		.RegisterChannel(
			format!("Task - {}", Spec.Name),
			Some("shell".to_string()),
		)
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
		"taskId": super::super::Commands::TaskEventID::Fn(TaskID),
	});

	#[cfg(not(feature = "ReactorTasks"))]
	RunTime.Environment.ApplicationState.Feature.Tasks.Insert(TaskID, Entry);

	#[cfg(feature = "ReactorTasks")]
	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Tasks
		.Insert(TaskID, Entry)
		.await;

	if let Ok(mut Map) = super::RunningTaskMap::Fn().lock() {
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
		"id": super::super::Commands::TaskEventID::Fn(TaskID),
		"task": {
			"_id": super::super::Commands::TaskEventID::Fn(TaskID),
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
			json!([
				super::super::Commands::TaskEventID::Fn(TaskID),
				super::super::Commands::TaskEventID::Fn(TaskID)
			]),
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
				super::super::Commands::TaskEventID::Fn(TaskID)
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

			json!([{ "id": super::super::Commands::TaskEventID::Fn(TaskID), "processId": PID }]),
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
		if let Err(Error) = IPCProvider
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				format!("{}$onDidStartTaskProblemMatchers", TaskPrefix),
				json!([{ "execution": ExecutionDTO.clone() }]),
			)
			.await
		{
			crate::dev_log!(
				"ipc",
				"warn: [SkyEmit] Cocoon notification failed: {:?}",
				Error
			);
		}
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

		if let Ok(mut Map) = super::RunningTaskMap::Fn().lock() {
			let _ = Map.remove(&TaskID);
		}

		#[cfg(not(feature = "ReactorTasks"))]
		MonitorEnvironment
			.ApplicationState
			.Feature
			.Tasks
			.Finish(TaskID, Some(i64::from(ExitCode)));

		#[cfg(feature = "ReactorTasks")]
		MonitorEnvironment
			.ApplicationState
			.Feature
			.Tasks
			.Finish(TaskID, Some(i64::from(ExitCode)))
			.await;

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&MonitorHandle,
			"sky://task/completed",
			json!({
				"exitCode": ExitCode,
				"id": TaskID,
				"name": MonitorName,
				"state": "ended",
				"taskId": super::super::Commands::TaskEventID::Fn(TaskID),
			}),
		);

		let EndPrefix = Target::Enum::ExtHostTaskService.GetTargetPrefix();

		if let Err(Error) = MonitorIPC
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				format!("{}$onDidEndTaskProcess", EndPrefix),
				json!([{
					"exitCode": ExitCode,
					"id": super::super::Commands::TaskEventID::Fn(TaskID),
				}]),
			)
			.await
		{
			crate::dev_log!(
				"ipc",
				"warn: [SkyEmit] Cocoon notification failed: {:?}",
				Error
			);
		}

		if let Err(Error) = MonitorIPC
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),
				format!("{}$onDidEndTask", EndPrefix),
				json!([{ "id": super::super::Commands::TaskEventID::Fn(TaskID) }]),
			)
			.await
		{
			crate::dev_log!(
				"ipc",
				"warn: [SkyEmit] Cocoon notification failed: {:?}",
				Error
			);
		}

		if HasProblemMatchers {
			if let Err(Error) = MonitorIPC
				.SendNotificationToSideCar(
					"cocoon-main".to_string(),
					format!("{}$onDidEndTaskProblemMatchers", EndPrefix),
					json!([{
						"execution": MonitorExecution,
						"hasErrors": ExitCode != 0,
					}]),
				)
				.await
			{
				crate::dev_log!(
					"ipc",
					"warn: [SkyEmit] Cocoon notification failed: {:?}",
					Error
				);
			}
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
		"taskId": super::super::Commands::TaskEventID::Fn(TaskID),
	}))
}

use std::{process::Stdio, sync::Arc};

use Common::{
	Environment::Requires::Trait as _,
	IPC::{DTO::Target, Provider::Trait as _},
	Output,
	Output::Manager::Trait as _,
};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::dev_log;
