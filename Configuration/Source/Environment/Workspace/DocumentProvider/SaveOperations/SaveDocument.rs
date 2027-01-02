//! # LibraryMountain::Environment::Workspace::DocumentProvider::SaveOperations::SaveDocument: saves the document at the given URI

/// Saves the document at the given URI.
///
/// # Errors
///
/// Returns `Err` when the URI is unknown, is not a file path, or the write
/// fails.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri: Url,
) -> Result<bool, Error_Common::ErrorCommon> {
	dev_log!("model", "[DocumentProvider] Saving document: {}", uri);

	let mut SaveOutcome: Option<
		Result<(Vec<u8>, PathBuf), Error_Common::ErrorCommon>,
	> = None;

	let mut WasDirty = false;

	let mut UpdateDocument = |_: &str, document: &mut DocumentStateDTO| {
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
					Error_Common::ErrorCommon::InvalidArgument {
						ArgumentName: "URI".into(),
						Reason: "Cannot convert file URI to path".into(),
					}
				})
				.map(|Path| (Content, Path)),
		);
	};

	#[cfg(not(feature = "ReactorDocuments"))]
	Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(uri.as_str(), |Key: &String, Document| {
			UpdateDocument(Key.as_str(), Document)
		});

	#[cfg(feature = "ReactorDocuments")]
	Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.update(uri.as_str(), UpdateDocument)
		.await;

	let (content_bytes, file_path) = match SaveOutcome {
		Some(Ok(Value)) => Value,

		Some(Err(Error)) => return Err(Error),

		None => {
			return Err(Error_Common::ErrorCommon::FileSystemNotFound(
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
		crate::Environment::DocumentProvider::Notifications::NotifyDirtyStateChanged::Fn(
			Environment,

			&uri,

			false,
		)
		.await;
	}

	crate::Environment::DocumentProvider::Notifications::NotifyModelSaved::Fn(
		Environment,
		&uri,
	)
	.await;

	Ok(true)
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
