//! # Mountain::ProcessManagement::CocoonManagement::FireWorkSpaceContainsEvents
//!
//! ## What this is
//!
//! Phase 2 startup activation: collects every `workspaceContains:<pattern>`
//! event from the scanned extension registry, matches the patterns against the
//! workspace folders via `FindMatchingWorkSpaceContainsPatterns`, and fires each
//! match to Cocoon as `$activateByEvent` (30 s timeout).
//!
//! ## What it refuses
//!
//! - Nothing locally: no folders or patterns does nothing; per-event failures
//!   are logged as warnings.

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub(crate) async fn Fn(SideCarID:&str, Environment:&Arc<MountainEnvironment>) {
	// Phase 2: workspaceContains: events. Iterate the scanned
	// extension registry, collect every pattern contributed via the
	// `workspaceContains:<pattern>` activation event, and fire the
	// event if at least one workspace folder contains a path
	// matching the pattern. Patterns are treated as filename globs
	// relative to any workspace folder root; matching is done with
	// a lightweight walk bounded by depth 3 and 2048 total visited
	// entries per folder to cap worst-case cost on huge repos.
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
