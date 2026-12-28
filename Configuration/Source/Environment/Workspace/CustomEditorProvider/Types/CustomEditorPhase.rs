//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorPhase: leaf

/// Lifecycle phase of one custom editor document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {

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

use bbtree::BBTreeMap;

use Common::{
	CustomEditor,
	CustomEditor::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use url::Url;

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
