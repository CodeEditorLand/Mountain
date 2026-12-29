//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Git::CreateEffect: git effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect that runs `git` with the supplied args and working
//!   directory.
//! - `MUST` time out the git process after 30 seconds and return `exitCode`,
//!   `stdout` and `stderr` as JSON.
//! - Refuses any other method by returning `None` (mechanism: exact equality
//!   and `match`).
//! - With the opt-in `ReactorGitProcess` Cargo feature the subprocess runs
//!   through `Git::Process::Execute` (`GitProcessActor`) under the same 30 s
//!   deadline, with the actor's spawn, overload and timeout errors mapped back
//!   to the `$gitExec` error strings. Without the feature the direct spawn
//!   below is unchanged.
//!
//! ## Limits
//!
//! - Does not treat a non-zero exit code as an error; it is reported in
//!   `exitCode`.
//! - Decodes stdout and stderr lossily as UTF-8 and does not accept binary
//!   output.
//! - Under `ReactorGitProcess` concurrent `$gitExec` calls share the process
//!   actor's concurrency bound (8 running, 64 queued by default), so a burst
//!   beyond that is refused with a mapped `$gitExec failed to run git: ...`
//!   error instead of spawning without bound.

/// Builds the `$gitExec` effect, or returns `None` for a method this module
/// does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when git times out after 30 seconds or fails to
/// spawn; a non-zero exit status is returned as JSON.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"$gitExec" => {
			effect!(_run_time, {
				let (Args, WorkingDir) = match Parameters.as_object() {
					Some(Object) => {
						let ArgsVec:Vec<String> = M!(Object
							|> Key("args")
							|> Listed
							|> Map(|Array| {
								Array
									.iter()
									.filter_map(|V| {
										V.as_str().map(str::to_string)
									})
									.collect()
							})
							|> Default);

						let RepoPath =
							M!(Alias_Owned(Object, "repository", "cwd", ""));

						(ArgsVec, RepoPath)
					},

					None => {
						let ArgsVec:Vec<String> = M!(Parameters
							|> Key(0)
							|> Listed
							|> Map(|Array| {
								Array
									.iter()
									.filter_map(|V| {
										V.as_str().map(str::to_string)
									})
									.collect()
							})
							|> Default);

						let RepoPath = M!(Parameters
							|> Key(1)
							|> Texted
							|> Map(str::to_string)
							|> Default);

						(ArgsVec, RepoPath)
					},
				};

				let CWD = if WorkingDir.is_empty() {
					M!(std::env::current_dir() |> Default)
				} else {
					std::path::PathBuf::from(&WorkingDir)
				};

				dev_log!(
					"grpc",
					"[$gitExec] Received gRPC Request: Method='$gitExec' \
					 args={:?} cwd={}",
					Args,
					CWD.display()
				);

				let Clock = Hosted::Time::System_Clock::New();

				let StartAt = Clock.Uptime();

				#[cfg(not(feature = "ReactorGitProcess"))]
				let (ExitCode, Stdout, Stderr) = {
					let OutputResult = Hosted::Process::Run::Await(
						&Hosted::Process::Specification::New("git")
							.With_Arguments(Args.clone())
							.With_WorkingDirectory(CWD.clone())
							.With_Timeout(Duration::from_secs(30))
							.With_OutputLimit(usize::MAX),
						&Hosted::Process::Cancellation::New(),
					)
					.await
					.map_err(|Error| {
						format!("$gitExec failed to spawn git: {}", Error)
					})?;

					if OutputResult.Status
						== Hosted::Process::Status::TimedOut
					{
						return Err(format!(
							"$gitExec timed out after 30s: args={:?} cwd={}",
							Args,
							CWD.display()
						));
					}

					let ExitCode = OutputResult.ExitCode.unwrap_or(-1);

					let Stdout = OutputResult.Stdout.Text();

					let Stderr = OutputResult.Stderr.Text();

					(ExitCode, Stdout, Stderr)
				};

				#[cfg(feature = "ReactorGitProcess")]
				let (ExitCode, Stdout, Stderr) = {
					let WorkingDirectory = CWD.to_string_lossy().to_string();

					match crate::IPC::WindServiceHandlers::SourceControl::Git::Process::Execute(
						"effect:$gitExec",

						&Args,

						Some(WorkingDirectory.as_str()),
					)
					.await
					{
						Ok((ExitCode, Stdout, Stderr)) => {
							(ExitCode, Stdout, Stderr)
						},

						Err(Error) => {
							return Err(MapProcessError(Error, &Args, &CWD));
						},
					}
				};

				dev_log!(
					"grpc",
					"[$gitExec] exit={} elapsed={}ms stdout={}B stderr={}B",
					ExitCode,
					Clock.Uptime().saturating_sub(StartAt).as_millis(),
					Stdout.len(),
					Stderr.len()
				);

				Ok(json!({
					"exitCode": ExitCode,
					"stdout": Stdout,
					"stderr": Stderr,
				}))
			})
		},

		_ => None,
	}
}

/// Maps a `Git::Process::Execute` error string back to the `$gitExec` error
/// contract: the actor's total-deadline error becomes the legacy timeout
/// message, its spawn error becomes the legacy spawn message, and every other
/// actor refusal (overload, closed port, wait failure) is reported as a
/// `$gitExec` run failure that names the actor error.
#[cfg(feature = "ReactorGitProcess")]
fn MapProcessError(
	Error:String,

	Args:&[String],

	CWD:&std::path::Path,
) -> String {
	if Error.starts_with("git exec timed out") {
		return format!(
			"$gitExec timed out after 30s: args={:?} cwd={}",
			Args,
			CWD.display()
		);
	}

	if let Some(Detail) = Error.strip_prefix("git spawn failed: ") {
		return format!("$gitExec failed to spawn git: {}", Detail);
	}

	format!("$gitExec failed to run git: {}", Error)
}

#[cfg(all(test, feature = "ReactorGitProcess"))]
mod Tests {
	use super::MapProcessError;

	/// Actor errors map onto the exact legacy `$gitExec` strings, and other
	/// actor refusals stay visible instead of being collapsed into a spawn or
	/// timeout message.
	#[test]
	fn MapsActorErrorsToLegacyGitExecMessages() {
		let Args = vec!["status".to_string()];

		let CWD = std::path::Path::new("C:/repo");

		assert_eq!(
			MapProcessError(
				"git exec timed out after 30s: git status".to_string(),
				&Args,
				CWD
			),
			"$gitExec timed out after 30s: args=[\"status\"] cwd=C:/repo"
		);

		assert_eq!(
			MapProcessError(
				"git spawn failed: program not found".to_string(),
				&Args,
				CWD
			),
			"$gitExec failed to spawn git: program not found"
		);

		assert_eq!(
			MapProcessError(
				"git process overloaded: 8 in flight, 64 queued".to_string(),
				&Args,
				CWD
			),
			"$gitExec failed to run git: git process overloaded: 8 in \
			 flight, 64 queued"
		);
	}
}

#[cfg(not(feature = "ReactorGitProcess"))]
use std::time::Duration;

use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect,
	dev_log,
};
