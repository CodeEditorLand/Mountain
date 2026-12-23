//! # LibraryMountain::Environment::DocumentProvider::SaveOperations: save operations
//!
//! ## Contract
//!
//! - `SaveDocument(<Environment>, <URI>) -> Result<bool, Error_Common::Enum>`:
//!   clears `IsDirty`, writes the text, emits `sky://documents/saved`, sends
//!   `$acceptDirtyStateChanged(uri, false)` when the document was dirty and
//!   sends `$acceptModelSaved`.
//! - `SaveDocumentAs(<Environment>, <OriginalURI>, <NewTargetURI>) ->
//!   Result<Option<Url>, Error_Common::Enum>`: shows a native save dialog when
//!   no target is given, writes, re-keys `OpenDocuments` (preserving the
//!   language, read-only flag and encoding), notifies removed/added and emits
//!   `sky://documents/renamed`.
//! - `SaveAllDocuments(<Environment>, <IncludeUntitled>) -> Result<Vec<bool>,
//!   Error_Common::Enum>`: saves each dirty document (including non-file URIs
//!   only when `IncludeUntitled`), returning one `bool` per attempt.
//! - Refuses a URI not in `OpenDocuments` or not a file path (mechanism:
//!   `Result` returning `FileSystemNotFound`/`InvalidArgument`); per-document
//!   save-all failures are logged and reported as `false`.
//!
//! ## Limits
//!
//! - `SaveDocument` marks `IsDirty = false` before the write succeeds.
//! - `SaveDocumentAs` returns `Ok(None)` when the dialog is cancelled.
//!
//! Cohesive mechanism: SaveDocument, SaveDocumentAs and SaveAllDocuments share
//! the document save and notification flow.

use std::{path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::WriteFileBytes::Fn as WriteFileBytes,
	IPC::SkyEvent,
	UserInterface::{DTO::SaveDialog, ShowSaveDialog::Fn as ShowSaveDialog},
};
use serde_json::json;
use tauri::{Emitter, Manager};
use url::Url;

use crate::{
	ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Saves the document at the given URI.
///
/// # Errors
///
/// Returns `Err` when the URI is unknown, is not a file path, or the write
/// fails.
pub(super) async fn SaveDocument(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:Url,
) -> Result<bool, Error_Common::Enum> {
	dev_log!("model", "[DocumentProvider] Saving document: {}", uri);

	let mut SaveOutcome:Option<Result<(Vec<u8>, PathBuf), Error_Common::Enum>> =
		None;

	let mut WasDirty = false;

	Environment.ApplicationState.Feature.Documents.OpenDocuments.update(
		uri.as_str(),
		|_, document| {
			// Non-file URIs are logged; `to_file_path` below rejects them.
			if uri.scheme() != "file" {
				dev_log!(
					"model",
					"[DocumentProvider] Saving non-file URI '{}' to temporary \
					 location",
					uri
				);
			}

			WasDirty = document.IsDirty;

			document.IsDirty = false;

			let Content = document.GetText().into_bytes();

			SaveOutcome = Some(
				uri.to_file_path()
					.map_err(|_| {
						Error_Common::Enum::InvalidArgument {
							ArgumentName:"URI".into(),
							Reason:"Cannot convert file URI to path".into(),
						}
					})
					.map(|Path| (Content, Path)),
			);
		},
	);

	let (content_bytes, file_path) = match SaveOutcome {
		Some(Ok(Value)) => Value,

		Some(Err(Error)) => return Err(Error),

		None => {
			return Err(Error_Common::Enum::FileSystemNotFound(
				M!(uri.to_file_path() |> Default),
			));
		},
	};

	Environment
		.ApplicationHandle
		.state::<Arc<ApplicationRunTime>>()
		.inner()
		.clone()
		.Run(WriteFileBytes(file_path, content_bytes, true, true))
		.await?;

	match Environment.ApplicationHandle.emit(
		SkyEvent::Enum::DocumentsSaved.AsStr(),
		json!({ "uri": uri.to_string() }),
	) {
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to emit document saved \
				 event: {}",
				error
			);
		},

		Ok(_) => {},
	}

	// The workbench fires onDidChangeDirty before onDidSave: report the clean
	// state explicitly when the document was dirty, then the save event (which
	// also clears dirty in the ext host).
	if WasDirty {
		crate::Environment::DocumentProvider::Notifications::NotifyDirtyStateChanged(
			Environment,

			&uri,

			false,
		)
		.await;
	}

	crate::Environment::DocumentProvider::Notifications::NotifyModelSaved(
		Environment,
		&uri,
	)
	.await;

	Ok(true)
}

