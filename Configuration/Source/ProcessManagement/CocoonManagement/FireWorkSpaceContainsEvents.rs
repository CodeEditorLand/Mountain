//! # Mountain::ProcessManagement::CocoonManagement::FireWorkSpaceContainsEvents: workspace activation events
//!
//! ## Contract
//!
//! - `Fn(SideCarID: &str, Environment: &Arc<MountainEnvironment>)`: collects
//!   unique `workspaceContains:<pattern>` events from `ScannedExtensions`,
//!   matches them against workspace folders via
//!   `FindMatchingWorkSpaceContainsPatterns` and sends `$activateByEvent`
//!   requests with a 30 s timeout.
//! - Refuses no folders or no patterns by doing nothing (mechanism: empty
//!   guard); per-event send failures are logged as warnings (mechanism:
//!   `match`/`dev_log`).
//!
//! ## Limits
//!
//! - Does not scan extension manifests itself; it relies on the already-scanned
//!   registry.
//! - Matching is bounded to depth 3 and 4096 entries per folder.
//! - Does not report activation success beyond logging send failures.

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Fires `workspaceContains:` activation events matched by the workspace
/// folders to the Cocoon sidecar.
pub(crate) async fn Fn(SideCarID:&str, Environment:&Arc<MountainEnvironment>) {
	// Collect every `workspaceContains:<pattern>` activation event from the
	// scanned extension registry, match each against the workspace folders
	// with a walk bounded by depth 3 and 4096 entries per folder, and fire
	// matches via `$activateByEvent`.
	let WorkSpacePatterns = {
		let AppState = &Environment.ApplicationState;

		let Folders:Vec<std::path::PathBuf> = AppState
			.Workspace
			.WorkSpaceFolders
			.lock()
			.iter()
			.filter_map(|Folder| Folder.URI.to_file_path().ok())
			.collect::<Vec<_>>();

		let mut Patterns:std::collections::BTreeSet<String> =
			std::collections::BTreeSet::new();

		let _ = AppState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.scan::<String, ()>(.., |_, D| {
				match D.ActivationEvents.as_ref() {
					Some(Events) => {
						for E in Events.iter() {
							match E.strip_prefix("workspaceContains:") {
								Some(Pattern) => {
									Patterns.insert(Pattern.to_string());
								},

								None => {},
							}
						}
					},

					None => {},
				}

				std::ops::ControlFlow::Continue(())
			});

		let Patterns:Vec<String> = Patterns.into_iter().collect();

		(Folders, Patterns)
	};

	let (WorkSpaceFolders, Patterns):(Vec<std::path::PathBuf>, Vec<String>) =
		WorkSpacePatterns;

	if !WorkSpaceFolders.is_empty() && !Patterns.is_empty() {
		let Matched = super::FindMatchingWorkSpaceContainsPatterns::Fn(
			&WorkSpaceFolders,
			&Patterns,
		);

		dev_log!(
			"exthost",
			"[CocoonManagement] workspaceContains scan: {} pattern(s) matched \
			 across {} folder(s)",
			Matched.len(),
			WorkSpaceFolders.len()
		);

		for Pattern in Matched {
			let Event = format!("workspaceContains:{}", Pattern);

			match crate::Vine::Client::SendRequest::Fn(
				SideCarID,
				"$activateByEvent".to_string(),
				serde_json::json!({ "activationEvent": Event }),
				30_000,
			)
			.await
			{
				Err(Error) => {
					dev_log!(
						"cocoon",
						"warn: [CocoonManagement] $activateByEvent({}) \
						 failed: {}",
						Event,
						Error
					);
				},

				Ok(_) => {},
			}
		}
	}
}
