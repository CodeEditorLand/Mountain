//! # LibraryMountain::Environment::Workspace::DocumentProvider::OpenDocument::AlreadyOpenEvent: the channel and payload for an open request on a document that is already open

/// The channel and payload for an open request on a document that is
/// already open.
///
/// Opening an already-open document is a focus operation: the workbench
/// already has the tab, so re-announcing `sky://documents/open` makes it
/// treat an existing document as a new one.
pub(crate) fn Fn(uri: &Url) -> (&'static str, Value) {
	(
		SkyEvent::Enum::WindowShowTextDocument.AsStr(),
		json!({ "uri": uri.as_str() }),
	)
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
