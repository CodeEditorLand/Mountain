//! # Mountain::Command::SourceControlManagement::GetSCMBranches
//!
//! ## What this is
//!
//! Tauri command `GetSCMBranches`: lists branches for the open repository via
//! `git branch -a` with a tab-separated format (name, current marker, upstream)
//! and returns `{branches: [{name, isCurrent, isRemote, upstream}]}`.
//!
//! ## What it refuses
//!
//! - Non-zero exit: git's stderr verbatim (or an exit-code message).

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Command::SourceControlManagement::RepositoryCwd,
	IPC::WindServiceHandlers::Git::Shared::RunGit,
	dev_log,
};

#[command]
/// Gets s c m branches.
pub async fn GetSCMBranches(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"getting branches for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec![
		"branch".into(),
		"-a".into(),
		"--format=%(refname:short)%09%(HEAD)%09%(upstream:short)".into(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:branches", &Args, Some(&Cwd)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git branch exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Branches:Vec<Value> = Stdout
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.map(|Line| {
			let mut Fields = Line.split('\t');

			let Name = Fields.next().unwrap_or("").trim().to_string();

			let IsCurrent =
				Fields.next().map(|H| H.trim() == "*").unwrap_or(false);

			let Upstream = Fields
				.next()
				.map(str::trim)
				.filter(|U| !U.is_empty())
				.map(str::to_owned);

			// `--format=%(refname:short)` over `branch -a` yields remote
			// refs as `origin/<name>`; locals never contain `/` unless the
			// user named them so, which the upstream column disambiguates.
			let IsRemote = Upstream.is_none() && Name.starts_with("origin/");

			json!({
				"name": Name,
				"isCurrent": IsCurrent,
				"isRemote": IsRemote,
				"upstream": Upstream,
			})
		})
		.collect();

	Ok(json!({ "branches": Branches }))
}
