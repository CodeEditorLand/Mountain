//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::SpawnLocalTask: local task process spawner
//!
//! ## Contract
//!
//! - `Fn(&RunTime, TaskSpec::Struct) -> Result<Value, String>`: spawns `Spec`
//!   locally, streams its output line-by-line into an output channel, registers
//!   its run id and pid, and wires the task lifecycle notifications.
//! - Resolves and stores the task's problem-matcher definitions at spawn, scans
//!   every stdout/stderr line through the streaming matcher engine, and
//!   accumulates problem markers. Named matchers/patterns contributed by
//!   scanned extensions (`ApplicationState.Extension.ScannedExtensions`
//!   `contributes.problemMatchers`/`contributes.problemPatterns`) resolve
//!   alongside the built-in table. `hasErrors` on the end notification is true
//!   when any emitted problem has severity `Error` or the process exit code is
//!   nonzero. When the task declares matchers, `sky://task/completed` carries
//!   `hasErrors` and `problems`, and the execution state entry carries
//!   `hasErrors`, `problems` and `resolvedProblemMatchers`.
//! - Each newly emitted problem is also published while the task runs:
//!   `TaskProblemDiagnostics::Entries` converts the run's current markers for
//!   the affected file URIs into `(owner, entries)` pairs and
//!   `Diagnostic::Manager::Trait::SetDiagnostics` writes them to diagnostics
//!   state and emits `sky://diagnostics/changed` (the Problems panel channel).
//! - Watching phase transitions drained from the engine clear previously
//!   published markers: a begin/end transition clears the markers of its
//!   captured `file` group (or every marker of its owner when no file was
//!   captured), and the cleared markers are removed from the run report.
//!   Matchers with `activeOnStart` clear their owner's previous diagnostics
//!   when the task spawns, matching VS Code's `WatchingProblemCollector`.
//! - Captured paths resolve according to each matcher's `fileLocation`
//!   (`autoDetect`, `absolute`, `relative`, `search`) and markers publish only
//!   when the matcher's `applyTo` scope (`allDocuments`, `openDocuments`,
//!   `closedDocuments`) admits the resolved URI against the open-document
//!   snapshot at publication time.
//!
//! ## Limits
//!
//! - Best-effort lifecycle notifications: a disconnected sidecar does not fail
//!   the spawn.
//! - A task with no `problemMatchers` keeps the exit-code-only behavior: no
//!   matcher notifications and no extra completion/state fields.
//! - Captured file paths are reported verbatim in the task result (not resolved
//!   against the workspace); streaming diagnostics resolve relative paths
//!   against the task's cwd only. `fileLocation: "search"` resolves like
//!   `autoDetect` (no workspace file search). Unknown/invalid definitions are
//!   logged and skipped. Provider/custom tasks still get no matcher engine or
//!   matcher notifications from Mountain.
//! - stdout and stderr are scanned in arrival order (interleaving between the
//!   two pipes is not deterministic). When matchers are declared, the end
//!   report waits up to 500 ms for both reader tasks to drain so buffered lines
//!   are scanned; a descendant that keeps a pipe open delays the report by at
//!   most that grace period.

