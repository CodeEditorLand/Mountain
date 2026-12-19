//! # Mountain::ProcessManagement::CocoonManagement::SeedOpenDocuments: seed open documents
//!
//! ## Contract
//!
//! - `Fn(SideCarID: &str, Environment: &Arc<MountainEnvironment>)`: sends an
//!   `$acceptModelAdded` notification for each open document with `languageId`,
//!   `lines`, `uri` and `version`.
//! - Refuses no open documents by sending nothing (mechanism: empty guard);
//!   ignores per-document send failures (mechanism: `let _ =`).
//!
//! ## Limits
//!
//! - Does not report send failures or confirm Cocoon accepted the documents.
//! - Does not seed documents absent from `Documents.GetAll()`.

use std::sync::Arc;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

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
			let Payload = serde_json::json!({
				"languageId": Document.LanguageIdentifier,
				"lines": Document.Lines,
				"uri": Document.URI.to_string(),
				"version": Document.Version,
			});

			let _ = crate::Vine::Client::SendNotification::Fn(
				SideCarID.to_string(),
				"$acceptModelAdded".to_string(),
				Payload,
			)
			.await;
		}
	}
}