/// Saves a document to a new location.
///
/// # Errors
///
/// Returns `Err` when the dialog or path conversion fails, the original
/// document is unknown, or the write fails.
pub(super) async fn SaveDocumentAs(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	original_uri:Url,

	new_target_uri:Option<Url>,
) -> Result<Option<Url>, Error_Common::Enum> {
	dev_log!(
		"model",
		"[DocumentProvider] Saving document as: {}",
		original_uri
	);

	let runtime = Environment
		.ApplicationHandle
		.state::<Arc<ApplicationRunTime>>()
		.inner()
		.clone();

	let new_file_path = match new_target_uri {
		Some(uri) => uri.to_file_path().ok(),

		None => {
			runtime
				.Run(ShowSaveDialog(Some(SaveDialog::Struct::default())))
				.await?
		},
	};

	let new_path = M!(Let_Some(new_file_path, new_path, {
		return Ok(None);
	}));

	let new_uri = Url::from_file_path(&new_path).map_err(|_| {
		Error_Common::Enum::InvalidArgument {
			ArgumentName:"NewPath".into(),
			Reason:"Could not convert new path to URI".into(),
		}
	})?;

	let original_content = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.read(original_uri.as_str(), |_, doc| doc.GetText())
		.ok_or_else(|| {
			Error_Common::Enum::FileSystemNotFound(PathBuf::from(
				original_uri.path(),
			))
		})?;

	runtime
		.Run(WriteFileBytes(
			new_path,
			original_content.clone().into_bytes(),
			true,
			true,
		))
		.await?;

	let old_document = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.remove(original_uri.as_str());

	let mut new_document = DocumentStateDTO::Create(
		new_uri.clone(),
		old_document.as_ref().map(|d| d.LanguageIdentifier.clone()),
		original_content,
	)?;

	// Save As keeps the document's metadata; `$acceptModelAdded` carries the
	// preserved read-only flag and encoding to the ext host.
	if let Some(Previous) = old_document {
		new_document.IsReadonly = Previous.IsReadonly;

		new_document.Encoding = Previous.Encoding;
	}

	let new_document_state = new_document.ToDTO()?;

	let _ = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.insert(new_uri.to_string(), new_document);

	crate::Environment::DocumentProvider::Notifications::NotifyModelRemoved(
		Environment,
		&original_uri,
	)
	.await;

	crate::Environment::DocumentProvider::Notifications::NotifyModelAdded(
		Environment,
		&new_document_state,
	)
	.await;

	match Environment.ApplicationHandle.emit(
		SkyEvent::Enum::DocumentsRenamed.AsStr(),
		json!({ "newUri": new_uri.to_string(), "oldUri": original_uri.to_string() }),
	) {
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to emit document renamed \
				 event: {}",
				error
			);
		},

		Ok(_) => {},
	}

	Ok(Some(new_uri))
}

/// Saves all currently dirty documents, including non-file documents when
/// `include_untitled` is true.
///
/// Always returns `Ok`; per-document failures are logged and appear as
/// `false`.
pub(super) async fn SaveAllDocuments(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	include_untitled:bool,
) -> Result<Vec<bool>, Error_Common::Enum> {
	dev_log!(
		"model",
		"[DocumentProvider] SaveAllDocuments called (IncludeUntitled: {})",
		include_untitled
	);

	let uris_to_save:Vec<Url> = {
		let mut URIs = Vec::new();

		let _ = Environment
			.ApplicationState
			.Feature
			.Documents
			.OpenDocuments
			.scan::<String, ()>(.., |_, document| {
			// Include documents that are dirty
			if !document.IsDirty {
				return std::ops::ControlFlow::Continue(());
			}

			// Include only file-scheme documents unless IncludeUntitled is
			// true
			if !include_untitled && document.URI.scheme() != "file" {
				return std::ops::ControlFlow::Continue(());
			}

			URIs.push(document.URI.clone());

			std::ops::ControlFlow::Continue(())
		});

		URIs
	};

	let mut results = Vec::with_capacity(uris_to_save.len());

	dev_log!(
		"model",
		"[DocumentProvider] Saving {} dirty document(s)",
		uris_to_save.len()
	);

	for uri in uris_to_save {
		let result = SaveDocument(Environment, uri.clone()).await;

		match &result {
			Ok(_) => {
				dev_log!(
					"model",
					"[DocumentProvider] Successfully saved {}",
					uri
				);
			},

			Err(error) => {
				dev_log!(
					"model",
					"error: [DocumentProvider] Failed to save {}: {}",
					uri,
					error
				);
			},
		}

		results.push(result.is_ok());
	}

	Ok(results)
}
