//! Document save operations.
//!
//! Implements `SaveDocument`, `SaveDocumentAs`, and `SaveAllDocuments` for
//! `MountainEnvironment`.
//!
//! ## `save_document`
//!
//! Looks up the document in `OpenDocuments`, clears `IsDirty`, writes the
//! current text to disk via `ApplicationRunTime`, emits
//! `sky://documents/saved` to the Sky workbench, and sends
//! `$acceptModelSaved` to Cocoon. Returns `Err` if the URI is not
//! in `OpenDocuments` or cannot be converted to a file path.
//!
//! ## `save_document_as`
//!
//! If `new_target_uri` is `None`, shows a native save dialog via
//! `ShowSaveDialog`. On confirmation, writes the original document's text
//! to the new path, re-keys `OpenDocuments` from the old URI to the new one,
//! sends `$acceptModelRemoved` + `$acceptModelAdded` to Cocoon, and emits
//! `sky://documents/renamed`.
//!
//! ## `save_all_documents`
//!
//! Collects all dirty `file://` documents (plus untitled ones when
//! `include_untitled` is `true`), calls `save_document` for each, and
//! returns a `Vec<bool>` result per URI. Individual save failures are
//! logged but do not abort the remaining saves.

use std::{path::PathBuf, sync::Arc};

use CommonLibrary::{
	Effect::RunTime::Trait as _,
	Error::Common,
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
pub(super) async fn save_document(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri:Url,
) -> Result<bool, Common::Enum> {
	dev_log!("model", "[DocumentProvider] Saving document: {}", uri);

	let mut SaveOutcome:Option<Result<(Vec<u8>, PathBuf), Common::Enum>> =
		None;

	environment.ApplicationState.Feature.Documents.OpenDocuments.update(
		uri.as_str(),
		|_, document| {
			// For non-file URIs, use temporary file location
			if uri.scheme() != "file" {
				dev_log!(
					"model",
					"[DocumentProvider] Saving non-file URI '{}' to \
					 temporary location",
					uri
				);
			}

			document.IsDirty = false;

			let Content = document.GetText().into_bytes();

			let Path = uri.to_file_path().map_err(|_| {
				Common::Enum::InvalidArgument {
					ArgumentName:"URI".into(),
					Reason:"Cannot convert file URI to path".into(),
				}
			});

			SaveOutcome = Some(Path.map(|Path| (Content, Path)));
		},
	);

	let (content_bytes, file_path) = match SaveOutcome {
		Some(Ok(Value)) => Value,

		Some(Err(Error)) => return Err(Error),

		None => {
			return Err(Common::Enum::FileSystemNotFound(
				M!(uri.to_file_path() |> Default),
			));
		},
	};

	let runtime = environment
		.ApplicationHandle
		.state::<Arc<ApplicationRunTime>>()
		.inner()
		.clone();

	runtime.Run(WriteFileBytes(file_path, content_bytes, true, true)).await?;

	match environment.ApplicationHandle.emit(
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

	crate::Environment::DocumentProvider::Notifications::notify_model_saved(
		environment,
		&uri,
	)
	.await;

	Ok(true)
}

/// Saves a document to a new location.
pub(super) async fn save_document_as(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	original_uri:Url,

	new_target_uri:Option<Url>,
) -> Result<Option<Url>, Common::Enum> {
	dev_log!(
		"model",
		"[DocumentProvider] Saving document as: {}",
		original_uri
	);

	let runtime = environment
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

	let Some(new_path) = new_file_path else {
		return Ok(None);
	};

	let new_uri = Url::from_file_path(&new_path).map_err(|_| {
		Common::Enum::InvalidArgument {
			ArgumentName:"NewPath".into(),
			Reason:"Could not convert new path to URI".into(),
		}
	})?;

	let original_content = environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.read(original_uri.as_str(), |_, doc| doc.GetText())
		.ok_or_else(|| {
			Common::Enum::FileSystemNotFound(PathBuf::from(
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

	let old_document = environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.remove(original_uri.as_str());

	let new_document = DocumentStateDTO::Create(
		new_uri.clone(),
		old_document.map(|d| d.LanguageIdentifier),
		original_content,
	)?;

	let new_document_state = new_document.ToDTO()?;

	let _ = environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.insert(new_uri.to_string(), new_document);

	crate::Environment::DocumentProvider::Notifications::notify_model_removed(
		environment,
		&original_uri,
	)
	.await;

	crate::Environment::DocumentProvider::Notifications::notify_model_added(
		environment,
		&new_document_state,
	)
	.await;

	match environment.ApplicationHandle.emit(
		SkyEvent::Enum::DocumentsRenamed.AsStr(),
		json!({ "oldUri": original_uri.to_string(), "newUri": new_uri.to_string() }),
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

/// Saves all currently dirty documents.
pub(super) async fn save_all_documents(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	include_untitled:bool,
) -> Result<Vec<bool>, Common::Enum> {
	dev_log!(
		"model",
		"[DocumentProvider] SaveAllDocuments called (IncludeUntitled: {})",
		include_untitled
	);

	let uris_to_save:Vec<Url> = {
		let mut Uris = Vec::new();

		let _ = environment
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

				Uris.push(document.URI.clone());

				std::ops::ControlFlow::Continue(())
			});

		Uris
	};

	let mut results = Vec::with_capacity(uris_to_save.len());

	dev_log!(
		"model",
		"[DocumentProvider] Saving {} dirty document(s)",
		uris_to_save.len()
	);

	for uri in uris_to_save {
		let result = save_document(environment, uri.clone()).await;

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
