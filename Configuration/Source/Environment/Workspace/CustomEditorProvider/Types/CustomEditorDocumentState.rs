//! # LibraryMountain::Environment::Workspace::CustomEditorProvider::Types::CustomEditorDocumentState: leaf

/// Full Mountain-side state for one custom editor document.
#[derive(Clone, Debug)]
pub struct Struct {

	/// Registered view type that owns the document.
	pub ViewType:String,

	/// Canonical resource URI string.
	pub Resource:String,

	/// Sidecar identifier that owns the provider.
	pub Sidecar:String,

	/// Live webview panel handle once resolved.
	pub Handle:Option<String>,

	/// Vanilla custom-editor init data from the last resolve.
	pub InitData:Value,

	/// Editor-group position from the last resolve.
	pub Position:u32,

	/// Current state-machine phase.
	pub Phase:CustomEditorPhase,

	/// Whether the document has unsaved edits.
	pub Dirty:bool,

	/// Whether the provider supports editing (`{ editable }`).
	pub IsEditable:bool,

	/// Whether the resolved webview panel is still live.
	pub WebviewLive:bool,

	/// Optional backup identifier from the open request.
	pub BackupIdentifier:Option<String>,

	/// Recorded edit ids/labels in document order.
	pub Edits:Vec<CustomEditorEdit>,

	/// Current edit cursor (`-1` when no edit is applied).
	pub CurrentEditIndex:i64,

	/// Edit cursor at the last save (`-1` before any save).
	pub SavePoint:i64,

	/// Last outline snapshot from `$onDidChangeCustomEditorOutline`.
	pub Outline:Option<Value>,

	/// Last selection snapshot from `$onDidChangeCustomTextEditorSelection`.
	pub Selection:Option<Value>,

	/// Navigation and view-state bookkeeping for the live handle.
	pub Navigation:CustomEditorNavigationState,
}

pub mod ToValue;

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

use super::{
	super::super::super::MountainEnvironment::MountainEnvironment,
	CustomEditorEdit::Struct as CustomEditorEdit,
	CustomEditorNavigationState::Struct as CustomEditorNavigationState,
	CustomEditorPhase::Enum as CustomEditorPhase,
};

use crate::{
	ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