/// Feeds one output line through the run's matcher engine and publishes any
/// newly emitted problems to the diagnostics provider.
async fn MatchAndPublish(
	Diagnostics:&Option<Arc<dyn Diagnostic::Manager::Trait>>,

	BaseDir:Option<&std::path::Path>,

	Environment:&Arc<
		crate::Environment::MountainEnvironment::MountainEnvironment,
	>,

	Engine:&Arc<Mutex<super::super::ProblemMatchers::Engine::Struct>>,

	Line:&str,
) {
	let (Cleanups, NewProblems, AllProblems) = match Engine.lock() {
		Ok(mut Matcher) => {
			let Before = Matcher.Problems().len();

			Matcher.PushLine(Line);

			let Emitted = Matcher.Problems().len() - Before;

			let Transitions = Matcher.DrainWatching();

			let mut Cleanups = Vec::new();

			for Transition in Transitions {
				let Removed = Matcher.ClearProblems(
					&Transition.Owner,
					Transition.File.as_deref(),
				);

				Cleanups.push((Transition, Removed));
			}

			let Problems = Matcher.Problems();

			(
				Cleanups,
				if Emitted == 0 {
					Vec::new()
				} else {
					Problems[Problems.len() - Emitted..].to_vec()
				},
				Problems.to_vec(),
			)
		},

		Err(_) => return,
	};

	let Some(Diagnostics) = Diagnostics.as_ref() else {
		return;
	};

	let IsOpen =
		|URI:&str| Environment.ApplicationState.Feature.Documents.Contains(URI);

	for (Transition, Removed) in Cleanups {
		// A begin without a captured file clears every previously published
		// marker of the owner (VS Code records all owner resources to clean).
		if Transition.Kind
			== super::super::ProblemMatchers::Watching::Kind::Begin
			&& Transition.File.is_none()
		{
			M!(Diagnostics.ClearDiagnostics(Transition.Owner.clone()).await |> Best_Effort(|Error| crate::dev_log!(
				"tasks",

				"warn: [Task] clearing watching problem diagnostics for '{}' \
				 failed: {:?}",
				Transition.Owner,

				Error
			)));

			continue;
		}

		let Some((Owner, Entries)) = super::TaskProblemDiagnostics::Removal(
			BaseDir,
			&Removed,
			&Transition.Owner,
			Transition.File.as_deref(),
			Transition.FileLocation,
			Transition.ApplyTo,
			&IsOpen,
		) else {
			continue;
		};

		M!(Diagnostics.SetDiagnostics(Owner.clone(), Entries).await |> Best_Effort(|Error| crate::dev_log!(
			"tasks",

			"warn: [Task] clearing watching problem diagnostics for '{}' \
			 failed: {:?}",
			Owner,

			Error
		)));
	}

	if NewProblems.is_empty() {
		return;
	}

	let Affected:bbtree::unsync::BBTreeSet<String> = NewProblems
		.iter()
		.filter_map(|Problem| {
			super::TaskProblemDiagnostics::URIOf(
				BaseDir,
				&Problem.File,
				Problem.FileLocation,
			)
		})
		.collect();

	if Affected.is_empty() {
		return;
	}

	for (Owner, Entries) in super::TaskProblemDiagnostics::Entries(
		BaseDir,
		&AllProblems,
		&Affected,
		&IsOpen,
	) {
		M!(Diagnostics.SetDiagnostics(Owner.clone(), Entries).await |> Best_Effort(|Error| crate::dev_log!(
			"tasks",

			"warn: [Task] publishing problem diagnostics for '{}' failed: \
			 {:?}",
			Owner,

			Error
		)));
	}
}

