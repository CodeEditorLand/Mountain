//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorPhase: lifecycle phase of one custom editor document

/// Lifecycle phase of one custom editor document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypesCustomEditorPhase {
	/// A provider is registered and a document was opened for it.
	ResourceOpened,

	/// The webview panel handle and init data were resolved.
	Resolved,

	/// The extension reported an edit or content change.
	Edited,

	/// The document was saved (or saved as) through the provider.
	Saved,

	/// The document was reverted through the provider.
	Reverted,

	/// An edit was undone.
	Undone,

	/// An edit was redone.
	Redone,

	/// The document or its provider was disposed.
	Disposed,
}

pub mod AsStr;

use std::sync::{Arc, Mutex, OnceLock};

use Common::{
	CustomEditor,
	CustomEditor::ContractCustomEditor as _,
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::{Emitter, Manager};
use url::Url;

use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
