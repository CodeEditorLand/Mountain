//! # Mountain::ProcessManagement::CocoonManagement::FireRootConfigActivationEvents: root-config activation events
//!
//! ## Contract
//!
//! - `Fn(Environment: &Arc<MountainEnvironment>)`: for the first workspace
//!   folder, sends `$activateByEvent` notifications for each existing known
//!   root config file and for `workspaceContains:**/*.sln` when any `.sln`
//!   entry exists at the root.
//! - `MUST` inspect only the first workspace folder and only root entries.
//! - Refuses missing or non-file-URI folders by doing nothing (mechanism:
//!   `filter_map` + `match`); ignores send failures (mechanism: `let _ =`).
//!
//! ## Limits
//!
//! - Does not inspect nested solutions or nested config files.
//! - Does not report notification failures.
//! - Does not wait for extension activation.

use std::sync::Arc;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Fires supplementary `workspaceContains:` activation events for well-known
/// root config files in the first workspace folder.
pub(crate) async fn Fn(Environment:&Arc<MountainEnvironment>) {
	// Supplementary root-file check: fire well-known `workspaceContains:`
	// events that extensions may declare by exact filename rather than glob.
	let WorkSpaceFolders:Vec<std::path::PathBuf> = Environment
		.ApplicationState
		.Workspace
		.WorkSpaceFolders
		.lock()
		.iter()
		.filter_map(|Folder| Folder.URI.to_file_path().ok())
		.collect();

	if !WorkSpaceFolders.is_empty() {
		match WorkSpaceFolders.first() {
			Some(First) => {
				for (FileName, Event) in [
					("Cargo.toml", "workspaceContains:Cargo.toml"),
					("package.json", "workspaceContains:package.json"),
					("tsconfig.json", "workspaceContains:tsconfig.json"),
					("go.mod", "workspaceContains:go.mod"),
					("pyproject.toml", "workspaceContains:pyproject.toml"),
					("CMakeLists.txt", "workspaceContains:CMakeLists.txt"),
					("build.gradle", "workspaceContains:build.gradle"),
					("pom.xml", "workspaceContains:pom.xml"),
					("Dockerfile", "workspaceContains:Dockerfile"),
					("composer.json", "workspaceContains:composer.json"),
					("Gemfile", "workspaceContains:Gemfile"),
				] {
					let FilePath = First.join(FileName);

					if FilePath.exists() {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$activateByEvent".to_string(),
							serde_json::json!({ "activationEvent": Event }),
						)
						.await;
					}
				}

				// C#/.NET solution files match `**/*.sln` - a glob that
				// cannot be resolved with a simple path join. Probe the
				// workspace root for any `.sln` entry directly instead.
				let HasSln = First
					.read_dir()
					.ok()
					.map(|Entries| {
						Entries.flatten().any(|E| {
							E.path().extension().and_then(|X| X.to_str())
								== Some("sln")
						})
					})
					.unwrap_or(false);

				if HasSln {
					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$activateByEvent".to_string(),
						serde_json::json!({ "activationEvent": "workspaceContains:**/*.sln" }),
					)
					.await;
				}
			},

			None => {},
		}
	}
}
