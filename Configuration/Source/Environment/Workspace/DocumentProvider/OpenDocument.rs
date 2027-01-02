//! # LibraryMountain::Environment::Workspace::DocumentProvider::OpenDocument: opens a document, focusing the tab when it is already open
//!
//! ## Contract
//!
//! - `OpenDocument(<Environment>, <URIComponentsDTO>, <LanguageIdentifier>, <Content>) -> Result<URL, Error_Common::Enum>`:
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

/// Proves an already-open document focuses its tab instead of reopening.
#[cfg(test)]
mod Test {
	/// Opening a document that is already open must focus its tab instead of
	/// announcing it as newly opened.
	#[test]
	fn already_open_document_focuses_instead_of_reopening() {
		let URI = Url::parse("file:///tmp/already-open.rs").expect("uri");

		let (Channel, Payload) = AlreadyOpenEvent::Fn(&URI);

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

	use super::*;
}

/// AlreadyOpenEvent.
pub mod AlreadyOpenEvent;

/// OpenDocument.
pub mod OpenDocument;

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
