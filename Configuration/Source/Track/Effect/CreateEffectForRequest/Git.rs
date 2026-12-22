//! # CreateEffectForRequest::Git: the git exec method
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true only for `$gitExec`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect that runs `git` with the supplied args and
//!   working directory.
//! - `MUST` time out the git process after 30 seconds and return `exitCode`,
//!   `stdout` and `stderr` as JSON.
//! - Refuses any other method with `Matches == false` and `CreateEffect ==
//!   None` (mechanism: exact equality and `match`).
//!
//! ## Limits
//!
//! - Does not treat a non-zero exit code as an error; it is reported in
//!   `exitCode`.
//! - Decodes stdout and stderr lossily as UTF-8 and does not accept binary
//!   output.

/// Returns `true` when `MethodName` is `$gitExec`.
pub fn Matches(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Git").contains(&MethodName)
}

use std::time::Duration;

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{Track::Effect::MappedEffectType::MappedEffect, dev_log};

/// Builds the `$gitExec` effect, or returns `None` for a method this module
/// does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when git times out after 30 seconds or fails to
/// spawn; a non-zero exit status is returned as JSON.
pub fn CreateEffect<R:Runtime>(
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

				let Cwd = if WorkingDir.is_empty() {
					M!(std::env::current_dir() |> Default)
				} else {
					std::path::PathBuf::from(&WorkingDir)
				};

				dev_log!(
					"grpc",

					"[$gitExec] Received gRPC Request: Method='$gitExec' \
					 args={:?} cwd={}",
					Args,

					Cwd.display()
				);

				let StartAt = std::time::Instant::now();

				let OutputResult = tokio::time::timeout(
					Duration::from_secs(30),

					tokio::process::Command::new("git")
						.args(&Args)
						.current_dir(&Cwd)
						.output(),
				)
				.await
				.map_err(|_| {
					format!(
						"$gitExec timed out after 30s: args={:?} cwd={}",

						Args,

						Cwd.display()
					)
				})?
				.map_err(|Error| {
					format!("$gitExec failed to spawn git: {}", Error)
				})?;

				let ExitCode = OutputResult.status.code().unwrap_or(-1);

				let Stdout =
					String::from_utf8_lossy(&OutputResult.stdout).to_string();

				let Stderr =
					String::from_utf8_lossy(&OutputResult.stderr).to_string();

				dev_log!(
					"grpc",

					"[$gitExec] exit={} elapsed={}ms stdout={}B stderr={}B",

					ExitCode,

					StartAt.elapsed().as_millis(),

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
