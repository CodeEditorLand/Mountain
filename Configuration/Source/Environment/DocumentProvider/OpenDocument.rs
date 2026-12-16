//! Document opening and content resolution logic.
//!
//! Implements `OpenDocument` for `MountainEnvironment`. Resolution order:
//!
//! 1. **Already open** - if the URI is already in `OpenDocuments`, the existing
//!    tab is focused (`sky://window/showTextDocument`) and the call returns
//!    immediately without a disk read. An already-open document is never
//!    re-announced as opened.
//! 2. **Caller-supplied content** - if the `content` argument is `Some`, it is
//!    used verbatim (used by untitled / virtual documents).
//! 3. **`file://` URI** - content is read from disk via `ApplicationRunTime`.
//! 4. **Custom scheme** - content is fetched from the Cocoon sidecar via
//!    `$provideTextDocumentContent` RPC (10 s timeout). This covers schemes
//!    like `git:`, `output:`, `vscode-notebook-cell:`, etc.
//!
//! On success, a new `DocumentStateDTO` is inserted into `OpenDocuments`,
//! `sky://documents/open` is emitted to the Sky workbench, and
//! `$acceptModelAdded` is sent to Cocoon.

use std::sync::Arc;

use CommonLibrary::{
	Effect::RunTime::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common,
	FileSystem::ReadFile::Fn as ReadFile,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};
use serde_json::{Value, json};
// `Emitter` was previously imported here for the now-replaced
// direct `.emit(...)` calls; emit is now done via `LogSkyEmit`
// which carries the trait import internally. `Manager` remains
// because `.state::<...>()` below depends on it.
use tauri::Manager;
use url::Url;

use crate::{
	ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO,
	Environment::Utility,
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// The channel and payload for an open request on a document that is
/// already open.
///
/// Opening an already-open document is a focus operation: the workbench
/// already has the tab, so re-announcing `sky://documents/open` makes it
/// treat an existing document as a new one.
fn already_open_event(uri:&Url) -> (&'static str, Value) {
	(
		SkyEvent::Enum::WindowShowTextDocument.AsStr(),
		json!({ "uri": uri.as_str() }),
	)
}

/// Opens a document. If the URI scheme is not native (`file`), it attempts to
/// resolve the content from a registered sidecar provider
/// (`TextDocumentContentProvider`).
pub(super) async fn open_document(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri_components_dto:Value,

	language_identifier:Option<String>,

	content:Option<String>,
) -> Result<Url, Common::Enum> {
	let uri = Utility::URIParsing::Fn(&uri_components_dto)?;

	dev_log!("model", "[DocumentProvider] Opening document: {}", uri);

	// First, check if the document is already open.
	match environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.read(uri.as_str(), |_, Document| Document.clone())
	{
		Some(existing_document) => {
			dev_log!(
				"model",
				"[DocumentProvider] Document {} is already open.",
				uri
			);

			// Focus the tab that already holds the document instead of
			// announcing it as newly opened.
			let (Channel, Payload) = already_open_event(&uri);

			match LogSkyEmit(&environment.ApplicationHandle, Channel, Payload) {
				Err(error) => {
					dev_log!(
						"model",
						"error: [DocumentProvider] Failed to emit document \
						 focus event: {}",
						error
					);
				},

				Ok(_) => {},
			}

			return Ok(existing_document.URI.clone());
		},

		None => {},
	}

	// Resolve the content based on the URI scheme.
	let file_content = match content {
		Some(c) => c,

		_ => {
			if uri.scheme() == "file" {
				let file_path = uri.to_file_path().map_err(|_| {
					Common::Enum::InvalidArgument {
						ArgumentName:"URI".into(),
						Reason:"Cannot convert non-file URI to path".into(),
					}
				})?;

				let runtime = environment
					.ApplicationHandle
					.state::<Arc<ApplicationRunTime>>()
					.inner()
					.clone();

				let file_content_bytes =
					runtime.Run(ReadFile(file_path.clone())).await?;

				String::from_utf8(file_content_bytes).map_err(|error| {
					Common::Enum::FileSystemIO {
						Path:file_path,
						Description:error.to_string(),
					}
				})?
			} else {
				// Custom scheme: attempt to resolve from a sidecar provider.
				dev_log!(
					"model",
					"[DocumentProvider] Non-native scheme '{}'. Attempting to \
					 resolve from sidecar.",
					uri.scheme()
				);

				let ipc_provider:Arc<dyn IPC::Provider::Trait> =
					environment.Require();

				let rpc_result = ipc_provider
					.SendRequestToSideCar(
						// In a multi-host world, we'd look this up
						"cocoon-main".to_string(),
						"$provideTextDocumentContent".to_string(),
						json!([uri_components_dto]),
						10000,
					)
					.await?;

				rpc_result.as_str().map(String::from).ok_or_else(|| {
					Common::Enum::IPCError {
						Description:format!(
							"Failed to get valid string content for custom \
							 URI scheme '{}'",
							uri.scheme()
						),
					}
				})?
			}
		},
	};

	// The rest of the flow is the same for all schemes.
	let new_document = DocumentStateDTO::Create(
		uri.clone(),
		language_identifier,
		file_content,
	)?;

	let dto_for_notification = new_document.ToDTO()?;

	let _ = environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.insert(uri.to_string(), new_document);

	match LogSkyEmit(
		&environment.ApplicationHandle,
		SkyEvent::Enum::DocumentsOpen.AsStr(),
		dto_for_notification.clone(),
	) {
		Err(error) => {
			dev_log!(
				"model",
				"error: [DocumentProvider] Failed to emit document open \
				 event: {}",
				error
			);
		},

		Ok(_) => {},
	}

	crate::Environment::DocumentProvider::Notifications::notify_model_added(
		environment,
		&dto_for_notification,
	)
	.await;

	Ok(uri)
}

#[cfg(test)]
mod Test {

	use super::*;

	/// Opening a document that is already open must not announce it as
	/// newly opened.
	///
	/// The already-open branch re-emitted `sky://documents/open`, so every
	/// repeat open looked like a fresh document to the workbench instead of
	/// focusing the tab that already holds it.
	#[test]
	fn already_open_document_focuses_instead_of_reopening() {
		let URI = Url::parse("file:///tmp/already-open.rs").expect("uri");

		let (Channel, Payload) = already_open_event(&URI);

		assert_ne!(
			Channel,
			SkyEvent::Enum::DocumentsOpen.AsStr(),
			"an already-open document must not be re-announced as opened"
		);

		assert_eq!(
			Channel,
			SkyEvent::Enum::WindowShowTextDocument.AsStr(),
			"an already-open document is focused"
		);

		assert_eq!(Payload["uri"], json!(URI.as_str()));
	}
}
