//! # LibraryMountain::Environment::DocumentProvider::OpenDocument: open document
//!
//! ## Contract
//!
//! - `OpenDocument(<Environment>, <URIComponentsDTO>, <LanguageIdentifier>, <Content>) -> Result<Url, Error_Common::Enum>`:
//!   focuses an already-open URI via `sky://window/showTextDocument`;
//!   otherwise resolves content from the caller, from disk for `file://`, or
//!   from Cocoon `$provideTextDocumentContent(handle, uri)` (10 s) for custom
//!   schemes after resolving the matching `TextDocumentContent` provider
//!   registration; a custom scheme without a text-content provider falls back
//!   to a registered `FileSystemProvider` read path. It then stores the DTO,
//!   emits `sky://documents/open` and sends `$acceptModelAdded`.
//! - Refuses invalid URIs (mechanism: `Result` from `URI::from`), non-UTF-8
//!   disk bytes (mechanism: `Result` returning `FileSystemIO`), and non-string
//!   sidecar content (mechanism: `Result` returning `IPCError`).
//! - Refuses a custom scheme with neither a matching `TextDocumentContent`
//!   provider nor a registered `FileSystemProvider` with `IPCError`: the
//!   extHost method requires the provider handle and cannot be called with only
//!   a URI (mechanism: `let Some(...) else`).
//!
//! ## Limits
//!
//! - Emit failures for open/focus events are logged and not propagated.
//! - Custom-scheme content is requested from the sidecar stored on the matching
//!   `TextDocumentContent` registration (`cocoon-main` when the registration
//!   carries no sidecar identifier); a scheme served only by a
//!   `FileSystemProvider` is read through that registration's sidecar.
//!
//! Implementation detail: AlreadyOpenEvent is used only by OpenDocument.

use std::sync::Arc;

use Common::{
	Effect::RunTime::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use tauri::Manager;
use url::Url;

use crate::{
	ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO,
	Environment::LanguageFeatureProvider::ProviderLookup,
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
fn AlreadyOpenEvent(uri:&Url) -> (&'static str, Value) {
	(
		SkyEvent::Enum::WindowShowTextDocument.AsStr(),
		json!({ "uri": uri.as_str() }),
	)
}

/// Opens a document. If the URI scheme is not native (`file`), it attempts to
/// resolve the content from a registered sidecar provider
/// (`TextDocumentContentProvider`), then from a registered `FileSystemProvider`
/// read path when no text-content provider matches.
///
/// # Errors
///
/// Returns `Err` for an invalid URI, unreadable or non-UTF-8 disk content, or
/// invalid custom-scheme content.
pub(super) async fn OpenDocument(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	uri_components_dto:Value,

	language_identifier:Option<String>,

	content:Option<String>,
) -> Result<Url, Error_Common::Enum> {
	let uri = crate::VSCode::base::common::uri::URI::from::Fn(
		&uri_components_dto,
	)?;

	dev_log!("model", "[DocumentProvider] Opening document: {}", uri);

	// First, check if the document is already open.
	match Environment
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
			let (Channel, Payload) = AlreadyOpenEvent(&uri);

			match LogSkyEmit(&Environment.ApplicationHandle, Channel, Payload) {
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
					Error_Common::Enum::InvalidArgument {
						ArgumentName:"URI".into(),
						Reason:"Cannot convert non-file URI to path".into(),
					}
				})?;

				let runtime = Environment
					.ApplicationHandle
					.state::<Arc<ApplicationRunTime>>()
					.inner()
					.clone();

				let file_content_bytes =
					runtime.Run(ReadFile(file_path.clone())).await?;

				String::from_utf8(file_content_bytes).map_err(|error| {
					Error_Common::Enum::FileSystemIO {
						Description:error.to_string(),
						Path:file_path,
					}
				})?
			} else {
				// Custom scheme: prefer a TextDocumentContent provider, then
				// fall back to a registered FileSystemProvider read path.
				dev_log!(
					"model",
					"[DocumentProvider] Non-native scheme '{}'. Attempting to \
					 resolve from sidecar.",
					uri.scheme()
				);

				let Provider = ProviderLookup::GetMatchingProvider(
					Environment,
					&uri,
					ProviderType::Enum::TextDocumentContent,
				)
				.await?;

				match Provider {
					Some(Registration) => {
						let ipc_provider:Arc<dyn IPC::Provider::Trait> =
							Environment.Require();

						let rpc_result = ipc_provider
							.SendRequestToSideCar(
								match Registration.SideCarIdentifier.is_empty()
								{
									true => "cocoon-main".to_string(),

									false => {
										Registration.SideCarIdentifier.clone()
									},
								},
								"$provideTextDocumentContent".to_string(),
								json!([
									Registration.Handle,
									uri_components_dto
								]),
								10000,
							)
							.await?;

						rpc_result.as_str().map(String::from).ok_or_else(
							|| {
								Error_Common::Enum::IPCError {
									Description:format!(
										"Failed to get valid string content for \
									 custom URI scheme '{}'",
										uri.scheme()
									),
								}
							},
						)?
					},

					None => {
						let Some(FileSystemRegistration) =
							crate::Environment::FileSystemProvider::Registry::Lookup(
								uri.scheme(),
							)

						else {
							dev_log!(
								"model",

								"[DocumentProvider] No TextDocumentContent or \
								 file system provider registered for scheme \
								 '{}'",
								uri.scheme()
							);

							return Err(Error_Common::Enum::IPCError {
								Description:format!(
									"No TextDocumentContent or file system \
									 provider registered for scheme '{}'",
									uri.scheme()
								),
							});
						};

						let Resource =
							crate::Environment::FileSystemProvider::Registry::Components(
								uri.as_str(),
							);

						let Bytes =
							crate::Environment::FileSystemProvider::Bridge::ReadFile(
								&FileSystemRegistration,

								Resource,
							)
							.await
							.map_err(|Reason| {
								Error_Common::Enum::IPCError {
									Description:Reason,
								}
							})?;

						String::from_utf8(Bytes).map_err(|error| {
							Error_Common::Enum::FileSystemIO {
								Description:error.to_string(),
								Path:std::path::PathBuf::from(uri.path()),
							}
						})?
					},
				}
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

	let _ = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.insert(uri.to_string(), new_document);

	match LogSkyEmit(
		&Environment.ApplicationHandle,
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

	crate::Environment::DocumentProvider::Notifications::NotifyModelAdded(
		Environment,
		&dto_for_notification,
	)
	.await;

	Ok(uri)
}

/// Proves an already-open document focuses its tab instead of reopening.
#[cfg(test)]
mod Test {
	use super::*;

	/// Opening a document that is already open must focus its tab instead of
	/// announcing it as newly opened.
	#[test]
	fn already_open_document_focuses_instead_of_reopening() {
		let URI = Url::parse("file:///tmp/already-open.rs").expect("uri");

		let (Channel, Payload) = AlreadyOpenEvent(&URI);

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
