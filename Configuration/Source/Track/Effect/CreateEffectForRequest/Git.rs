//! # CreateEffectForRequest::Git: the git exec method
//!
//! ## What this is
//!
//! The single method `$gitExec`, which runs a git command and returns its
//! output.
//!
//! ## What it refuses
//!
//! - A second git entry point: the match is one exact name, so no other
//!   git-shaped RPC is absorbed by this module.

/// matches.
pub fn Matches(MethodName:&str) -> bool { MethodName == "$gitExec" }

use std::time::Duration;

use serde_json::{Value, json};
use tauri::Runtime;

use crate::{Track::Effect::MappedEffectType::MappedEffect, dev_log};

/// Creates effect.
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

						let RepoPath = M!(Object
							|> Key("repository")
							|> Texted
							|> Map(str::to_string)
							|> Or_Else(|| M!(Object
								|> Key("cwd")
								|> Texted
								|> Map(str::to_string)))
							|> Default);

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
