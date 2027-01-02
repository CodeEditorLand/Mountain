//! # LibraryMountain::Environment::Workspace::DocumentProvider::SaveOperations::SaveAllDocuments: saves all currently dirty documents, including non-file documents when `include_untitled` is true

/// Saves all currently dirty documents, including non-file documents when
/// `include_untitled` is true.
///
/// Always returns `Ok`; per-document failures are logged and appear as
/// `false`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	include_untitled: bool,
) -> Result<Vec<bool>, Error_Common::ErrorCommon> {
	dev_log!(
		"model",
		"[DocumentProvider] SaveAllDocuments called (IncludeUntitled: {})",
		include_untitled
	);

	let uris_to_save: Vec<Url> = {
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
		let result = SaveDocument::Fn(Environment, uri.clone()).await;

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
use super::SaveDocument;
