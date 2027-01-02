//! # LibraryMountain::Environment::Workspace::DocumentProvider::ApplyChanges: applies a collection of content changes to a document
//!
//! ## Contract
//!
//! - `ApplyDocumentChanges(<Environment>, <URI>, <NewVersionIdentifier>,
//!   <ChangesDTOCollection>, <IsDirtyAfterChange>, <IsUndoing>, <IsRedoing>) ->
//!   Result<(), Error_Common::Enum>`: applies an LSP-style change payload to
//!   the in-memory `DocumentStateDTO` in `OpenDocuments`, then forwards it to
//!   Cocoon via `NotifyModelChanged` unless the change is stale
//!   (`ShouldNotify`).
//! - Refuses model errors (mechanism: `Result`); unknown URIs and stale changes
//!   are logged and ignored with `Ok(())` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not create a document for an unknown URI; it only logs and returns
//!   `Ok(())`.
//! - Notification send failures are handled by `Notifications` (logged, not
//!   propagated).

/// Applies a collection of content changes to a document.
///
/// # Errors
///
/// Returns `Err` when the document model rejects the change.
pub(crate) async fn ApplyDocumentChanges(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: Url,

	new_version_identifier: i64,

	changes_dto_collection: Value,

	is_dirty_after_change: bool,

	is_undoing: bool,

	is_redoing: bool,
) -> Result<(), Error_Common::ErrorCommon> {
	dev_log!(
		"model",
		"[DocumentProvider] Applying changes to document: {}",
		uri
	);

	// A stale change carries no new content: sending it would overwrite the
	// extension host's newer model with an older version.
	let Outcome = {
		#[cfg(not(feature = "ReactorDocuments"))]
		{
			let mut Outcome = None;

			Environment
				.ApplicationState
				.Feature
				.Documents
				.OpenDocuments
				.update(uri.as_str(), |_, document| {
					Outcome = Some(document.ApplyChanges(
						new_version_identifier,
						&changes_dto_collection,
						is_dirty_after_change,
					));
				});

			Outcome
		}

		#[cfg(feature = "ReactorDocuments")]
		{
			Environment
				.ApplicationState
				.Feature
				.Documents
				.OpenDocuments
				.update(uri.as_str(), |_, document| {
					document.ApplyChanges(
						new_version_identifier,
						&changes_dto_collection,
						is_dirty_after_change,
					)
				})
				.await
		}
	};

	if !({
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
	})
	.ShouldNotify()
	{
		dev_log!(
			"model",
			"warn: [DocumentProvider] Ignoring stale change for {} at version \
			 {}",
			uri,
			new_version_identifier
		);

		return Ok(());
	}

	super::Notifications::NotifyModelChanged::Fn(
		Environment,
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

use Common::Error::Common as Error_Common;
use serde_json::Value;
use url::Url;

use crate::{Environment::Utility, dev_log};
