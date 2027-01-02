//! # LibraryMountain::Environment::Workspace::DocumentProvider::OpenDocument::OpenDocument: opens a document

/// Opens a document. If the URI scheme is not native (`file`), it attempts to
/// resolve the content from a registered sidecar provider
/// (`TextDocumentContentProvider`), then from a registered `FileSystemProvider`
/// read path when no text-content provider matches.
///
/// # Errors
///
/// Returns `Err` for an invalid URI, unreadable or non-UTF-8 disk content, or
/// invalid custom-scheme content.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	uri_components_dto: Value,

	language_identifier: Option<String>,

	content: Option<String>,
) -> Result<Url, Error_Common::ErrorCommon> {
	let uri =
		crate::VSCode::base::common::uri::URI::from::Fn(&uri_components_dto)?;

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
			let (Channel, Payload) = AlreadyOpenEvent::Fn(&uri);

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
					Error_Common::ErrorCommon::InvalidArgument {
						ArgumentName: "URI".into(),
						Reason: "Cannot convert non-file URI to path".into(),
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
					Error_Common::ErrorCommon::FileSystemIO {
						Description: error.to_string(),
						Path: file_path,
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

				let Provider = ProviderLookup::Lookup::GetMatchingProvider::Fn(
					Environment,
					&uri,
					ProviderType::DTOProviderType::TextDocumentContent,
				)
				.await?;

				match Provider {
					Some(Registration) => {
						let ipc_provider: Arc<
							dyn IPC::Provider::IPCProviderTrait,
						> = Environment.Require();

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
								Error_Common::ErrorCommon::IPCError {
									Description: format!(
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
							crate::Environment::FileSystemProvider::Registry::Lookup::Lookup::Fn(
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

							return Err(Error_Common::ErrorCommon::IPCError {
								Description:format!(
									"No TextDocumentContent or file system \
									 provider registered for scheme '{}'",
									uri.scheme()
								),
							});
						};

						let Bytes =
							crate::Environment::FileSystemProvider::Bridge::Read::ReadFile::Fn(
								&FileSystemRegistration,

								crate::Environment::FileSystemProvider::Registry::Components::Components::Fn(
								uri.as_str(),
							),
							)
							.await
							.map_err(|Reason| {
								Error_Common::ErrorCommon::IPCError {
									Description:Reason,
								}
							})?;

						String::from_utf8(Bytes).map_err(|error| {
							Error_Common::ErrorCommon::FileSystemIO {
								Description: error.to_string(),
								Path: std::path::PathBuf::from(uri.path()),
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

	#[cfg(not(feature = "ReactorDocuments"))]
	let _ = Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.insert(uri.to_string(), new_document);

	#[cfg(feature = "ReactorDocuments")]
	Environment
		.ApplicationState
		.Feature
		.Documents
		.OpenDocuments
		.insert(uri.to_string(), new_document)
		.await;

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

	crate::Environment::DocumentProvider::Notifications::NotifyModelAdded::Fn(
		Environment,
		&dto_for_notification,
	)
	.await;

	Ok(uri)
}

use std::sync::Arc;

use Common::{
	Effect::RunTime::EffectRunTime as _,
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use tauri::Manager;
use url::Url;

use crate::{
	ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
	Environment::LanguageFeatureProvider::ProviderLookup,
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
use super::AlreadyOpenEvent;