/// Spawns `Spec` locally, streams its output and wires lifecycle events.
pub(super) async fn Fn(
	RunTime:&crate::RunTime::ApplicationRunTime::Struct,

	Spec:super::super::Definition::TaskSpec::Struct,
) -> Result<Value, String> {
	let TaskID = Spec.RunID;

	let (Program, Arguments) = if Spec.Shell {
		let Line = super::super::Definition::ShellLine::Fn(&Spec);

		#[cfg(windows)]
		{
			(
				String::from("cmd.exe"),
				vec![
					String::from("/D"),
					String::from("/S"),
					String::from("/C"),
					Line,
				],
			)
		}

		#[cfg(not(windows))]
		{
			(
				std::env::var("SHELL")
					.unwrap_or_else(|_| "/bin/sh".to_string()),
				vec![String::from("-c"), Line],
			)
		}
	} else {
		(Spec.Command.clone(), Spec.Args.clone())
	};

	let mut Specification = Hosted::Process::Specification::New(Program)
		.With_Arguments(Arguments)
		.With_Stdin(Hosted::Process::Stdin::Null)
		.With_Stdout(Hosted::Process::Output::Capture)
		.With_Stderr(Hosted::Process::Output::Capture);

	if let Some(CWD) = &Spec.CWD {
		Specification = Specification.With_WorkingDirectory(CWD.as_str());
	}

	if !Spec.Env.is_empty() {
		Specification = Specification.With_Environment(Spec.Env.clone());
	}

	let mut Child = Hosted::Process::Spawn::Live(
		&Specification,
		Hosted::Platform::Process::Policy::Owned,
		None,
	)
	.map_err(|Error| {
		format!("Task.Execute: failed to spawn '{}': {}", Spec.Command, Error)
	})?;

	let PID = Child.PID();

	let Stdout = Child.Take_Stdout_Async().map_err(|Error| {
		format!(
			"Task.Execute: failed to take stdout for '{}': {}",
			Spec.Command, Error
		)
	})?;

	let Stderr = Child.Take_Stderr_Async().map_err(|Error| {
		format!(
			"Task.Execute: failed to take stderr for '{}': {}",
			Spec.Command, Error
		)
	})?;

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
		// swallow-policy: justified: task pid map insert returns the replaced pid; not a failure
		let _ = Map.insert(TaskID, PID);
	}

	let ProblemMatchers = Spec.ProblemMatchers.clone();

	let HasProblemMatchers = !ProblemMatchers.is_empty();

	// Extension-contributed named matchers/patterns come from the scanned
	// manifests' `contributes` objects. Sort by identifier so duplicate names
	// resolve deterministically (later keys win, matching registry order).
	let Contributions = {
		let Scanned = RunTime
			.Environment
			.ApplicationState
			.Extension
			.ScannedExtensions
			.GetAll();

		let mut Keys:Vec<String> = Scanned.keys().cloned().collect();

		Keys.sort();

		let Contributes:Vec<Value> = Keys
			.iter()
			.filter_map(|Key| {
				Scanned
					.get(Key)
					.and_then(|Description| Description.Contributes.clone())
			})
			.collect();

		super::super::ProblemMatchers::Contributions::Struct::FromContributes(
			&Contributes,
		)
	};

	let Engine = Arc::new(Mutex::new(
		super::super::ProblemMatchers::Engine::Struct::New(
			super::super::ProblemMatchers::ResolveAll::With(
				&ProblemMatchers,
				&Spec.Source,
				&Contributions,
			),
		),
	));

	// Base directory for resolving captured relative file paths when
	// publishing streaming markers to diagnostics.
	let BaseDir:Option<PathBuf> = Spec.CWD.as_ref().map(|CWD| {
		let Path = PathBuf::from(CWD);

		if Path.is_absolute() {
			Path
		} else {
			std::env::current_dir().map(|Dir| Dir.join(&Path)).unwrap_or(Path)
		}
	});

	// Diagnostics provider used to publish markers while the task runs. It
	// writes `ApplicationState.Feature.Diagnostics` and emits
	// `sky://diagnostics/changed`, the same channel extension diagnostics use.
	// Resolved only when the task declares matchers so a matcher-less task
	// keeps its exit-code-only behavior and needs no diagnostics provider.
	let Diagnostics:Option<Arc<dyn Diagnostic::Manager::Trait>> =
		if HasProblemMatchers {
			Some({
				let Eliminated:Arc<dyn Diagnostic::Manager::Trait> =
					RunTime.Environment.Require();

				Eliminated
			})
		} else {
			None
		};

	// Matchers that start active clear their owner's previous diagnostics at
	// spawn, matching VS Code's `WatchingProblemCollector.aboutToStart`.
	if let Some(Diagnostics) = Diagnostics.as_ref() {
		let Owners:Vec<String> = Engine
			.lock()
			.map(|Guard| {
				Guard
					.Matchers()
					.iter()
					.filter(|Matcher| {
						Matcher
							.Watching
							.as_ref()
							.is_some_and(|Watching| Watching.ActiveOnStart)
					})
					.map(|Matcher| Matcher.Owner.clone())
					.collect()
			})
			.unwrap_or_default();

		for Owner in Owners {
			M!(Diagnostics.ClearDiagnostics(Owner.clone()).await |> Best_Effort(|Error| crate::dev_log!(
				"tasks",

				"warn: [Task] clearing previous problem diagnostics for '{}' \
				 failed: {:?}",
				Owner,

				Error
			)));
		}
	}

	// Reader tasks: one line per append keeps the channel payload small and
	// preserves line boundaries for problem matchers and the output panel. Each
	// line is also pushed through the run's matcher engine as it arrives.
	let StdoutReader = if let Some(Stdout) = Stdout {
		let StdoutOutput = OutputManager.clone();

		let StdoutChannel = ChannelID.clone();

		let StdoutEngine = Arc::clone(&Engine);

		let StdoutDiagnostics = Diagnostics.clone();

		let StdoutEnvironment = RunTime.Environment.clone();

		let StdoutBaseDir = BaseDir.clone();

		let Reader = async move {
			let mut Lines = BufReader::new(Stdout).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				// swallow-policy: justified: task output append failure is non-fatal; diagnostics still flow to the matcher
				let _ = StdoutOutput
					.Append(StdoutChannel.clone(), format!("{}\n", Line))
					.await;

				MatchAndPublish(
					&StdoutDiagnostics,
					StdoutBaseDir.as_deref(),
					&StdoutEnvironment,
					&StdoutEngine,
					&Line,
				)
				.await;
			}
		};

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::Enum::Background,
			Reader,
		)
		.ok()
	} else {
		None
	};

	let StderrReader = if let Some(Stderr) = Stderr {
		let StderrOutput = OutputManager.clone();

		let StderrChannel = ChannelID.clone();

		let StderrEngine = Arc::clone(&Engine);

		let StderrDiagnostics = Diagnostics.clone();

		let StderrEnvironment = RunTime.Environment.clone();

		let StderrBaseDir = BaseDir.clone();

		let Reader = async move {
			let mut Lines = BufReader::new(Stderr).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				// swallow-policy: justified: task output append failure is non-fatal; diagnostics still flow to the matcher
				let _ = StderrOutput
					.Append(StderrChannel.clone(), format!("{}\n", Line))
					.await;

				MatchAndPublish(
					&StderrDiagnostics,
					StderrBaseDir.as_deref(),
					&StderrEnvironment,
					&StderrEngine,
					&Line,
				)
				.await;
			}
		};

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::Enum::Background,
			Reader,
		)
		.ok()
	} else {
		None
	};

	let IPCProvider:Arc<dyn Common::IPC::Provider::Trait> =
		RunTime.Environment.Require();

	// Store the resolved matcher definitions at spawn so the run's matcher
	// state is observable before the process ends.
	{
		let InitialReport =
			Engine.lock().map(|Guard| Guard.Report()).unwrap_or_else(
				|_| json!({ "hasErrors": false, "matchers": [], "problems": [] }),
			);

		if let Ok(mut Results) = super::TaskProblemResults::Fn().lock() {
			// swallow-policy: justified: results map insert returns the replaced report; not a failure
			let _ = Results.insert(
				TaskID,
				json!({
					"exitCode": Value::Null,
					"hasErrors": false,
					"matchers": InitialReport["matchers"].clone(),
					"problems": [],
					"state": "running",
				}),
			);
		}
	}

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
		M!(IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),

			format!("{}$onDidStartTaskProblemMatchers", TaskPrefix),

			json!([{ "execution": ExecutionDTO.clone() }]),
		)
		.await |> Best_Effort(|Error| crate::dev_log!(
			"ipc",

			"warn: [SkyEmit] Cocoon notification failed: {:?}",

			Error
		)));
	}

	let MonitorEnvironment = RunTime.Environment.clone();

	let MonitorHandle = RunTime.Environment.ApplicationHandle.clone();

	let MonitorIPC = IPCProvider;

	let MonitorName = Spec.Name.clone();

	let MonitorExecution = ExecutionDTO.clone();

	let MonitorEngine = Arc::clone(&Engine);

	let Monitor = async move {
		let ExitCode = match Child.Wait().await {
			Ok(Settled) => Settled.ExitCode.unwrap_or(-1),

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

		// Give both readers a bounded grace period to drain buffered lines
		// before the matcher report is computed. A descendant that inherited a
		// pipe can keep it open past the parent's exit; it must not delay the
		// task end notifications indefinitely.
		if HasProblemMatchers {
			if let Some(Reader) = StdoutReader {
				let _ = tokio::time::timeout(
					std::time::Duration::from_millis(500),
					Reader,
				)
				.await;
			}

			if let Some(Reader) = StderrReader {
				// swallow-policy: justified: bounded reader drain elapsed; the reader is dropped and the report proceeds
				let _ = tokio::time::timeout(
					std::time::Duration::from_millis(500),
					Reader,
				)
				.await;
			}
		}

		let Report =
			MonitorEngine.lock().map(|Guard| Guard.Report()).unwrap_or_else(
				|_| json!({ "hasErrors": false, "matchers": [], "problems": [] }),
			);

		let HasErrors =
			ExitCode != 0 || Report["hasErrors"].as_bool().unwrap_or(false);

		let Problems = Report["problems"].clone();

		let Matchers = Report["matchers"].clone();

		if let Ok(mut Results) = super::TaskProblemResults::Fn().lock() {
			// swallow-policy: justified: results map insert returns the replaced report; not a failure
			let _ = Results.insert(
				TaskID,
				json!({
					"exitCode": ExitCode,
					"hasErrors": HasErrors,
					"matchers": Matchers.clone(),
					"problems": Problems.clone(),
					"state": "ended",
				}),
			);

			if Results.len() > 256 {
				let Excess = Results.len() - 256;

				let mut Keys:Vec<u64> = Results.keys().copied().collect();

				Keys.sort_unstable();

				for Key in Keys.into_iter().take(Excess) {
					let _ = Results.remove(&Key);
				}
			}
		}

		if let Ok(mut Map) = super::RunningTaskMap::Fn().lock() {
			let _ = Map.remove(&TaskID);
		}

		if HasProblemMatchers {
			if let Some(mut Entry) =
				MonitorEnvironment.ApplicationState.Feature.Tasks.Get(TaskID)
			{
				if let Some(Object) = Entry.as_object_mut() {
					Object.insert("hasErrors".to_string(), json!(HasErrors));

					Object.insert("problems".to_string(), Problems.clone());

					Object.insert(
						"resolvedProblemMatchers".to_string(),
						Matchers.clone(),
					);
				}

				#[cfg(not(feature = "ReactorTasks"))]
				MonitorEnvironment
					.ApplicationState
					.Feature
					.Tasks
					.Insert(TaskID, Entry);

				#[cfg(feature = "ReactorTasks")]
				MonitorEnvironment
					.ApplicationState
					.Feature
					.Tasks
					.Insert(TaskID, Entry)
					.await;
			}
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

		let mut Completion = json!({
			"exitCode": ExitCode,
			"id": TaskID,
			"name": MonitorName,
			"state": "ended",
			"taskId": super::super::Commands::TaskEventID::Fn(TaskID),
		});

		if HasProblemMatchers {
			if let Some(Object) = Completion.as_object_mut() {
				Object.insert("hasErrors".to_string(), json!(HasErrors));

				Object.insert("problems".to_string(), Problems.clone());
			}
		}

		// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&MonitorHandle,
			"sky://task/completed",
			Completion,
		);

		let EndPrefix = Target::Enum::ExtHostTaskService.GetTargetPrefix();

		M!(MonitorIPC
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),

			format!("{}$onDidEndTaskProcess", EndPrefix),

			json!([{
				"exitCode": ExitCode,
				"id": super::super::Commands::TaskEventID::Fn(TaskID),
			}]),
		)
		.await |> Best_Effort(|Error| crate::dev_log!(
			"ipc",

			"warn: [SkyEmit] Cocoon notification failed: {:?}",

			Error
		)));

		M!(MonitorIPC
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),

			format!("{}$onDidEndTask", EndPrefix),

			json!([{ "id": super::super::Commands::TaskEventID::Fn(TaskID) }]),
		)
		.await |> Best_Effort(|Error| crate::dev_log!(
			"ipc",

			"warn: [SkyEmit] Cocoon notification failed: {:?}",

			Error
		)));

		if HasProblemMatchers {
			M!(MonitorIPC
			.SendNotificationToSideCar(
				"cocoon-main".to_string(),

				format!("{}$onDidEndTaskProblemMatchers", EndPrefix),

				json!([{
					"execution": MonitorExecution,
					"hasErrors": HasErrors,
				}]),
			)
			.await |> Best_Effort(|Error| crate::dev_log!(
				"ipc",

				"warn: [SkyEmit] Cocoon notification failed: {:?}",

				Error
			)));
		}
	};

	if Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::Enum::Background,
		Monitor,
	)
	.is_err()
	{
		dev_log!(
			"task",
			"warn: [Task.Execute] monitor task unavailable for id={}",
			TaskID
		);
	}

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

use std::{path::PathBuf, sync::{Arc, Mutex}};

use Common::{
	Diagnostic,
	Diagnostic::Manager::Trait as _,
	Environment::Requires::Trait as _,
	IPC::{DTO::Target, Provider::Trait as _},
	Output,
	Output::Manager::Trait as _,
};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::io::{AsyncBufReadExt, BufReader};

use crate::dev_log;
