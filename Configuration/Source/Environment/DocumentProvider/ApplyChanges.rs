//! # Mountain::Environment::DocumentProvider::ApplyChanges
//!
//! ## What this is
//!
//! `ApplyDocumentChanges` for `MountainEnvironment`: applies an LSP-style
//! change payload to the in-memory `DocumentStateDTO` in `OpenDocuments`, then
//! forwards it to Cocoon via `notify_model_changed` unless the change is stale
//! (`ShouldNotify`).
//!
//! ## What it refuses
//!
//! - Unknown URIs: logged as a warning and ignored; stale changes: logged and
//!   not forwarded; model errors propagate.

use CommonLibrary::Error::Common;
use serde_json::Value;
use url::Url;

use crate::{Environment::Utility, dev_log};

/// Applies a collection of content changes to a document.
pub(super) async fn apply_document_changes(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:Url,

	new_version_identifier:i64,

	changes_dto_collection:Value,

	is_dirty_after_change:bool,

	is_undoing:bool,

	is_redoing:bool,
) -> Result<(), Common::Enum> {
	dev_log!(
		"model",
		"[DocumentProvider] Applying changes to document: {}",
		uri
	);

	let Outcome = {
		let mut Outcome = None;

		environment.ApplicationState.Feature.Documents.OpenDocuments.update(
			uri.as_str(),
			|_, document| {
				Outcome = Some(document.ApplyChanges(
					new_version_identifier,
					&changes_dto_collection,
					is_dirty_after_change,
				));
			},
		);

		match Outcome {
			Some(Ok(Outcome)) => Outcome,

			Some(Err(Error)) => return Err(Error),

			None => {
				dev_log!(
					"model",
					"warn: [DocumentProvider] Received changes for unknown \
					 document: {}",
					uri
				);

				return Ok(());
			},
		}
	};

	// A stale change carries no new content: sending it would overwrite the
	// extension host's newer model with an older version.
	if !Outcome.ShouldNotify() {
		dev_log!(
			"model",
			"warn: [DocumentProvider] Ignoring stale change for {} at version \
			 {}",
			uri,
			new_version_identifier
		);

		return Ok(());
	}

	super::Notifications::notify_model_changed(
		environment,
		&uri,
		new_version_identifier,
		changes_dto_collection,
		is_dirty_after_change,
		is_undoing,
		is_redoing,
	)
	.await;

	Ok(())
}
