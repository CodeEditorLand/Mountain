//! # LibraryMountain::Environment::Workspace::DocumentProvider::SaveOperations::SaveDocumentAs: saves a document to a new location

/// Saves a document to a new location.
///
/// # Errors
///
/// Returns `Err` when the dialog or path conversion fails, the original
/// document is unknown, or the write fails.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	original_uri: Url,

	new_target_uri: Option<Url>,
) -> Result<Option<Url>, Error_Common::ErrorCommon> {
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
				.Run(ShowSaveDialog(Some(SaveDialog::DTOSaveDialog::default())))
				.await?
		},
	};

	let new_path = M!(Let_Some(new_file_path, new_path, {
		return Ok(None);
	}));

	let new_uri = Url::from_file_path(&new_path).map_err(|_| {
		Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "NewPath".into(),
			Reason: "Could not convert new path to URI".into(),
		}
	})?;

	let original_content = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.read(original_uri.as_str(), |_, doc| doc.GetText())
		.ok_or_else(|| {
			Error_Common::ErrorCommon::FileSystemNotFound(PathBuf::from(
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

	#[cfg(not(feature = "ReactorDocuments"))]
	let old_document = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.remove(original_uri.as_str());

	#[cfg(feature = "ReactorDocuments")]
	let old_document = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.remove(original_uri.as_str())
		.await;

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

	#[cfg(not(feature = "ReactorDocuments"))]
	let _ = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.insert(new_uri.to_string(), new_document);

	#[cfg(feature = "ReactorDocuments")]
	Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.insert(new_uri.to_string(), new_document)
		.await;

	crate::Environment::DocumentProvider::Notifications::NotifyModelRemoved::Fn(
		Environment,

		&original_uri,
	)
	.await;

	crate::Environment::DocumentProvider::Notifications::NotifyModelAdded::Fn(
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

use std::{path::PathBuf, sync::Arc};

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Error::Common as Error_Common,
	FileSystem::WriteFileBytes::Fn as WriteFileBytes,
	IPC::SkyEvent,
	UserInterface::{DTO::SaveDialog, ShowSaveDialog::Fn as ShowSaveDialog},
};
use serde_json::json;
use tauri::{Emitter, Manager};
use url::Url;

use crate::{
	ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
