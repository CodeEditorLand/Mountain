//! # LibraryMountain::ProcessManagement::CocoonManagement::Workspace::SeedOpenDocuments: seed open documents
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
pub(crate) async fn Fn(SideCarID:&str, Environment:&Arc<MountainEnvironment>) {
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
				let Submitted =
					crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
						SideCarID.to_string(),

						"$acceptModelAdded".to_string(),

						Parameters,
					);

				if let Some(Detail) = DegradedDetail(&Submitted) {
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
				if let Err(Error) =
					crate::Vine::Client::Dispatch::SendNotification::Fn(
						SideCarID.to_string(),
						"$acceptModelAdded".to_string(),
						Parameters,
					)
					.await
				{
					dev_log!(
						"exthost",
						"warn: [CocoonManagement] $acceptModelAdded seed \
						 failed: {}",
						Error
					);
				}
			}
		}
	}
}

#[cfg(feature = "ReactorBestEffort")]
use ::Reactor::BestEffort::Outcome;

/// Describe a non-accepted best-effort notification outcome, or `None` when
/// the proactor accepted it (`Queued`/`Delivered`).
#[cfg(feature = "ReactorBestEffort")]
fn DegradedDetail(Submitted:&Outcome<()>) -> Option<String> {
	match Submitted {
		Outcome::Queued { .. } | Outcome::Delivered { .. } => None,

		Other => {
			Some(format!(
				"{} (kind={})",
				Other.detail().unwrap_or("notification not accepted"),
				Other.kind()
			))
		},
	}
}

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use ::Reactor::BestEffort::Outcome;

	use super::DegradedDetail;

	#[test]
	fn queued_notification_is_accepted_and_degraded_outcome_is_described() {
		assert!(DegradedDetail(&Outcome::queued(())).is_none());

		assert!(DegradedDetail(&Outcome::delivered(())).is_none());

		let Detail = DegradedDetail(&Outcome::degraded(
			(),
			"no Tokio runtime; notification not scheduled",
		))
		.expect("degraded outcome must be reported");

		assert!(Detail.contains("no Tokio runtime"));

		assert!(Detail.contains("kind=degraded"));
	}
}
