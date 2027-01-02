//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::SeedOpenDocuments: seeds Cocoon's open-document state with documents already open in the workbench
//!
//! ## Contract
//!
//! - `Fn(SideCarID: &str, Environment: &Arc<MountainEnvironment>)`: sends an
//!   `$acceptModelAdded` notification for each open document with `languageId`,
//!   `lines`, `uri` and `version`.
//! - Refuses no open documents by sending nothing (mechanism: empty guard).
//! - With `ReactorBestEffort` off per-document send failures are logged as
//!   warnings and skipped (mechanism: `if let Err`, the original best-effort
//!   path).
//! - With `ReactorBestEffort` on each document notification is submitted
//!   through `ReactorBestEffort::Submit::Fn`; non-accepted outcomes are logged
//!   with their detail and kind instead of being discarded.
//!
//! ## Limits
//!
//! - Does not await delivery confirmation or confirm Cocoon accepted the
//!   documents.
//! - Does not seed documents absent from `Documents.GetAll()`.

/// Seeds Cocoon's open-document state with documents already open in the
/// workbench.
pub(crate) async fn Fn(
	SideCarID: &str,

	Environment: &Arc<MountainEnvironment>,
) {
	let OpenDocs = Environment.ApplicationState.Feature.Documents.GetAll();

	if !OpenDocs.is_empty() {
		dev_log!(
			"exthost",
			"[CocoonManagement] Seeding {} open document(s) to Cocoon",
			OpenDocs.len()
		);

		for Document in OpenDocs.values() {
			let Parameters = serde_json::json!({
				"languageId": Document.LanguageIdentifier,
				"lines": Document.Lines,
				"uri": Document.URI.to_string(),
				"version": Document.Version,
			});

			#[cfg(feature = "ReactorBestEffort")]
			{
				if let Some(Detail) = Hosted::Execution::Recovery::Outcome::Describe(&crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
						SideCarID.to_string(),

						"$acceptModelAdded".to_string(),

						Parameters,
					)) {
					dev_log!(
						"exthost",

						"warn: [CocoonManagement] $acceptModelAdded seed \
						 degraded: {}",
						Detail
					);
				}
			}

			#[cfg(not(feature = "ReactorBestEffort"))]
			{
				M!(Vine::Client::Dispatch::SendNotification::Fn(
					SideCarID.to_string(),

					"$acceptModelAdded".to_string(),

					Parameters,
				)
				.await |> Best_Effort(|Error| dev_log!(
					"exthost",

					"warn: [CocoonManagement] $acceptModelAdded seed \
					 failed: {}",
					Error
				)));
			}
		}
	}
}

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use ::Hosted::Execution::BestEffort::Outcome::Outcome;
	use Hosted::Execution::Recovery::Outcome::Describe;

	#[test]
	fn queued_notification_is_accepted_and_degraded_outcome_is_described() {
		assert!(Describe(&Outcome::queued(())).is_none());

		assert!(Describe(&Outcome::delivered(())).is_none());

		let Detail = Describe(&Outcome::degraded(
			(),
			"no Tokio runtime; notification not scheduled",
		))
		.expect("degraded outcome must be reported");

		assert!(Detail.contains("no Tokio runtime"));

		assert!(Detail.contains("kind=degraded"));
	}
}
