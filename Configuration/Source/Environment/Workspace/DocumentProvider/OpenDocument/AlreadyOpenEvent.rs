//! # LibraryMountain::Environment::Workspace::DocumentProvider::OpenDocument::AlreadyOpenEvent: fn

/// The channel and payload for an open request on a document that is
/// already open.
///
/// Opening an already-open document is a focus operation: the workbench
/// already has the tab, so re-announcing `sky://documents/open` makes it
/// treat an existing document as a new one.
pub(crate) fn Fn(uri:&Url) -> (&'static str, Value) {

	(
		SkyEvent::Enum::WindowShowTextDocument.AsStr(),

		json!({ "uri": uri.as_str() }),
	)
}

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
	ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO,
	Environment::LanguageFeatureProvider::ProviderLookup,
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
